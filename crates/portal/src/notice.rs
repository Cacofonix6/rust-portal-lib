use askama::{Template, filters::HtmlSafe};

/// A one-line message at the top of a form or section: a status when something worked, an
/// alert when it did not.
///
/// It renders as HTML when placed in a template with `{{ notice }}`; the message itself is
/// escaped.
#[derive(Clone, Debug, Template)]
#[template(path = "notice.html")]
pub struct Notice {
    role: &'static str,
    message: String,
}

impl Notice {
    /// Reports that something worked.
    pub fn status(message: impl Into<String>) -> Self {
        Self {
            role: "status",
            message: message.into(),
        }
    }

    /// Reports that something went wrong and what to do about it.
    pub fn alert(message: impl Into<String>) -> Self {
        Self {
            role: "alert",
            message: message.into(),
        }
    }

    /// The status for a saved form.
    pub fn saved() -> Self {
        Self::status("Saved.")
    }
}

impl HtmlSafe for Notice {}
