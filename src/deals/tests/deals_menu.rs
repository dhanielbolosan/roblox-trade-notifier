//! Tests for `deals_menu.rs`. Run them with `cargo test`.

use serde_json::json;
use super::*;

fn run(settings: &mut Settings, name: &str, values: &[&str]) -> Result<(), Box<dyn Error>> {
    let id = format!("deals:deals:{name}");
    let action = Action::read(&json!({ "custom_id": id, "values": values })).unwrap();

    change_setting(settings, &action)
}

#[test]
fn reads_budget_amounts() {
    assert_eq!(
        read_budget_amount("100,000").unwrap(),
        Budget::Robux(100_000)
    );
    assert_eq!(read_budget_amount(" Off ").unwrap(), Budget::Off);
    assert_eq!(read_budget_amount("balance").unwrap(), Budget::Balance);

    for amount in ["", "0", "-5", "6k", "9999999999999"] {
        assert!(read_budget_amount(amount).is_err());
    }
}

#[test]
fn each_button_changes_its_own_setting() {
    let mut settings = Settings::default();
    run(&mut settings, "percent", &["35%"]).unwrap();
    for name in ["switch", "compare", "valued", "projected", "unstable"] {
        run(&mut settings, name, &[]).unwrap();
    }

    let expected = Settings {
        is_enabled: false,
        minimum_deal_percent: 35,
        compare_to: CompareTo::Rap,
        valued_only: false,
        skip_projected: false,
        skip_unstable: true,
        ..Settings::default()
    };
    assert_eq!(settings, expected);

    for percent in ["0", "100", "a lot"] {
        assert!(run(&mut settings, "percent", &[percent]).is_err());
    }
}

#[test]
fn the_budget_needs_two_limits_in_order() {
    let mut settings = Settings::default();

    run(&mut settings, "budget", &["2,000", "6000"]).unwrap();
    assert_eq!(settings.minimum_price, 2000);
    assert_eq!(settings.budget, Budget::Robux(6000));

    assert!(run(&mut settings, "budget", &["7000", "6000"]).is_err());
    assert!(run(&mut settings, "budget", &["-1", "off"]).is_err());
    assert!(run(&mut settings, "budget", &["7000"]).is_err());
}
