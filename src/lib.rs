//! MIME decoding and conservative reading-mode HTML for isolated system WebViews.
use ammonia::{Builder, UrlRelative};
use mail_parser::MessageParser;
use serde::Serialize;
use std::collections::HashSet;

pub const MAX_MESSAGE_BYTES: usize = 25 * 1024 * 1024;
pub const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_HEADER_BYTES: usize = 8 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct Message {
    pub subject: String,
    pub sender: String,
    pub sender_address: String,
    pub recipient: String,
    pub text: String,
    pub html: String,
    pub attachment_count: usize,
}

pub fn parse(raw: &[u8]) -> Result<Message, &'static str> {
    if raw.len() > MAX_MESSAGE_BYTES {
        return Err("Message exceeds the 25 MB import limit");
    }
    let message = MessageParser::default()
        .parse(raw)
        .ok_or("Invalid email message")?;
    let from = message.from().and_then(|a| a.first());
    let html = message.body_html(0).unwrap_or_default().into_owned();
    let text = message.body_text(0).unwrap_or_default().into_owned();
    if html.len() > MAX_BODY_BYTES || text.len() > MAX_BODY_BYTES {
        return Err("Message body exceeds the 2 MB reading limit");
    }
    let parsed = Message {
        subject: message.subject().unwrap_or("(No subject)").to_owned(),
        sender: from
            .and_then(|a| a.name())
            .or_else(|| from.and_then(|a| a.address()))
            .unwrap_or("Unknown sender")
            .to_owned(),
        sender_address: from.and_then(|a| a.address()).unwrap_or("").to_owned(),
        recipient: message
            .to()
            .and_then(|a| a.first())
            .and_then(|a| a.address())
            .unwrap_or("")
            .to_owned(),
        text,
        html,
        attachment_count: message.attachment_count(),
    };
    if [
        &parsed.subject,
        &parsed.sender,
        &parsed.sender_address,
        &parsed.recipient,
    ]
    .iter()
    .any(|value| value.len() > MAX_HEADER_BYTES)
    {
        return Err("Message header exceeds the 8 KB reading limit");
    }
    Ok(parsed)
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// No sender CSS, active content or images are retained in this reading mode.
/// Hosts must also disable JS, isolate storage and intercept navigation/requests.
pub fn render(html: &str, plain: &str, dark: bool) -> Result<String, &'static str> {
    if html.len() > MAX_BODY_BYTES || plain.len() > MAX_BODY_BYTES {
        return Err("Message body is too large");
    }
    let content = if html.trim().is_empty() {
        format!("<pre>{}</pre>", escape(plain))
    } else {
        Builder::default()
            .rm_tags(&[
                "img", "picture", "source", "video", "audio", "svg", "math", "style",
            ])
            .url_schemes(HashSet::from(["https", "http", "mailto"]))
            .url_relative(UrlRelative::Deny)
            .link_rel(Some("noreferrer noopener"))
            .clean(html)
            .to_string()
    };
    let (fg, muted, link) = if dark {
        ("#ECECF3", "#A9A8B8", "#BDB1FF")
    } else {
        ("#252332", "#696577", "#6244B5")
    };
    Ok(format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; font-src vellum-resource:; base-uri 'none'; form-action 'none'"><style>:root{{color-scheme:{scheme}}}body{{margin:0 auto;padding:8px 0;max-width:72ch;color:{fg};background:transparent;font:14px/1.65 Inter,system-ui,sans-serif;overflow-wrap:anywhere}}a{{color:{link};text-underline-offset:3px}}pre{{white-space:pre-wrap;font:inherit}}blockquote{{margin:1em 0;padding-left:16px;border-left:1px solid {muted};color:{muted}}}table{{max-width:100%;border-collapse:collapse}}td,th{{padding:6px}}*{{max-width:100%;box-sizing:border-box}}::selection{{background:#A99AE066}}</style></head><body>{content}</body></html>"#,
        scheme = if dark { "dark" } else { "light" }
    ))
}
