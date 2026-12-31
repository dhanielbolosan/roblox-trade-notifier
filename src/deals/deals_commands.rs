//! The `/deals` commands: what they're called and what they change.
//!
//! Every reply shows all your deal settings, so you can check them at a glance.

use std::error::Error;
use serde_json::{Value, json};
use worker::SqlStorage;
use super::FEATURE;
use super::alerts::card::format_robux;
use super::deals_settings::{Budget, CompareTo, Settings, read_budget};
use crate::commands::{
    Reply, build_choice, build_number, build_subcommand, build_text, describe_switch,
    read_subcommand,
};
use crate::database::{load_settings, save_settings};

const MIN_DEAL_PERCENT: i64 = 1;
const MAX_DEAL_PERCENT: i64 = 99;
const MAX_BUDGET_ROBUX: i64 = 1_000_000_000;
const REPLY_COLOR: u32 = 0xeb459e;

fn describe_comparison(settings: &Settings) -> &'static str {
    match settings.compare_to {
        CompareTo::Value => "value",
        CompareTo::Rap => "RAP",
    }
}

fn describe_display(is_skipped: bool) -> &'static str {
    if is_skipped { "hidden" } else { "shown" }
}

fn change_setting(
    settings: &mut Settings,
    name: &str,
    value: &Value,
) -> Result<String, Box<dyn Error>> {
    if name == "minimum_percent" {
        let percent = value.as_i64().ok_or("Enter a whole number")?;
        settings.minimum_deal_percent = percent;
        return Ok(format!("Minimum deal is now {percent}%"));
    }

    let choice = value.as_str().ok_or("Unknown command")?;
    let is_skipped = choice == "hide";
    match name {
        "compare_to" => {
            settings.compare_to = if choice == "rap" {
                CompareTo::Rap
            } else {
                CompareTo::Value
            };
            return Ok(format!(
                "Now comparing to {}",
                describe_comparison(settings)
            ));
        }
        "valued_only" => {
            settings.valued_only = choice == "on";
            return Ok(format!("Valued only is now {choice}"));
        }
        "projected" => settings.skip_projected = is_skipped,
        "lowering" => settings.skip_lowering = is_skipped,
        "unstable" => settings.skip_unstable = is_skipped,
        _ => return Err("Unknown command".into()),
    }

    Ok(format!(
        "Items marked {name} are now {}",
        describe_display(is_skipped)
    ))
}

fn read_budget_amount(amount: &str) -> Result<Budget, Box<dyn Error>> {
    let amount = amount.trim().to_lowercase().replace([',', ' '], "");

    match amount.as_str() {
        "off" => Ok(Budget::Off),
        "balance" => Ok(Budget::Balance),
        _ => match amount.parse() {
            Ok(robux @ 1..=MAX_BUDGET_ROBUX) => Ok(Budget::Robux(robux)),
            _ => Err("Enter a number like 100000, or balance, or off".into()),
        },
    }
}

fn describe_budget(settings: &Settings) -> String {
    let minimum = format_robux(settings.minimum_price);

    match settings.budget {
        Budget::Off => format!("{minimum} Robux and up"),
        Budget::Balance => format!("{minimum} Robux to your Roblox balance"),
        Budget::Robux(maximum) => format!("{minimum} to {} Robux", format_robux(maximum)),
    }
}

fn change_budget(
    settings: &mut Settings,
    options: &[(&str, &Value)],
) -> Result<(), Box<dyn Error>> {
    if options.is_empty() {
        return Err("Enter a min, a max, or both".into());
    }

    for (name, value) in options {
        match *name {
            "min" => settings.minimum_price = value.as_i64().ok_or("Enter a whole number")?,
            "max" => settings.budget = read_budget_amount(value.as_str().unwrap_or_default())?,
            _ => return Err("Unknown command".into()),
        }
    }

    if let Budget::Robux(maximum) = settings.budget
        && settings.minimum_price > maximum
    {
        return Err("The min can't be higher than the max".into());
    }

    Ok(())
}

