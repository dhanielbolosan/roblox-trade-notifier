//! What a trade looks like when Roblox describes it.
//!
//! The browser extension reads this from Roblox and sends it here unchanged.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Player {
    pub id: u64,
    pub name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeDetails {
    participant_a_offer: ReceivedOffer,
    participant_b_offer: ReceivedOffer,
}

#[derive(Deserialize)]
pub struct ReceivedOffer {
    pub user: Player,
    pub robux: i64,
    pub items: Vec<ReceivedItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivedItem {
    pub item_target: ItemTarget,
    pub item_name: String,
    pub recent_average_price: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemTarget {
    pub item_type: String,
    pub target_id: String,
}

impl ReceivedItem {
    pub fn is_bundle(&self) -> bool {
        self.item_target.item_type == "Bundle"
    }
}

impl TradeDetails {
    pub fn offers(&self, partner_id: u64) -> (&ReceivedOffer, &ReceivedOffer) {
        if self.participant_a_offer.user.id == partner_id {
            (&self.participant_b_offer, &self.participant_a_offer)
        } else {
            (&self.participant_a_offer, &self.participant_b_offer)
        }
    }
}
