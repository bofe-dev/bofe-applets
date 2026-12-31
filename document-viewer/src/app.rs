use leptos::prelude::*;
use leptos_meta::{Html, Meta, Title, provide_meta_context};

use bofe_applets_utils::hooks::{InitParams, provide_init_params, use_app_color_mode};

use crate::components::PdfViewer;

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();
    let InitParams { file_url, .. } = provide_init_params();
    let app_color_mode = use_app_color_mode();

    view! {
        <Html attr:lang="en" attr:dir="ltr" attr:data-theme=app_color_mode />

        // sets the document title
        <Title text="Document Viewer" />

        // injects metadata in the <head> of the page
        <Meta charset="UTF-8" />
        <Meta
            name="viewport"
            content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=0, viewport-fit: cover"
        />

        {move || { file_url.get().map(|url| view! { <PdfViewer url=url /> }) }}
    }
}
