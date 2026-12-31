//! Tests for `extension_menu.rs`. Run them with `cargo test`.

use super::*;

#[test]
fn hides_every_part_that_is_not_chosen() {
    let mut settings = Settings::default();
    let mut shown_parts: Vec<String> = PARTS.map(|(part, _)| part.to_string()).to_vec();
    shown_parts.retain(|part| part != "win_loss" && part != "after_tax");

    hide_unchosen_parts(&mut settings, &shown_parts);

    assert_eq!(settings.hidden_parts, ["win_loss", "after_tax"]);
    assert!(!settings.is_shown("win_loss") && settings.is_shown("item_links"));
}
