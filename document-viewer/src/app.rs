use leptos::prelude::*;
use leptos_meta::{Html, Meta, Title, provide_meta_context};
use url::Url;

use crate::components::PdfViewer;

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    let file_url = RwSignal::new(None::<Url>);

    Effect::new(move || {
        if let Ok(href) = window().location().href()
            && let Ok(applet_url) = Url::parse(&href)
        {
            file_url.set(applet_url.query_pairs().find_map(|(key, value)| {
                if key == "file_url" {
                    Url::parse(&value).ok()
                } else {
                    None
                }
            }));
        }
    });

    view! {
        <Html attr:lang="en" attr:dir="ltr" attr:data-theme="dark" />

        // sets the document title
        <Title text="Document Viewer" />

        // injects metadata in the <head> of the page
        <Meta charset="UTF-8" />
        <Meta
            name="viewport"
            content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=0, viewport-fit: cover"
        />

        {move || {
            file_url
                .get()
                .map(|url| view! { <PdfViewer url=url /> })
        }}
    }
}
