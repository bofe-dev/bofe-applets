use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use serde::{Deserialize, Serialize};

/// Actions supported by applet messages.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum PayloadAction {
    Save,
    SaveAs,
}

/// JSON payload posted by an applet when saving its content.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Payload {
    /// Base64-encoded on the wire.
    #[serde(serialize_with = "serialize_base64", deserialize_with = "deserialize_base64")]
    pub content: Bytes,
    /// Ignored in Save. Required for SaveAs.
    pub file_name: Option<String>,
    /// Ignored in Save. Required for SaveAs.
    pub file_type: Option<String>,
    #[serde(rename = "type")]
    pub action: PayloadAction,
}

/// Encodes binary content as base64 for the applet save message.
fn serialize_base64<S>(content: &Bytes, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&STANDARD.encode(content))
}

/// Decodes the base64-encoded binary content of an applet save payload.
fn deserialize_base64<'de, D>(deserializer: D) -> Result<Bytes, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let content = String::deserialize(deserializer)?;

    STANDARD
        .decode(content)
        .map(Bytes::from)
        .map_err(serde::de::Error::custom)
}

/// Serializes an applet payload as JSON and posts it to the parent window.
///
/// Uses `"*"` because applets are served from a different origin than the host application.
pub fn send_payload(payload: &Payload) {
    let Ok(message) = serde_json::to_string(payload) else {
        return;
    };

    if let Ok(Some(parent)) = window().parent() {
        let _ = parent.post_message(&JsValue::from_str(&message), "*");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_serializes_save_payload_as_base64_json() {
        let payload = Payload {
            content: Bytes::from_static(b"saved content"),
            file_name: None,
            file_type: Some("text/plain".to_owned()),
            action: PayloadAction::Save,
        };

        assert_eq!(
            serde_json::to_string(&payload).unwrap(),
            r#"{"content":"c2F2ZWQgY29udGVudA==","file_name":null,"file_type":"text/plain","type":"Save"}"#
        );
    }

    #[test]
    fn payload_deserializes_save_as_payload_with_binary_content() {
        let payload: Payload = serde_json::from_str(
            r#"{"type":"SaveAs","content":"AAEC/w==","file_name":"notes.bin","file_type":"application/octet-stream"}"#,
        )
        .unwrap();

        assert_eq!(payload.action, PayloadAction::SaveAs);
        assert_eq!(payload.content.as_ref(), &[0, 1, 2, 255]);
        assert_eq!(payload.file_name.as_deref(), Some("notes.bin"));
        assert_eq!(payload.file_type.as_deref(), Some("application/octet-stream"));
    }

    #[test]
    fn payload_deserializing_invalid_base64_returns_err() {
        let result = serde_json::from_str::<Payload>(r#"{"type":"Save","content":"not valid base64!"}"#);

        assert!(result.is_err());
    }
}
