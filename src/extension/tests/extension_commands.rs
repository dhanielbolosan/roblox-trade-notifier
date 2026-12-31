//! Tests for `extension_commands.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn switches_one_part_at_a_time() {
    let mut settings = Settings::default();

    switch_part(&mut settings, "off", "win_loss").unwrap();
    switch_part(&mut settings, "off", "win_loss").unwrap();
    switch_part(&mut settings, "off", "after_tax").unwrap();
    assert_eq!(settings.hidden_parts, ["win_loss", "after_tax"]);

    let title = switch_part(&mut settings, "on", "win_loss").unwrap();
    assert_eq!(title, "Win/loss: on");
    assert_eq!(settings.hidden_parts, ["after_tax"]);

    assert!(switch_part(&mut settings, "off", "unknown").is_err());
}

#[test]
fn shows_every_part() {
    let mut settings = Settings::default();
    settings.switch("rare_flags", false);

    let text = describe_settings(&settings);

    for (_, label) in PARTS {
        assert!(text.contains(label));
    }
    assert!(text.contains("**Rare flags:** off"));
    assert!(text.contains("**Item links:** on"));
}
