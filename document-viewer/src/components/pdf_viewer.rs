use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_meta::Script;
use leptos_use_device_pixel_ratio::use_device_pixel_ratio;
use leptos_use_element_size::{UseElementSizeReturn, use_element_size};
use leptos_use_intersection_observer::{UseIntersectionObserverOptions, use_intersection_observer_with_options};
use leptos_use_window_size::{UseWindowSizeReturn, use_window_size};
use pdfium_render::prelude::{PdfDocument, PdfRenderConfig, Pdfium};
use send_wrapper::SendWrapper;
use url::Url;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlCanvasElement, IntersectionObserverEntry};

use crate::utils::{append_page_canvas, initialize_pdfium, pdfium};

fn clear_page_slot(slot: &Element) {
    if let Some(child) = slot.first_element_child() {
        if let Some(canvas) = child.dyn_ref::<HtmlCanvasElement>() {
            canvas.set_width(0);
            canvas.set_height(0);
        }
        let _ = slot.remove_child(&child);
    }
}

fn render_page_slot(
    slot: &Element,
    page_index: i32,
    document: &PdfDocument<'static>,
    target_width: i32,
) -> Result<(), String> {
    let page = document
        .pages()
        .get(page_index)
        .map_err(|error| format!("Failed to load PDF page {}: {error}", page_index + 1))?;
    let render_config = PdfRenderConfig::new()
        .set_target_width(target_width)
        .render_form_data(true);
    let bitmap = page
        .render_with_config(&render_config)
        .map_err(|error| format!("Failed to render PDF page {}: {error}", page_index + 1))?;

    append_page_canvas(slot, &bitmap)
}

fn page_target_width(container_width: f64, window_width: f64, pixel_ratio: f64) -> i32 {
    let css_width = if container_width > 0.0 {
        container_width
    } else {
        (window_width - 32.0).max(1.0)
    };

    ((css_width * pixel_ratio.max(1.0)).round() as i32).max(1)
}

