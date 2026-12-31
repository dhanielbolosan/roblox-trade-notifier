//! Tests for `deals_commands.rs`. Run them with `cargo test`.

use serde_json::json;
use super::*;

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
fn each_command_changes_its_own_setting() {
    let mut settings = Settings::default();

    change_setting(&mut settings, "minimum_percent", &json!(35)).unwrap();
    change_setting(&mut settings, "compare_to", &json!("rap")).unwrap();
    change_setting(&mut settings, "valued_only", &json!("off")).unwrap();
    change_setting(&mut settings, "projected", &json!("show")).unwrap();
    change_setting(&mut settings, "unstable", &json!("hide")).unwrap();

    let expected = Settings {
        minimum_deal_percent: 35,
        compare_to: CompareTo::Rap,
        valued_only: false,
        skip_projected: false,
        skip_unstable: true,
        ..Settings::default()
    };
    assert_eq!(settings, expected);
}

#[test]
fn budget_changes_only_the_limits_given() {
    let mut settings = Settings::default();

    let options = [("min", &json!(2000))];
    change_budget(&mut settings, &options).unwrap();
    assert_eq!(settings.minimum_price, 2000);
    assert_eq!(settings.budget, Budget::Robux(100_000));

    let options = [("max", &json!("6000"))];
    change_budget(&mut settings, &options).unwrap();
    assert_eq!(settings.minimum_price, 2000);
    assert_eq!(settings.budget, Budget::Robux(6000));

    let options = [("min", &json!(7000))];
    assert!(change_budget(&mut settings, &options).is_err());
    assert!(change_budget(&mut settings, &[]).is_err());
}
