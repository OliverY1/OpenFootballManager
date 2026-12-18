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