#[cfg(target_arch = "wasm32")]
async fn load_pdf_document(pdfium: &'static Pdfium, url: &str) -> Result<PdfDocument<'static>, String> {
    pdfium
        .load_pdf_from_fetch(url, None)
        .await
        .map_err(|error| format!("Failed to load PDF: {error}"))
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_pdf_document(_pdfium: &'static Pdfium, _url: &str) -> Result<PdfDocument<'static>, String> {
    Err("PDF rendering is only available in the browser".to_owned())
}

async fn setup_pdf_viewer(
    url: &str,
    container_ref: NodeRef<Div>,
    document_cell: &Rc<RefCell<Option<PdfDocument<'static>>>>,
    page_slots: RwSignal<Vec<Element>>,
    alive: Rc<Cell<bool>>,
) -> Result<(), String> {
    let pdf_document = load_pdf_document(pdfium()?, url).await?;

    if !alive.get() {
        return Ok(());
    }

    let container = container_ref
        .get()
        .ok_or_else(|| "Viewer container is unavailable".to_owned())?
        .dyn_into::<Element>()
        .map_err(|_| "Viewer container is not an element".to_owned())?;

    let page_count = pdf_document.pages().len();
    if page_count <= 0 {
        return Err("This PDF has no pages.".to_owned());
    }

    let js_document = window()
        .document()
        .ok_or_else(|| "Document is unavailable".to_owned())?;
    let mut slots = Vec::with_capacity(page_count as usize);
    for page_index in 0..page_count {
        let page = pdf_document
            .pages()
            .get(page_index)
            .map_err(|error| format!("Failed to load PDF page {}: {error}", page_index + 1))?;
        let width = page.width().value.max(1.0);
        let height = page.height().value.max(1.0);

        let slot = js_document
            .create_element("div")
            .map_err(|error| format!("Failed to create page placeholder: {error:?}"))?;
        slot.set_class_name("w-full overflow-hidden bg-white/5");
        slot.set_attribute("data-page-index", &page_index.to_string())
            .map_err(|error| format!("Failed to label page placeholder: {error:?}"))?;
        slot.set_attribute("style", &format!("aspect-ratio: {width} / {height};"))
            .map_err(|error| format!("Failed to size page placeholder: {error:?}"))?;
        container
            .append_child(&slot)
            .map_err(|error| format!("Failed to append page placeholder: {error:?}"))?;
        slots.push(slot);
    }

    *document_cell.borrow_mut() = Some(pdf_document);
    page_slots.set(slots);

    Ok(())
}

#[component]
pub fn PdfViewer(url: Url) -> impl IntoView {
    let loading = RwSignal::new(true);
    let error_signal = RwSignal::new(None::<String>);
    let container_ref = NodeRef::<Div>::new();
    let page_slots = RwSignal::new(Vec::<Element>::new());
    let url = url.to_string();

    let UseElementSizeReturn {
        width: container_width, ..
    } = use_element_size(container_ref);
    let UseWindowSizeReturn {
        width: window_width, ..
    } = use_window_size();
    let pixel_ratio = use_device_pixel_ratio();

    let document_cell = Rc::new(RefCell::new(None::<PdfDocument<'static>>));
    let alive = Rc::new(Cell::new(true));

    let callback_document = document_cell.clone();
    let _ = use_intersection_observer_with_options(
        page_slots,
        move |entries: Vec<IntersectionObserverEntry>, _observer| {
            for entry in entries {
                let target = entry.target();

                if entry.is_intersecting() {
                    if target.first_element_child().is_some() {
                        continue;
                    }
                    let Some(page_index) = target
                        .get_attribute("data-page-index")
                        .and_then(|value| value.parse::<i32>().ok())
                    else {
                        continue;
                    };

                    let document = callback_document.borrow();
                    let Some(document) = document.as_ref() else {
                        continue;
                    };

                    let target_width = page_target_width(
                        container_width.get_untracked(),
                        window_width.get_untracked(),
                        pixel_ratio.get_untracked(),
                    );

                    match render_page_slot(&target, page_index, document, target_width) {
                        Ok(()) => loading.set(false),
                        Err(error) => {
                            log::error!("{error}");
                            error_signal.set(Some(error));
                            loading.set(false);
                        }
                    }
                } else {
                    clear_page_slot(&target);
                }
            }
        },
        UseIntersectionObserverOptions::default().root_margin("100% 0px"),
    );

    let cleanup_alive = SendWrapper::new(alive.clone());
    let cleanup_document = SendWrapper::new(document_cell.clone());
    on_cleanup(move || {
        cleanup_alive.set(false);
        cleanup_document.borrow_mut().take();
    });

    let on_script_load = move |_| {
        let url = url.clone();
        let document_cell = document_cell.clone();
        let alive = alive.clone();

        spawn_local(async move {
            if !alive.get() {
                return;
            }

            if let Err(error) = initialize_pdfium().await {
                log::error!("{error}");
                error_signal.set(Some(error));
                loading.set(false);
                return;
            }

            if let Err(error) = setup_pdf_viewer(&url, container_ref, &document_cell, page_slots, alive).await {
                log::error!("{error}");
                error_signal.set(Some(error));
                loading.set(false);
            }
        });
    };

    view! {
        <Script src="/document-viewer/public/pdfium/pdfium.js" on:load=on_script_load />

        <div class="relative h-screen w-screen overflow-auto bg-[#09090b] p-4">
            {move || error_signal.get().map(|error| view! { <p class="p-4 text-error">{error}</p> })}
            <Show when=move || loading.get()>
                <div class="fixed inset-0 z-10 flex items-center justify-center bg-[#09090b]">
                    <span class="loading loading-spinner loading-lg"></span>
                </div>
            </Show> <div node_ref=container_ref class="flex w-full flex-col items-center gap-4"></div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::page_target_width;

    #[test]
    fn page_target_width_uses_container_width_when_available() {
        assert_eq!(page_target_width(800.0, 1024.0, 2.0), 1600);
    }

    #[test]
    fn page_target_width_falls_back_to_window_width() {
        assert_eq!(page_target_width(0.0, 832.0, 1.0), 800);
    }

    #[test]
    fn page_target_width_clamps_to_minimum() {
        assert_eq!(page_target_width(0.0, 0.0, 1.0), 1);
    }
}
