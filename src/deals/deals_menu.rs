//! The deals page of the menu, and the settings its buttons change.

use std::error::Error;
use serde_json::Value;
use worker::SqlStorage;
use super::FEATURE;
use super::deals_settings::{Budget, CompareTo, Settings, read_budget};
use crate::database::{load_settings, save_settings};
use crate::menu::{
    Action, GRAY, GREEN, SWITCH, build_button, build_divider, build_form as build_menu_form,
    build_row, build_section, build_setting, build_switch,
};
use crate::picture::format_robux;

const MAX_DEAL_PERCENT: i64 = 99;
const MAX_BUDGET_ROBUX: i64 = 1_000_000_000;

fn describe_comparison(settings: &Settings) -> &'static str {
    match settings.compare_to {
        CompareTo::Value => "Value",
        CompareTo::Rap => "RAP",
    }
}

fn describe_budget(settings: &Settings) -> String {
    let minimum = format_robux(settings.minimum_price);

    match settings.budget {
        Budget::Off => format!("{minimum} Robux and up"),
        Budget::Balance => format!("{minimum} Robux to your balance"),
        Budget::Robux(maximum) => format!("{minimum} to {} Robux", format_robux(maximum)),
    }
}

fn read_number(text: &str) -> Option<i64> {
    text.replace([',', ' ', '%'], "").parse().ok()
}

fn read_percent(text: &str) -> Result<i64, Box<dyn Error>> {
    match read_number(text) {
        Some(percent @ 1..=MAX_DEAL_PERCENT) => Ok(percent),
        _ => Err(format!("Enter a percent from 1 to {MAX_DEAL_PERCENT}").into()),
    }
}

fn read_budget_amount(amount: &str) -> Result<Budget, Box<dyn Error>> {
    match amount.trim().to_lowercase().as_str() {
        "off" => Ok(Budget::Off),
        "balance" => Ok(Budget::Balance),
        amount => match read_number(amount) {
            Some(robux @ 1..=MAX_BUDGET_ROBUX) => Ok(Budget::Robux(robux)),
            _ => Err("Enter a number like 100000, or balance, or off".into()),
        },
    }
}

fn change_budget(settings: &mut Settings, limits: &[String]) -> Result<(), Box<dyn Error>> {
    let [minimum, maximum] = limits else {
        return Err("Enter both prices".into());
    };

    settings.minimum_price = match read_number(minimum) {
        Some(robux @ 0..=MAX_BUDGET_ROBUX) => robux,
        _ => return Err("Enter a number like 1000 for the lowest price".into()),
    };
    settings.budget = read_budget_amount(maximum)?;
    if let Budget::Robux(maximum) = settings.budget
        && settings.minimum_price > maximum
    {
        return Err("The lowest price can't be higher than the highest".into());
    }

    Ok(())
}

fn change_setting(settings: &mut Settings, action: &Action) -> Result<(), Box<dyn Error>> {
    match action.name.as_str() {
        SWITCH => settings.is_enabled = !settings.is_enabled,
        "percent" => {
            let percent = action.values.first().ok_or("Enter a percent")?;
            settings.minimum_deal_percent = read_percent(percent)?;
        }
        "budget" => change_budget(settings, &action.values)?,
        "compare" => {
            settings.compare_to = match settings.compare_to {
                CompareTo::Value => CompareTo::Rap,
                CompareTo::Rap => CompareTo::Value,
            };
        }
        "valued" => settings.valued_only = !settings.valued_only,
        "projected" => settings.skip_projected = !settings.skip_projected,
        "lowering" => settings.skip_lowering = !settings.skip_lowering,
        "unstable" => settings.skip_unstable = !settings.skip_unstable,
        _ => return Err("Unknown button".into()),
    }

    Ok(())
}

fn build_shown_button(label: &str, is_skipped: bool, id: &str) -> Value {
    if is_skipped {
        build_button(label, GRAY, id)
    } else {
        build_button(&format!("✓ {label}"), GREEN, id)
    }
}

pub fn summarize(database: &SqlStorage) -> Result<String, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(format!(
        "{}% off, {}",
        settings.minimum_deal_percent,
        describe_budget(&settings)
    ))
}

pub fn build_page(database: &SqlStorage) -> Result<Vec<Value>, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;

    Ok(vec![
        build_section(
            "## Deals",
            build_switch(settings.is_enabled, "deals:deals:switch"),
        ),
        build_setting(
            "Smallest deal",
            &format!("{}% off", settings.minimum_deal_percent),
            build_button("Edit", GRAY, "deals:deals:ask_percent"),
        ),
        build_setting(
            "Budget",
            &describe_budget(&settings),
            build_button("Edit", GRAY, "deals:deals:ask_budget"),
        ),
        build_setting(
            "Compare to",
            describe_comparison(&settings),
            build_button("Switch", GRAY, "deals:deals:compare"),
        ),
        build_section(
            "**Valued only**",
            build_switch(settings.valued_only, "deals:deals:valued"),
        ),
        build_divider(),
        build_row(&[
            build_shown_button(
                "Projected",
                settings.skip_projected,
                "deals:deals:projected",
            ),
            build_shown_button("Lowering", settings.skip_lowering, "deals:deals:lowering"),
            build_shown_button("Unstable", settings.skip_unstable, "deals:deals:unstable"),
        ]),
    ])
}

pub fn build_form(name: &str, database: &SqlStorage) -> Result<Value, Box<dyn Error>> {
    let settings: Settings = load_settings(database, FEATURE)?;
    if name == "ask_percent" {
        let percent = settings.minimum_deal_percent.to_string();
        return Ok(build_menu_form(
            "deals:deals:percent",
            "Smallest deal",
            &[("Percent off", percent)],
        ));
    }

    let maximum = match settings.budget {
        Budget::Off => "off".to_string(),
        Budget::Balance => "balance".to_string(),
        Budget::Robux(robux) => format_robux(robux),
    };

    Ok(build_menu_form(
        "deals:deals:budget",
        "Budget",
        &[
            ("Lowest price", format_robux(settings.minimum_price)),
            ("Highest price, or balance, or off", maximum),
        ],
    ))
}

pub async fn run_action(
    action: &Action,
    database: &SqlStorage,
    roblox_cookie: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    let mut settings: Settings = load_settings(database, FEATURE)?;
    change_setting(&mut settings, action)?;
    if action.name == "budget" {
        // Reading the balance now means a bad cookie is reported right away.
        read_budget(&settings, roblox_cookie).await?;
    }

    save_settings(database, FEATURE, &settings)
}

#[cfg(test)]
#[path = "tests/deals_menu.rs"]
mod tests;
