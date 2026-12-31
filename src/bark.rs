//! Sends notifications to your iPhone through the Bark app.
//!
//! Tapping one opens its link right away, which Discord can't do.
//! Discord keeps the full log, so these are short.

use std::error::Error;
use serde_json::json;
use worker::Method;
use crate::web;

const BARK_URL: &str = "https://api.day.app/push";
const INTERRUPTION_LEVEL: &str = "timeSensitive";
const SOUND: &str = "alarm";

pub struct Notification<'text> {
    pub title: &'text str,
    pub text: &'text str,
    pub link: &'text str,
}

pub struct Bark {
    device_key: String,
}

impl Bark {
    pub fn new(device_key: String) -> Bark {
        Bark { device_key }
    }

    pub async fn send(&self, notification: &Notification<'_>) -> Result<(), Box<dyn Error>> {
        let message = json!({
            "device_key": self.device_key,
            "title": notification.title,
            "body": notification.text,
            "url": notification.link,
            "level": INTERRUPTION_LEVEL,
            "sound": SOUND,
        });

        let response = web::send_json(Method::Post, BARK_URL, &[], &message).await?;
        if !web::is_success(&response) {
            return Err(format!("Bark answered {}", response.status_code()).into());
        }

        Ok(())
    }
}
