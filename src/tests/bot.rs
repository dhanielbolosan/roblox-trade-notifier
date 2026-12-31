//! Tests for `bot.rs`. Run them with `cargo test`.

use ed25519_dalek::{Signer, SigningKey};
use super::*;

fn write_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn accepts_only_commands_signed_by_discord() {
    let discord_key = SigningKey::from_bytes(&[7; 32]);
    let public_key = write_hex(discord_key.verifying_key().as_bytes());
    let signature = write_hex(&discord_key.sign(b"123{}").to_bytes());

    assert!(is_from_discord(&public_key, &signature, "123{}"));
    assert!(!is_from_discord(&public_key, &signature, "124{}"));

    let other_key = SigningKey::from_bytes(&[8; 32]);
    let fake_signature = write_hex(&other_key.sign(b"123{}").to_bytes());
    for signature in [fake_signature.as_str(), "", "not a signature"] {
        assert!(!is_from_discord(&public_key, signature, "123{}"));
    }
}

#[test]
fn knows_the_owner_in_servers_and_direct_messages() {
    let from_server = json!({ "member": { "user": { "id": "1" } } });
    let from_direct_message = json!({ "user": { "id": "1" } });

    for interaction in [from_server, from_direct_message] {
        assert!(is_owner(&interaction, "1"));
        assert!(!is_owner(&interaction, "2"));
    }
    assert!(!is_owner(&json!({}), "1"));
}
