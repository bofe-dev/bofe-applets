use leptos::html::Textarea;
use leptos::prelude::*;
use leptos_meta::{Html, Meta, Title, provide_meta_context};

use bofe_components::components::{Btn, Dropdown, DropdownContent};
use bofe_components::enums::{Alignment, Modifier, Size, Style};
use bofe_components::icons;

use bofe_applets_utils::hooks::{InitParams, provide_init_params, use_app_color_mode, use_file_content_text_resource};
use bofe_applets_utils::utils::{Payload, PayloadAction, send_payload};

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();
    let InitParams { read_only, .. } = provide_init_params();
    let app_color_mode = use_app_color_mode();

    let file_content_text_resource = use_file_content_text_resource();
    let textarea_ref = NodeRef::<Textarea>::new();

    view! {
        <Html attr:lang="en" attr:dir="ltr" attr:data-theme=app_color_mode />

        // sets the document title
        <Title text="Text Editor" />

        // injects metadata in the <head> of the page
        <Meta charset="UTF-8" />
        <Meta
            name="viewport"
            content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=0, viewport-fit: cover"
        />

        <textarea node_ref=textarea_ref class="textarea font-mono w-full h-screen resize-none" readonly=read_only>
            {move || file_content_text_resource.get()}
        </textarea>

        <Show when=move || !read_only.get()>
            <div class="absolute top-2 right-2">
                <Dropdown alignment=Alignment::End>
                    <Btn modifiers=vec![Modifier::Square] size=Size::Sm style=Style::Outline>
                        <icons::EllipsisVertical />
                    </Btn>

                    <DropdownContent class="mt-3">
                        <ul class="menu menu-sm">
                            <li>
                                <button
                                    role="button"
                                    on:click=move |event| {
                                        event.prevent_default();
                                        let content = textarea_ref
                                            .get()
                                            .map(|textarea| textarea.value())
                                            .unwrap_or_default();
                                        send_payload(
                                            &Payload {
                                                content: content.into(),
                                                file_name: None,
                                                file_type: None,
                                                action: PayloadAction::Save,
                                            },
                                        );
                                    }
                                >
                                    <icons::Save />

                                    "Save"
                                </button>
                            </li>
                        </ul>
                    </DropdownContent>
                </Dropdown>
            </div>
        </Show>
    }
}
