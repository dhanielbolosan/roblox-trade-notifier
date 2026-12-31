//! The start of the program, which runs on Cloudflare.
//!
//! Cloudflare starts it in four ways:
//! - An alarm goes off every few seconds and checks for deals.
//! - Discord sends a web request when you use the menu.
//! - The browser extension sends a web request when a trade changes or an item sells.
//! - A timer runs every minute. It checks your items and trade ads, posts your
//!   own ads, and restarts a stopped alarm.
//!
//! While deals are off, the alarm stays stopped.
//!
//! Some Rust you'll see in every file:
//! - `?` after a call means "if this failed, stop here and pass the error up".
//! - `Option` means a value that may be missing: `Some(value)` or `None`.
//! - `&` lends a value to a function, and `&mut` lets the function change it.
//! - `async` and `.await` let the program wait for the internet without blocking.

mod ads;
mod bark;
mod bot;
mod database;
mod deals;
mod discord;
mod extension;
mod items;
mod menu;
mod my_ads;
mod offer;
mod picture;
mod roblox;
mod rolimons;
mod trade_card;
mod trades;
mod web;

use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;
use std::time::Duration;
use serde_json::{Value, json};
use worker::{
    Context, DurableObject, Env, Method, Request, RequestInit, Response, ScheduleContext,
    ScheduledEvent, SqlStorage, State, Stub, console_error, durable_object, event, wasm_bindgen,
};
use bark::Bark;
use discord::Webhook;
use rolimons::{ItemValues, fetch_item_values};

const CHECK_INTERVAL: Duration = Duration::from_secs(2);
const ERROR_WAIT: Duration = Duration::from_secs(30);
const NOTIFIER_NAME: &str = "main";
const COMMAND_URL: &str = "https://notifier/command";
const EXTENSION_SETTINGS_URL: &str = "https://notifier/extension-settings";
const TRADE_ALERT_URL: &str = "https://notifier/trade-alert";
const SALE_ALERT_URL: &str = "https://notifier/sale-alert";
const EXTENSION_PATH: &str = "/extension";
const SALES_PATH: &str = "/extension/sales";
const WAKE_UP_URL: &str = "https://notifier/wake-up";

#[durable_object]
pub struct TradeNotifier {
    state: State,
    env: Env,
    deals: RefCell<Option<deals::Notifier>>,
    item_values: RefCell<Rc<ItemValues>>,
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

fn read_rolimons_account(env: &Env) -> Result<my_ads::Account, Box<dyn Error>> {
    let rolimons_cookie = env
        .secret("ROLIMONS_COOKIE")
        .ok()
        .map(|cookie| cookie.to_string());

    Ok(my_ads::Account {
        user_id: env.secret("ROBLOX_USER_ID")?.to_string().parse()?,
        rolimons_cookie,
    })
}

fn build_post(url: &str, body: String) -> worker::Result<Request> {
    let mut options = RequestInit::new();
    options
        .with_method(Method::Post)
        .with_body(Some(body.into()));

    Request::new_with_init(url, &options)
}

impl TradeNotifier {
    fn open_database(&self) -> worker::Result<SqlStorage> {
        let database = self.state.storage().sql();
        database::create_tables(&database)?;

        Ok(database)
    }

