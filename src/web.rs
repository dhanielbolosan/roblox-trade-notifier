//! Makes web requests. Every feature uses this to talk to other websites.

use std::error::Error;
use serde::de::DeserializeOwned;
use serde_json::Value;
use worker::wasm_bindgen::JsValue;
use worker::web_sys::AbortSignal;
use worker::{Fetch, Headers, Method, Request, RequestInit, Response};

const USER_AGENT: &str = "roblox-trade-notifier";
const REQUEST_TIMEOUT_MILLISECONDS: u32 = 10_000;

pub fn is_success(response: &Response) -> bool {
    (200..300).contains(&response.status_code())
}

pub async fn send(
    method: Method,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<JsValue>,
) -> Result<Response, Box<dyn Error>> {
    let request_headers = Headers::new();
    request_headers.set("User-Agent", USER_AGENT)?;
    for (name, value) in headers {
        request_headers.set(name, value)?;
    }

    let mut options = RequestInit::new();
    options
        .with_method(method)
        .with_headers(request_headers)
        .with_body(body);
    let request = Request::new_with_init(url, &options)?;
    let timeout = AbortSignal::timeout_with_u32(REQUEST_TIMEOUT_MILLISECONDS).into();

    Ok(Fetch::Request(request).send_with_signal(&timeout).await?)
}

pub async fn send_json(
    method: Method,
    url: &str,
    headers: &[(&str, &str)],
    message: &Value,
) -> Result<Response, Box<dyn Error>> {
    let mut json_headers = vec![("Content-Type", "application/json")];
    json_headers.extend(headers);

    send(method, url, &json_headers, Some(message.to_string().into())).await
}

pub async fn fetch(url: &str, headers: &[(&str, &str)]) -> Result<Response, Box<dyn Error>> {
    let response = send(Method::Get, url, headers, None).await?;
    if !is_success(&response) {
        let website = url.split('/').nth(2).unwrap_or_default();
        return Err(format!("{website} answered {}", response.status_code()).into());
    }

    Ok(response)
}

pub async fn fetch_json<Answer: DeserializeOwned>(
    url: &str,
    headers: &[(&str, &str)],
) -> Result<Answer, Box<dyn Error>> {
    let text = fetch(url, headers).await?.text().await?;

    Ok(serde_json::from_str(&text)?)
}
