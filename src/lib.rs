//! The start of the program, which runs on Cloudflare.
//!
//! Cloudflare starts it in three ways:
//! - An alarm goes off every few seconds and checks for deals.
//! - Discord sends a web request when you use a command.
//! - A timer runs every minute and restarts the alarm if it ever stopped.
//!
//! While deals are off, the alarm stays stopped.
//!
//! Some Rust you'll see in every file:
//! - `?` after a call means "if this failed, stop here and pass the error up".
//! - `Option` means a value that may be missing: `Some(value)` or `None`.
//! - `&` lends a value to a function, and `&mut` lets the function change it.
//! - `async` and `.await` let the program wait for the internet without blocking.

mod bark;
mod bot;
mod commands;
mod database;
mod deals;
mod discord;
mod roblox;
mod web;

use std::cell::RefCell;
use std::error::Error;
use std::time::Duration;
use serde_json::Value;
use worker::{
    Context, DurableObject, Env, Method, Request, RequestInit, Response, ScheduleContext,
    ScheduledEvent, State, Stub, console_error, durable_object, event, wasm_bindgen,
};
use bark::Bark;
use discord::Webhook;

const CHECK_INTERVAL: Duration = Duration::from_secs(2);
const ERROR_WAIT: Duration = Duration::from_secs(30);
const NOTIFIER_NAME: &str = "main";
const COMMAND_URL: &str = "https://notifier/command";
const WAKE_UP_URL: &str = "https://notifier/wake-up";

#[durable_object]
pub struct TradeNotifier {
    state: State,
    env: Env,
    deals: RefCell<Option<deals::Notifier>>,
}

fn find_notifier(env: &Env) -> worker::Result<Stub> {
    env.durable_object("TRADE_NOTIFIER")?
        .get_by_name(NOTIFIER_NAME)
}

fn read_roblox_cookie(env: &Env) -> Option<String> {
    env.secret("ROBLOX_COOKIE")
        .ok()
        .map(|cookie| cookie.to_string())
}

impl TradeNotifier {
    async fn start_deals(&self) -> Result<deals::Notifier, Box<dyn Error>> {
        let database = self.state.storage().sql();
        database::create_tables(&database)?;

        let bot_token = self.env.secret("DISCORD_BOT_TOKEN")?.to_string();
        if let Err(error) = bot::register_commands(&database, &bot_token).await {
            console_error!("Couldn't register commands: {error}");
        }

        let webhook = Webhook::new(self.env.secret("DISCORD_WEBHOOK_URL")?.to_string());
        let bark = Bark::new(self.env.secret("BARK_DEVICE_KEY")?.to_string());
        let roblox_cookie = read_roblox_cookie(&self.env);

        deals::Notifier::new(database, webhook, bark, roblox_cookie).await
    }

    async fn check_deals(&self) -> Result<(), Box<dyn Error>> {
        let running_deals = self.deals.take();
        let mut deals = match running_deals {
            Some(deals) => deals,
            None => self.start_deals().await?,
        };

        let result = deals.check().await;
        self.deals.replace(Some(deals));

        result
    }

    async fn answer_command(&self, interaction: &Value) -> worker::Result<Response> {
        let database = self.state.storage().sql();
        database::create_tables(&database)?;

        let owner_id = self.env.secret("DISCORD_OWNER_ID")?.to_string();
        let roblox_cookie = read_roblox_cookie(&self.env);
        let answer = bot::answer(interaction, &owner_id, &database, roblox_cookie.as_deref()).await;

        Response::from_json(&answer)
    }

    fn is_deals_enabled(&self) -> Result<bool, Box<dyn Error>> {
        let database = self.state.storage().sql();
        database::create_tables(&database)?;

        deals::is_enabled(&database)
    }

    async fn wake_up(&self) -> worker::Result<Response> {
        let is_enabled = self
            .is_deals_enabled()
            .map_err(|error| worker::Error::RustError(error.to_string()))?;
        let storage = self.state.storage();
        if is_enabled && storage.get_alarm().await?.is_none() {
            storage.set_alarm(CHECK_INTERVAL).await?;
        }

        Response::ok("Awake")
    }
}

impl DurableObject for TradeNotifier {
    fn new(state: State, env: Env) -> Self {
        Self {
            state,
            env,
            deals: RefCell::new(None),
        }
    }

    async fn fetch(&self, mut request: Request) -> worker::Result<Response> {
        if request.url()?.as_str() == COMMAND_URL {
            return self.answer_command(&request.json().await?).await;
        }

        self.wake_up().await
    }

    async fn alarm(&self) -> worker::Result<Response> {
        // Checking while deals are off would use up Cloudflare's free daily limit.
        if matches!(self.is_deals_enabled(), Ok(false)) {
            return Response::ok("Deals are off");
        }

        let wait = match self.check_deals().await {
            Ok(()) => CHECK_INTERVAL,
            Err(error) => {
                console_error!("Check failed, trying again soon: {error}");
                ERROR_WAIT
            }
        };
        self.state.storage().set_alarm(wait).await?;

        Response::ok("Checked")
    }
}

#[event(fetch)]
async fn answer_request(
    mut request: Request,
    env: Env,
    _context: Context,
) -> worker::Result<Response> {
    if request.method() != Method::Post || request.path() != "/discord" {
        return Response::error("Not found", 404);
    }

    let signature = request.headers().get("X-Signature-Ed25519")?;
    let timestamp = request.headers().get("X-Signature-Timestamp")?;
    let body = request.text().await?;
    let public_key = env.secret("DISCORD_PUBLIC_KEY")?.to_string();
    let signed_text = format!("{}{body}", timestamp.unwrap_or_default());
    if !bot::is_from_discord(&public_key, &signature.unwrap_or_default(), &signed_text) {
        return Response::error("Wrong signature", 401);
    }

    let interaction: Value = serde_json::from_str(&body)?;
    if bot::is_ping(&interaction) {
        return Response::from_json(&bot::build_pong());
    }

    let mut options = RequestInit::new();
    options
        .with_method(Method::Post)
        .with_body(Some(body.into()));
    let command = Request::new_with_init(COMMAND_URL, &options)?;

    find_notifier(&env)?.fetch_with_request(command).await
}

#[event(scheduled)]
async fn keep_awake(_event: ScheduledEvent, env: Env, _context: ScheduleContext) {
    let result = match find_notifier(&env) {
        Ok(notifier) => notifier.fetch_with_str(WAKE_UP_URL).await,
        Err(error) => Err(error),
    };

    if let Err(error) = result {
        console_error!("Couldn't wake the notifier: {error}");
    }
}
