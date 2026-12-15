use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_meta::Script;
use pdfium_render::prelude::{PdfDocument, PdfRenderConfig};
use send_wrapper::SendWrapper;
use url::Url;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::js_sys;
use web_sys::{
    Element, HtmlCanvasElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit,
};

use crate::utils::{append_page_canvas, initialize_pdfium, pdfium};

struct ObserverState {
    observer: IntersectionObserver,
    _callback: Closure<dyn FnMut(js_sys::Array, IntersectionObserver)>,
}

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

async fn setup_pdf_viewer(
    url: &str,
    container_ref: NodeRef<Div>,
    document_cell: &Rc<RefCell<Option<PdfDocument<'static>>>>,
    observer_state: &Rc<RefCell<Option<ObserverState>>>,
    loading: RwSignal<bool>,
    error_signal: RwSignal<Option<String>>,
    alive: Rc<Cell<bool>>,
) -> Result<(), String> {
    let pdfium = pdfium()?;
    let pdf_document = pdfium
        .load_pdf_from_fetch(url, None)
        .await
        .map_err(|error| format!("Failed to load PDF: {error}"))?;

    if !alive.get() {
        return Ok(());
    }

    let container = container_ref
        .get()
        .ok_or_else(|| "Viewer container is unavailable".to_owned())?
        .dyn_into::<Element>()
        .map_err(|_| "Viewer container is not an element".to_owned())?;

    let window = window();
    let css_width = if container.client_width() > 0 {
        container.client_width() as f64
    } else {
        window
            .inner_width()
            .ok()
            .and_then(|width| width.as_f64())
            .unwrap_or(1024.0)
            - 32.0
    };
    let pixel_ratio = window.device_pixel_ratio().max(1.0);
    let target_width = ((css_width.max(1.0) * pixel_ratio).round() as i32).max(1);

    let page_count = pdf_document.pages().len();
    if page_count <= 0 {
        return Err("This PDF has no pages.".to_owned());
    }

    let js_document = window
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

    let callback_document = document_cell.clone();
    let callback_alive = alive.clone();
    let callback = Closure::wrap(Box::new(
        move |entries: js_sys::Array, _observer: IntersectionObserver| {
            if !callback_alive.get() {
                return;
            }

            for entry in entries.iter() {
                let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() else {
                    continue;
                };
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

                    match render_page_slot(&target, page_index, document, target_width) {
                        Ok(()) => {
                            loading.set(false);
                        }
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
    ) as Box<dyn FnMut(js_sys::Array, IntersectionObserver)>);

    let options = IntersectionObserverInit::new();
    options.set_root_margin("100% 0px");
    let observer =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
            .map_err(|error| format!("Failed to create page observer: {error:?}"))?;

    if let Some(previous) = observer_state.borrow_mut().take() {
        previous.observer.disconnect();
    }
    for slot in &slots {
        observer.observe(slot);
    }
    *observer_state.borrow_mut() = Some(ObserverState {
        observer,
        _callback: callback,
    });

    Ok(())
}

#[component]
pub fn PdfViewer(url: Url) -> impl IntoView {
    let loading = RwSignal::new(true);
    let error_signal = RwSignal::new(None::<String>);
    let container_ref = NodeRef::<Div>::new();
    let url = url.to_string();

    let document_cell = Rc::new(RefCell::new(None::<PdfDocument<'static>>));
    let observer_state = Rc::new(RefCell::new(None::<ObserverState>));
    let alive = Rc::new(Cell::new(true));

    let cleanup_alive = SendWrapper::new(alive.clone());
    let cleanup_document = SendWrapper::new(document_cell.clone());
    let cleanup_observer = SendWrapper::new(observer_state.clone());
    on_cleanup(move || {
        cleanup_alive.set(false);
        if let Some(state) = cleanup_observer.borrow_mut().take() {
            state.observer.disconnect();
        }
        cleanup_document.borrow_mut().take();
    });

    let on_script_load = move |_| {
        let url = url.clone();
        let document_cell = document_cell.clone();
        let observer_state = observer_state.clone();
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

            if let Err(error) = setup_pdf_viewer(
                &url,
                container_ref,
                &document_cell,
                &observer_state,
                loading,
                error_signal,
                alive,
            )
            .await
            {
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
            </Show>

            <div node_ref=container_ref class="flex w-full flex-col items-center gap-4"></div>
        </div>
    }
}