    async fn start_deals(&self) -> Result<deals::Notifier, Box<dyn Error>> {
        let database = self.open_database()?;
        let (webhook, bark) = self.build_senders()?;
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

    async fn load_item_values(&self) -> Result<Rc<ItemValues>, Box<dyn Error>> {
        // Every check refreshes these, so they're only fetched right after a restart.
        if self.item_values.borrow().is_empty() {
            let item_values = fetch_item_values().await?;
            self.item_values.replace(Rc::new(item_values));
        }

        Ok(self.item_values.borrow().clone())
    }

    async fn answer_command(&self, interaction: &Value) -> worker::Result<Response> {
        let database = self.open_database()?;
        let owner_id = self.env.secret("DISCORD_OWNER_ID")?.to_string();
        let roblox_cookie = read_roblox_cookie(&self.env);
        let rolimons_account = read_rolimons_account(&self.env)
            .map_err(|error| worker::Error::RustError(error.to_string()))?;
        let item_values = self.load_item_values().await.unwrap_or_default();
        let answer = bot::answer(
            interaction,
            &owner_id,
            &database,
            roblox_cookie.as_deref(),
            &rolimons_account,
            &item_values,
        )
        .await;

        Response::from_json(&answer)
    }

    async fn run_checks(&self) -> Result<bool, Box<dyn Error>> {
        let is_enabled = deals::is_enabled(&self.open_database()?)?;
        if is_enabled {
            self.check_deals().await?;
        }

        Ok(is_enabled)
    }

    fn build_senders(&self) -> worker::Result<(Webhook, Bark)> {
        let webhook = Webhook::new(self.env.secret("DISCORD_WEBHOOK_URL")?.to_string());
        let bark = Bark::new(self.env.secret("BARK_DEVICE_KEY")?.to_string());

        Ok((webhook, bark))
    }

    async fn send_trade_alert(&self, report: trades::TradeReport) -> Result<(), Box<dyn Error>> {
        let database = self.open_database()?;
        if report.is_completed() {
            items::note_trade(
                &database,
                &report.given_names(),
                &report.received_item_ids(),
            )?;
        }
        if !trades::is_enabled(&database)? {
            return Ok(());
        }

        let (webhook, bark) = self.build_senders()?;

        trades::Notifier::new(&database, webhook, bark)
            .send_alert(report)
            .await
    }

    async fn send_sale_alert(&self, sale: items::SaleReport) -> Result<(), Box<dyn Error>> {
        let database = self.open_database()?;
        let (webhook, bark) = self.build_senders()?;

        items::Notifier::new(&database, webhook, bark)
            .send_sale(sale)
            .await
    }

    async fn check_items(&self) -> Result<(), Box<dyn Error>> {
        let database = self.open_database()?;
        let (webhook, bark) = self.build_senders()?;
        let user_id = self.env.secret("ROBLOX_USER_ID")?.to_string();

        let item_values = items::Notifier::new(&database, webhook, bark)
            .check(&user_id)
            .await?;
        self.item_values.replace(Rc::new(item_values));

        Ok(())
    }

    async fn check_ads(&self) -> Result<(), Box<dyn Error>> {
        let database = self.open_database()?;
        let (webhook, bark) = self.build_senders()?;
        let item_values = self.load_item_values().await?;

        ads::Notifier::new(&database, webhook, bark)
            .check(&item_values)
            .await
    }

    async fn post_my_ads(&self) -> Result<(), Box<dyn Error>> {
        let database = self.open_database()?;
        let (_, bark) = self.build_senders()?;
        let rolimons_account = read_rolimons_account(&self.env)?;
        let item_values = self.load_item_values().await?;

        my_ads::Poster::new(&database, &rolimons_account)
            .check(&item_values, &bark)
            .await
    }

    fn answer_alert(&self, result: Result<(), Box<dyn Error>>) -> worker::Result<Response> {
        match result {
            Ok(()) => Response::ok("Sent"),
            Err(error) => {
                console_error!("Couldn't send an alert: {error}");
                Response::error("Couldn't send it", 500)
            }
        }
    }

    fn load_extension_settings(&self) -> Result<Value, Box<dyn Error>> {
        let database = self.open_database()?;

        Ok(json!({
            "isCheckingTrades": trades::is_enabled(&database)?,
            "isCheckingSales": items::is_enabled(&database)?,
            "hiddenParts": extension::load_hidden_parts(&database)?,
        }))
    }

    fn answer_extension_settings(&self) -> worker::Result<Response> {
        let settings = self
            .load_extension_settings()
            .map_err(|error| worker::Error::RustError(error.to_string()))?;

        Response::from_json(&settings)
    }

    async fn restart_alarm(&self) -> Result<(), Box<dyn Error>> {
        let database = self.open_database()?;
        let bot_token = self.env.secret("DISCORD_BOT_TOKEN")?.to_string();
        if let Err(error) = bot::register_commands(&database, &bot_token).await {
            console_error!("Couldn't register commands: {error}");
        }

        let is_enabled = deals::is_enabled(&database)?;
        let storage = self.state.storage();
        if is_enabled && storage.get_alarm().await?.is_none() {
            storage.set_alarm(CHECK_INTERVAL).await?;
        }

        Ok(())
    }

    async fn wake_up(&self) -> worker::Result<Response> {
        if let Err(error) = self.check_items().await {
            console_error!("Couldn't check your items: {error}");
        }
        // This uses your last item list when the check above fails.
        if let Err(error) = self.check_ads().await {
            console_error!("Couldn't check trade ads: {error}");
        }
        if let Err(error) = self.post_my_ads().await {
            console_error!("Couldn't post your trade ads: {error}");
        }
        self.restart_alarm()
            .await
            .map_err(|error| worker::Error::RustError(error.to_string()))?;

        Response::ok("Awake")
    }
}

impl DurableObject for TradeNotifier {
    fn new(state: State, env: Env) -> Self {
        Self {
            state,
            env,
            deals: RefCell::new(None),
            item_values: RefCell::default(),
        }
    }

    async fn fetch(&self, mut request: Request) -> worker::Result<Response> {
        match request.url()?.as_str() {
            COMMAND_URL => self.answer_command(&request.json().await?).await,
            TRADE_ALERT_URL => {
                self.answer_alert(self.send_trade_alert(request.json().await?).await)
            }
            SALE_ALERT_URL => self.answer_alert(self.send_sale_alert(request.json().await?).await),
            EXTENSION_SETTINGS_URL => self.answer_extension_settings(),
            _ => self.wake_up().await,
        }
    }

    async fn alarm(&self) -> worker::Result<Response> {
        let wait = match self.run_checks().await {
            Ok(true) => CHECK_INTERVAL,
            // Checking while deals are off would use up Cloudflare's free daily limit.
            Ok(false) => return Response::ok("Deals are off"),
            Err(error) => {
                console_error!("Check failed, trying again soon: {error}");
                ERROR_WAIT
            }
        };
        self.state.storage().set_alarm(wait).await?;

        Response::ok("Checked")
    }
}

async fn answer_extension(mut request: Request, env: &Env) -> worker::Result<Response> {
    let authorization = format!("Bearer {}", env.secret("EXTENSION_KEY")?);
    if request.headers().get("Authorization")? != Some(authorization) {
        return Response::error("Wrong key", 401);
    }

    let notifier = find_notifier(env)?;
    if request.method() == Method::Get {
        return notifier.fetch_with_str(EXTENSION_SETTINGS_URL).await;
    }

    let alert_url = if request.path() == SALES_PATH {
        SALE_ALERT_URL
    } else {
        TRADE_ALERT_URL
    };
    let report = build_post(alert_url, request.text().await?)?;

    notifier.fetch_with_request(report).await
}

#[event(fetch)]
async fn answer_request(
    mut request: Request,
    env: Env,
    _context: Context,
) -> worker::Result<Response> {
    if [EXTENSION_PATH, SALES_PATH].contains(&request.path().as_str()) {
        return answer_extension(request, &env).await;
    }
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

    let command = build_post(COMMAND_URL, body)?;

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
