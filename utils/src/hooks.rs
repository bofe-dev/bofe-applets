use std::borrow::Cow;

use leptos::prelude::*;
use leptos_use_preferences::use_preferred_dark;
use url::Url;

const PARAM_FILE_URL: &str = "file_url";
const PARAM_READ_ONLY: &str = "read_only";

#[derive(Clone, Copy)]
pub struct InitParams {
    pub file_url: ReadSignal<Option<Url>>,
    pub read_only: ReadSignal<bool>,
}

pub fn provide_init_params() -> InitParams {
    let (file_url, set_file_url) = signal(None::<Url>);
    let (read_only, set_read_only) = signal(true);

    let init_params = InitParams { file_url, read_only };

    Effect::new(move || {
        if let Ok(href) = window().location().href()
            && let Ok(applet_url) = Url::parse(&href)
        {
            for (key, value) in applet_url.query_pairs() {
                match key {
                    Cow::Borrowed(PARAM_FILE_URL) => {
                        set_file_url.set(Url::parse(&value).ok());
                    }
                    Cow::Borrowed(PARAM_READ_ONLY) => {
                        set_read_only.set(!value.eq_ignore_ascii_case("false"));
                    }
                    _ => {}
                }
            }
        }
    });

    provide_context(init_params);

    init_params
}

pub fn use_app_color_mode() -> Memo<String> {
    let is_dark_preferred = use_preferred_dark();

    Memo::new(move |_| {
        if is_dark_preferred.get() {
            "dark".to_owned()
        } else {
            "light".to_owned()
        }
    })
}

pub fn use_init_params() -> InitParams {
    use_context().expect("Could not get InitParams")
}

pub fn use_file_content_text_resource() -> LocalResource<String> {
    let InitParams { file_url, .. } = use_init_params();

    LocalResource::new(move || async move {
        let Some(file_url) = file_url.get() else {
            return "".to_owned();
        };

        let Ok(response) = gloo_net::http::Request::get(file_url.as_str()).send().await else {
            return "".to_owned();
        };

        if !response.ok() {
            return "".to_owned();
        }

        response.text().await.unwrap_or_default()
    })
}