async fn describe_new_budget(
    settings: &Settings,
    roblox_cookie: Option<&str>,
) -> Result<String, Box<dyn Error>> {
    // Reading the balance now means a bad cookie is reported right away.
    let budget = read_budget(settings, roblox_cookie).await?;

    match (settings.budget, budget) {
        (Budget::Balance, Some(robux)) => Ok(format!(
            "Budget is now {} to your balance, {} Robux",
            format_robux(settings.minimum_price),
            format_robux(robux)
        )),
        _ => Ok(format!("Budget is now {}", describe_budget(settings))),
    }
}

fn describe_settings(settings: &Settings) -> String {
    [
        format!("**Alerts:** {}", describe_switch(settings.is_enabled)),
        format!("**Minimum deal:** {}%", settings.minimum_deal_percent),
        format!("**Compare to:** {}", describe_comparison(settings)),
        format!("**Budget:** {}", describe_budget(settings)),
        format!("**Valued only:** {}", describe_switch(settings.valued_only)),
        format!(
            "**Projected:** {}",
            describe_display(settings.skip_projected)
        ),
        format!("**Lowering:** {}", describe_display(settings.skip_lowering)),
        format!("**Unstable:** {}", describe_display(settings.skip_unstable)),
    ]
    .join("\n")
}

fn build_display_subcommand(name: &str) -> Value {
    let description = format!("Show or hide {name} items");
    let display = build_choice(
        "display",
        &description,
        &[("Show", "show"), ("Hide", "hide")],
    );

    build_subcommand(name, &description, &[display])
}

pub fn build_command() -> Value {
    let percent = build_number(
        "percent",
        "Smallest discount to alert, 1 to 99",
        (MIN_DEAL_PERCENT, MAX_DEAL_PERCENT),
        true,
    );
    let basis = build_choice(
        "basis",
        "What the discount is measured against",
        &[("Value", "value"), ("RAP", "rap")],
    );
    let minimum = build_number(
        "min",
        "Lowest price to alert, or 0 for no minimum",
        (0, MAX_BUDGET_ROBUX),
        false,
    );
    let maximum = build_text(
        "max",
        "Highest price: a number like 100000, or balance, or off",
    );
    let choice = build_choice(
        "choice",
        "On skips items with no Rolimon's value",
        &[("On", "on"), ("Off", "off")],
    );

    json!({
        "name": FEATURE,
        "description": "Deal alert settings",
        "options": [
            build_subcommand("on", "Turn deal alerts on", &[]),
            build_subcommand("off", "Turn deal alerts off", &[]),
            build_subcommand("show", "See your deal settings", &[]),
            build_subcommand(
                "minimum_percent",
                "Set the smallest discount to alert",
                &[percent],
            ),
            build_subcommand("compare_to", "Compare prices to value or RAP", &[basis]),
            build_subcommand(
                "budget",
                "Set the lowest and highest price to alert",
                &[minimum, maximum],
            ),
            build_subcommand(
                "valued_only",
                "Only alert items with a Rolimon's value",
                &[choice],
            ),
            build_display_subcommand("projected"),
            build_display_subcommand("lowering"),
            build_display_subcommand("unstable"),
        ],
    })
}

pub async fn run_command(
    command: &Value,
    database: &SqlStorage,
    roblox_cookie: Option<&str>,
) -> Result<Reply, Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    let (name, values) = read_subcommand(command).ok_or("Unknown command")?;

    let title = match (name, values.first()) {
        ("show", _) => "Deal settings".to_string(),
        ("on" | "off", _) => {
            settings.is_enabled = name == "on";
            format!("Deal alerts are {name}")
        }
        ("budget", _) => {
            change_budget(&mut settings, &values)?;
            describe_new_budget(&settings, roblox_cookie).await?
        }
        (_, Some((_, value))) => change_setting(&mut settings, name, value)?,
        _ => return Err("Unknown command".into()),
    };
    save_settings(database, FEATURE, &settings)?;

    Ok(Reply {
        title,
        text: describe_settings(&settings),
        color: REPLY_COLOR,
    })
}

#[cfg(test)]
#[path = "tests/deals_commands.rs"]
mod tests;
