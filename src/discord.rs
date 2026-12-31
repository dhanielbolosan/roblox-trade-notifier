//! Talks to Discord through the webhook.
//!
//! It can send, edit and delete messages, and waits when Discord says
//! we're sending too fast. It doesn't know what the messages are about,
//! so every feature can use it.
//!
//! Discord doesn't use HTML. An alert is a list of numbered parts instead:
//! a box with a color bar, text, a picture and buttons.

use std::error::Error;
use std::time::Duration;
use serde::Deserialize;
use serde_json::{Value, json};
use worker::js_sys::Uint8Array;
use worker::{Delay, Method, Response};
use crate::web;

const TOO_MANY_REQUESTS: u16 = 429;
const NOT_FOUND: u16 = 404;
const SILENT_FLAG: u64 = 1 << 12;
const DEFAULT_RETRY_SECONDS: u64 = 5;
const MAX_TRIES: usize = 3;
pub const USES_COMPONENTS_FLAG: u64 = 1 << 15;
pub const ACTION_ROW: u8 = 1;
pub const BUTTON: u8 = 2;
pub const TEXT: u8 = 10;
const MEDIA_GALLERY: u8 = 12;
pub const CONTAINER: u8 = 17;
const LINK_STYLE: u8 = 5;
pub const PICTURE_URL: &str = "attachment://deal.png";
const FORM_BOUNDARY: &str = "deal-notifier-form-boundary";

#[derive(Deserialize)]
struct SentMessage {
    id: String,
}

#[derive(Deserialize)]
struct Channel {
    guild_id: String,
    channel_id: String,
}

struct Content {
    kind: String,
    bytes: Vec<u8>,
}

pub struct Webhook {
    url: String,
}

pub fn build_buttons(links: &[(&str, String)]) -> Value {
    let buttons: Vec<Value> = links
        .iter()
        .map(|(label, url)| {
            json!({ "type": BUTTON, "style": LINK_STYLE, "label": label, "url": url })
        })
        .collect();

    json!({ "type": ACTION_ROW, "components": buttons })
}

pub fn build_alert(color: u32, text: &str, links: &[(&str, String)]) -> Value {
    json!({
        "flags": USES_COMPONENTS_FLAG,
        "components": [{
            "type": CONTAINER,
            "accent_color": color,
            "components": [
                { "type": TEXT, "content": text },
                { "type": MEDIA_GALLERY, "items": [{ "media": { "url": PICTURE_URL } }] },
                build_buttons(links),
            ],
        }],
    })
}

fn build_json(message: &Value) -> Content {
    Content {
        kind: "application/json".to_string(),
        bytes: message.to_string().into_bytes(),
    }
}

fn build_form(message: &Value, picture: &[u8]) -> Content {
    let start = format!(
        "--{FORM_BOUNDARY}\r\n\
        Content-Disposition: form-data; name=\"payload_json\"\r\n\
        Content-Type: application/json\r\n\r\n\
        {message}\r\n\
        --{FORM_BOUNDARY}\r\n\
        Content-Disposition: form-data; name=\"files[0]\"; filename=\"deal.png\"\r\n\
        Content-Type: image/png\r\n\r\n"
    );
    let end = format!("\r\n--{FORM_BOUNDARY}--\r\n");

    Content {
        kind: format!("multipart/form-data; boundary={FORM_BOUNDARY}"),
        bytes: [start.as_bytes(), picture, end.as_bytes()].concat(),
    }
}

async fn send_with_retries(
    method: Method,
    url: &str,
    content: Option<Content>,
) -> Result<Response, Box<dyn Error>> {
    for _ in 0..MAX_TRIES {
        let mut response = match &content {
            Some(content) => {
                let headers = [("Content-Type", content.kind.as_str())];
                let body = Uint8Array::from(content.bytes.as_slice());
                web::send(method.clone(), url, &headers, Some(body.into())).await?
            }
            None => web::send(method.clone(), url, &[], None).await?,
        };
        let status = response.status_code();

        if status == TOO_MANY_REQUESTS {
            let retry_seconds = response
                .headers()
                .get("retry-after")?
                .and_then(|seconds| seconds.parse().ok())
                .unwrap_or(DEFAULT_RETRY_SECONDS);
            Delay::from(Duration::from_secs(retry_seconds + 1)).await;
            continue;
        }

        // A message you deleted yourself is skipped, so it can't fail every check.
        if web::is_success(&response) || status == NOT_FOUND {
            return Ok(response);
        }

        let reason = response.text().await?;
        return Err(format!("Discord answered {status}: {reason}").into());
    }

    Err("Discord is too busy".into())
}

impl Webhook {
    pub fn new(url: String) -> Webhook {
        Webhook { url }
    }

    pub async fn fetch_channel_url(&self) -> Result<String, Box<dyn Error>> {
        let channel: Channel = web::fetch_json(&self.url, &[]).await?;

        Ok(format!(
            "https://discord.com/channels/{}/{}",
            channel.guild_id, channel.channel_id
        ))
    }

    fn message_url(&self, message_id: &str) -> String {
        format!("{}/messages/{message_id}?with_components=true", self.url)
    }

    pub async fn edit_with_picture(
        &self,
        message_id: &str,
        message: &Value,
        picture: &[u8],
    ) -> Result<(), Box<dyn Error>> {
        let mut message = message.clone();
        message["attachments"] = json!([{ "id": 0 }]);

        let form = build_form(&message, picture);
        send_with_retries(Method::Patch, &self.message_url(message_id), Some(form)).await?;

        Ok(())
    }

    pub async fn delete(&self, message_id: &str) -> Result<(), Box<dyn Error>> {
        send_with_retries(Method::Delete, &self.message_url(message_id), None).await?;

        Ok(())
    }

    pub async fn send_silently(
        &self,
        message: &Value,
        picture: &[u8],
    ) -> Result<String, Box<dyn Error>> {
        let mut message = message.clone();
        let flags = message["flags"].as_u64().unwrap_or_default();
        message["flags"] = json!(flags | SILENT_FLAG);

        let url = format!("{}?wait=true&with_components=true", self.url);
        let form = build_form(&message, picture);
        let mut response = send_with_retries(Method::Post, &url, Some(form)).await?;
        let sent_message: SentMessage = serde_json::from_str(&response.text().await?)?;

        Ok(sent_message.id)
    }

    pub async fn edit(&self, message_id: &str, message: &Value) -> Result<(), Box<dyn Error>> {
        let content = build_json(message);
        send_with_retries(Method::Patch, &self.message_url(message_id), Some(content)).await?;

        Ok(())
    }
}
