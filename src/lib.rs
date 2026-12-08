//! Crisp live chat for Laravel for Rust, configured from the database.
//!
//! [`CrispSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `crisp` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `crisp` settings group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrispSettings {
    /// Crisp website ID (a UUID). Anything else = no script.
    pub website_id: Option<String>,
    /// Send the signed-in user's name and email to the chat.
    pub identify_users: bool,
    /// Kept for the PHP app (laravel-open-hours); the Rust crate always renders.
    pub only_when_open: bool,
}

impl Settings for CrispSettings {
    const GROUP: &'static str = "crisp";
}

impl CrispSettings {
    /// Whether the website ID is a UUID.
    #[must_use]
    pub fn is_configured(&self) -> bool {
        self.website_id.as_deref().is_some_and(|id| {
            let parts: Vec<&str> = id.split('-').collect();
            parts.iter().map(|part| part.len()).eq([8, 4, 4, 4, 12])
                && parts
                    .iter()
                    .all(|part| part.chars().all(|c| c.is_ascii_hexdigit()))
        })
    }
}

/// The signed-in user sent to the chat when `identify_users` is on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Visitor {
    pub name: Option<String>,
    pub email: Option<String>,
}

/// The Crisp chat loader, or `""` without a valid website ID.
#[must_use]
pub fn script(settings: &CrispSettings, visitor: Option<&Visitor>, nonce: Option<&str>) -> String {
    let Some(id) = settings
        .website_id
        .as_deref()
        .filter(|_| settings.is_configured())
    else {
        return String::new();
    };
    let mut identify = String::new();
    if let Some(visitor) = visitor.filter(|_| settings.identify_users) {
        for (key, value) in [
            ("user:email", &visitor.email),
            ("user:nickname", &visitor.name),
        ] {
            if let Some(value) = value.as_deref().filter(|value| !value.trim().is_empty()) {
                identify.push_str(&format!(
                    "\n    window.$crisp.push([\"set\", \"{key}\", [{}]]);",
                    js(value)
                ));
            }
        }
    }
    format!(
        r#"<script{}>
    window.$crisp = [];
    window.CRISP_WEBSITE_ID = {};{identify}
    (function () {{
        var d = document, s = d.createElement("script");
        s.src = "https://client.crisp.chat/l.js";
        s.async = 1;
        d.getElementsByTagName("head")[0].appendChild(s);
    }})();
</script>"#,
        nonce_attribute(nonce),
        js(id)
    )
}

/// [`script`] with the stored settings and the request's CSP nonce. Pass the signed-in user
/// (your app's user type) as a [`Visitor`].
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render(visitor: Option<&Visitor>) -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<CrispSettings>().await?;
    Ok(script(
        &settings,
        visitor,
        laravel::view::csp_nonce().as_deref(),
    ))
}
