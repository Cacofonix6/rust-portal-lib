use axum::{
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, IntoResponseParts, Response, ResponseParts},
};
use serde_json::{Map, Value, json};

use crate::error::PortalError;

/// The htmx event the portal's script turns into toasts.
const EVENT: &str = "portal-toast";

/// A short message that pops up in the corner of the portal. Info and success go after five
/// seconds and warnings after eight; errors stay until they are dismissed. Hovering a toast
/// keeps it open.
///
/// Add it to a response, alone or with others: `(Toast::success("Deleted."), cx.section(..))`.
/// Returned by itself, it answers `204 No Content`, so htmx shows the toast and swaps nothing.
/// It travels in htmx's `HX-Trigger` header, so it only shows for htmx requests, which every
/// link and form in the portal makes. It still shows when the response swaps nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    kind: &'static str,
    message: String,
}

impl Toast {
    /// Tells the user something worth knowing that needs nothing from them.
    pub fn info(message: impl Into<String>) -> Self {
        Self::new("info", message)
    }

    /// Confirms that something worked, in the words of the action: "Deleted the job."
    pub fn success(message: impl Into<String>) -> Self {
        Self::new("success", message)
    }

    /// Flags something that worked but needs attention soon.
    pub fn warning(message: impl Into<String>) -> Self {
        Self::new("warning", message)
    }

    /// Reports what went wrong and what to do about it.
    pub fn error(message: impl Into<String>) -> Self {
        Self::new("error", message)
    }

    fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

impl IntoResponseParts for Toast {
    type Error = PortalError;

    /// Adds the toast to the response's `HX-Trigger` events, keeping any already there.
    fn into_response_parts(
        self,
        mut response: ResponseParts,
    ) -> Result<ResponseParts, PortalError> {
        let headers = response.headers_mut();

        let mut events = match headers.get("hx-trigger") {
            Some(existing) => events(existing.to_str()?)?,
            None => Map::new(),
        };

        let toasts = events.entry(EVENT).or_insert_with(|| Value::Array(vec![]));

        if !toasts.is_array() {
            *toasts = Value::Array(vec![]);
        }

        if let Value::Array(toasts) = toasts {
            toasts.push(json!({ "kind": self.kind, "message": self.message }));
        }

        let value = ascii_json(&Value::Object(events))?;
        headers.insert("hx-trigger", HeaderValue::try_from(value)?);

        Ok(response)
    }
}

impl IntoResponse for Toast {
    fn into_response(self) -> Response {
        (StatusCode::NO_CONTENT, self, ()).into_response()
    }
}

/// The events in an `HX-Trigger` value: a JSON object, or a list of event names.
fn events(header: &str) -> serde_json::Result<Map<String, Value>> {
    if header.trim_start().starts_with('{') {
        return serde_json::from_str(header);
    }

    Ok(header
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| (name.to_owned(), Value::Null))
        .collect())
}

/// Writes `value` as JSON with every non-ASCII character escaped. Browsers read header bytes
/// as Latin-1, so anything else would arrive garbled.
fn ascii_json(value: &Value) -> serde_json::Result<String> {
    let json = serde_json::to_string(value)?;
    let mut ascii = String::with_capacity(json.len());

    for c in json.chars() {
        if c.is_ascii() {
            ascii.push(c);
        } else {
            for unit in c.encode_utf16(&mut [0; 2]) {
                ascii.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }

    Ok(ascii)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(response: impl IntoResponse) -> String {
        response.into_response().headers()["hx-trigger"]
            .to_str()
            .unwrap()
            .to_owned()
    }

    #[test]
    fn carries_the_toast_as_an_htmx_event() {
        let header = trigger((Toast::success("Saved."), StatusCode::OK));

        assert_eq!(
            header,
            r#"{"portal-toast":[{"kind":"success","message":"Saved."}]}"#
        );
    }

    #[test]
    fn several_toasts_share_the_event() {
        let header = trigger((Toast::success("One"), Toast::error("Two"), "body"));
        let events: Value = serde_json::from_str(&header).unwrap();

        assert_eq!(events[EVENT].as_array().unwrap().len(), 2);
        assert_eq!(events[EVENT][1]["kind"], "error");
    }

    #[test]
    fn keeps_events_already_triggered() {
        let header = trigger(([("hx-trigger", "refresh, other")], Toast::error("Two"), ()));
        let events: Value = serde_json::from_str(&header).unwrap();

        assert!(events["refresh"].is_null());
        assert!(events["other"].is_null());
        assert_eq!(events[EVENT][0]["message"], "Two");
    }

    #[test]
    fn each_kind_names_itself() {
        let kinds = [
            Toast::info(""),
            Toast::success(""),
            Toast::warning(""),
            Toast::error(""),
        ]
        .map(|toast| toast.kind);

        assert_eq!(kinds, ["info", "success", "warning", "error"]);
    }

    #[test]
    fn alone_it_swaps_nothing() {
        let response = Toast::info("Started.").into_response();

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(response.headers().contains_key("hx-trigger"));
    }

    #[test]
    fn escapes_non_ascii() {
        let header = trigger(Toast::warning("Café – done 🎉"));

        assert!(header.is_ascii());

        let events: Value = serde_json::from_str(&header).unwrap();
        assert_eq!(events[EVENT][0]["message"], "Café – done 🎉");
    }
}
