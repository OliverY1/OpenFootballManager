use ofm_core::Club;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FinanceCategory {
    GateReceipts,
    Broadcast,
    Commercial,
    Wages,
    TransferFee,
    PrizeMoney,
    Facilities,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialTransaction {
    pub date: String,
    pub category: FinanceCategory,
    pub amount: i64,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FfpStatus {
    Compliant,
    Watchlist,
    Breach,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FfpReport {
    pub status: FfpStatus,
    pub season_income: i64,
    pub season_expenses: i64,
    pub net_result: i64,
    pub max_allowed_loss: i64,
    pub annualized_wage_bill: i64,
    pub wage_to_revenue_pct: f32,
    pub balance: i64,
    pub transfer_budget: i64,
    pub wage_budget_weekly: i64,
    pub weekly_wage_bill: i64,
    pub summary: String,
}

/// Computes a realistic Financial Fair Play compliance report from a club's actual
/// ledger transactions, wage commitments, and competition tier.
pub fn compute_ffp_report(
    club: &Club,
    tier: u8,
    weekly_wage_bill: i64,
    ledger: &[FinancialTransaction],
) -> FfpReport {
    let mut season_income: i64 = 0;
    let mut season_expenses: i64 = 0;
    for tx in ledger {
        if tx.amount >= 0 {
            season_income += tx.amount;
        } else {
            season_expenses += -tx.amount;
        }
    }

    let net_result = season_income - season_expenses;
    let max_allowed_loss: i64 = if tier == 1 { 15_000_000 } else { 8_000_000 };
    let annualized_wage_bill = weekly_wage_bill * 52;
    let annual_projected_rev = (club.finances.broadcast_revenue
        + club.finances.commercial_revenue
        + club.finances.season_ticket_revenue)
        .max(1);
    let wage_to_revenue_pct =
        (annualized_wage_bill as f64 / annual_projected_rev as f64 * 100.0) as f32;

    let (status, summary) = if net_result < -max_allowed_loss || club.finances.balance < -5_000_000 {
        (
            FfpStatus::Breach,
            format!(
                "FFP Breach: Season net loss exceeds ${:.1}M cap. Outgoing sales or wage reductions required before major transfer spending.",
                max_allowed_loss as f64 / 1_000_000.0
            ),
        )
    } else if wage_to_revenue_pct > 78.0 || net_result < -(max_allowed_loss * 65 / 100) {
        (
            FfpStatus::Watchlist,
            format!(
                "FFP Watchlist: Wage-to-revenue ratio at {:.1}%. Monitor transfer spend and contract renewals.",
                wage_to_revenue_pct
            ),
        )
    } else {
        (
            FfpStatus::Compliant,
            format!(
                "FFP Compliant: Healthy financial structure (wages {:.1}% of projected revenue).",
                wage_to_revenue_pct
            ),
        )
    };

    FfpReport {
        status,
        season_income,
        season_expenses,
        net_result,
        max_allowed_loss,
        annualized_wage_bill,
        wage_to_revenue_pct,
        balance: club.finances.balance,
        transfer_budget: club.finances.transfer_budget,
        wage_budget_weekly: club.finances.wage_budget_weekly,
        weekly_wage_bill,
        summary,
    }
}

/// Symmetric FFP breach check applied identically to BOTH user and AI clubs before
/// approving fee-paying transfers.
pub fn is_club_in_ffp_breach(
    club: &Club,
    tier: u8,
    weekly_wage_bill: i64,
    ledger: Option<&[FinancialTransaction]>,
) -> bool {
    if let Some(entries) = ledger {
        return compute_ffp_report(club, tier, weekly_wage_bill, entries).status == FfpStatus::Breach;
    }
    let annual_projected_rev = (club.finances.broadcast_revenue
        + club.finances.commercial_revenue
        + club.finances.season_ticket_revenue)
        .max(1);
    let wage_ratio = (weekly_wage_bill * 52) as f64 / annual_projected_rev as f64 * 100.0;
    let net_transfer_spend =
        club.finances.total_transfer_spent - club.finances.total_transfer_received;
    let max_allowed_loss: i64 = if tier == 1 { 15_000_000 } else { 8_000_000 };
    club.finances.balance < -5_000_000 || wage_ratio > 92.0 || net_transfer_spend > max_allowed_loss * 2
}
