use leptos::prelude::window;
use pdfium_render::prelude::{PdfBitmap, Pdfium};
use std::sync::OnceLock;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{CanvasRenderingContext2d, Element, HtmlCanvasElement, ImageData};
use web_sys::js_sys;

static PDFIUM: OnceLock<Pdfium> = OnceLock::new();

pub(super) fn pdfium() -> Result<&'static Pdfium, String> {
    if let Some(pdfium) = PDFIUM.get() {
        return Ok(pdfium);
    }

    let bindings = Pdfium::bind_to_system_library()
        .map_err(|error| format!("Failed to initialize PDFium: {error}"))?;
    let _ = PDFIUM.set(Pdfium::new(bindings));

    PDFIUM
        .get()
        .ok_or_else(|| "Failed to initialize PDFium".to_owned())
}

pub(super) async fn initialize_pdfium() -> Result<(), String> {
    let window = window();

    let pdfium_module = js_sys::Reflect::get(&window, &JsValue::from_str("PDFiumModule"))
        .map_err(|error| format!("PDFiumModule is unavailable: {error:?}"))?;
    let pdfium_module: js_sys::Function = pdfium_module
        .dyn_into()
        .map_err(|_| "PDFiumModule is not a function".to_owned())?;

    let module_promise: js_sys::Promise = pdfium_module
        .call0(&JsValue::UNDEFINED)
        .map_err(|error| format!("Failed to load PDFium: {error:?}"))?
        .dyn_into()
        .map_err(|_| "PDFiumModule did not return a promise".to_owned())?;
    let pdfium_module = JsFuture::from(module_promise)
        .await
        .map_err(|error| format!("Failed to load PDFium: {error:?}"))?;

    let wasm_bindings = js_sys::Reflect::get(&window, &JsValue::from_str("wasmBindings"))
        .map_err(|error| format!("wasmBindings is unavailable: {error:?}"))?;
    let initialize = js_sys::Reflect::get(
        &wasm_bindings,
        &JsValue::from_str("initialize_pdfium_render"),
    )
    .map_err(|error| format!("initialize_pdfium_render is unavailable: {error:?}"))?;
    let initialize: js_sys::Function = initialize
        .dyn_into()
        .map_err(|_| "initialize_pdfium_render is not a function".to_owned())?;

    let initialized = initialize
        .call3(
            &wasm_bindings,
            &pdfium_module,
            &wasm_bindings,
            &JsValue::from_bool(false),
        )
        .map_err(|error| format!("Failed to initialize PDFium: {error:?}"))?
        .as_bool()
        .unwrap_or(false);

    if !initialized {
        return Err("Failed to initialize PDFium".to_owned());
    }

    Ok(())
}

pub(super) fn append_page_canvas(container: &Element, bitmap: &PdfBitmap) -> Result<(), String> {
    let document = window()
        .document()
        .ok_or_else(|| "Document is unavailable".to_owned())?;

    let canvas = document
        .create_element("canvas")
        .map_err(|error| format!("Failed to create canvas: {error:?}"))?
        .dyn_into::<HtmlCanvasElement>()
        .map_err(|_| "Created element is not a canvas".to_owned())?;

    let width = bitmap.width() as u32;
    let height = bitmap.height() as u32;
    canvas.set_width(width);
    canvas.set_height(height);
    canvas.set_class_name("block h-auto w-full");

    let context = canvas
        .get_context("2d")
        .map_err(|error| format!("Failed to get 2D canvas context: {error:?}"))?
        .ok_or_else(|| "2D canvas context is unavailable".to_owned())?
        .dyn_into::<CanvasRenderingContext2d>()
        .map_err(|_| "Canvas context is not 2D".to_owned())?;

    let rgba = bitmap.as_rgba_bytes();
    let image_data =
        ImageData::new_with_u8_clamped_array_and_sh(Clamped(rgba.as_slice()), width, height)
            .map_err(|error| format!("Failed to create image data: {error:?}"))?;

    context
        .put_image_data(&image_data, 0.0, 0.0)
        .map_err(|error| format!("Failed to draw PDF page: {error:?}"))?;

    container
        .append_child(&canvas)
        .map_err(|error| format!("Failed to append PDF page: {error:?}"))?;

    Ok(())
}
