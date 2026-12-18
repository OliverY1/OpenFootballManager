use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferRecord {
    pub id: String,
    pub date: String,
    pub player_id: String,
    pub player_name: String,
    pub from_club_id: Option<String>,
    pub from_club_name: String,
    pub to_club_id: String,
    pub to_club_name: String,
    pub fee: i64,
    pub weekly_wage: i64,
    pub is_loan: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferOfferRequest {
    pub buyer_club_id: String,
    pub player_id: String,
    pub fee: i64,
    pub weekly_wage: i64,
    pub contract_years: u32,
    pub is_loan: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferOfferResponse {
    pub accepted: bool,
    pub message: String,
    pub record: Option<TransferRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractRenewalResponse {
    pub accepted: bool,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IncomingBidStatus {
    Pending,
    Accepted,
    Rejected,
}

/// An incoming transfer offer submitted by an autonomous AI club for one of the user's players.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomingTransferBid {
    pub id: String,
    pub date: String,
    pub buyer_club_id: String,
    pub buyer_club_name: String,
    pub player_id: String,
    pub player_name: String,
    pub player_position: String,
    pub offered_fee: i64,
    pub proposed_wage: i64,
    pub is_loan: bool,
    pub status: IncomingBidStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferWindowStatus {
    pub is_open: bool,
    pub label: String,
    pub next_window_hint: String,
}

/// Evaluates whether the European-style transfer window is open on `YYYY-MM-DD`.
/// Summer window: August (month 8). Winter window: January (month 1).
pub fn transfer_window_status(date_str: &str) -> TransferWindowStatus {
    let month: u32 = date_str
        .split('-')
        .nth(1)
        .and_then(|m| m.parse().ok())
        .unwrap_or(8);
    match month {
        8 => TransferWindowStatus {
            is_open: true,
            label: "Summer Window Open".to_string(),
            next_window_hint: "Closes Aug 31".to_string(),
        },
        1 => TransferWindowStatus {
            is_open: true,
            label: "Winter Window Open".to_string(),
            next_window_hint: "Closes Jan 31".to_string(),
        },
        2..=7 => TransferWindowStatus {
            is_open: false,
            label: "Window Closed (Free Agents Only)".to_string(),
            next_window_hint: "Summer Window opens Aug 1".to_string(),
        },
        _ => TransferWindowStatus {
            is_open: false,
            label: "Window Closed (Free Agents Only)".to_string(),
            next_window_hint: "Winter Window opens Jan 1".to_string(),
        },
    }
}
