//! The Cap fixture format (`tracn.cap.fixture.v1`, inputs/fixtures/cap-ferrow-q3.json). Unknown fields are ignored.

use serde::Deserialize;
use std::collections::BTreeMap;

pub const FERROW_Q3: &str = include_str!("../../inputs/fixtures/cap-ferrow-q3.json");

#[derive(Clone, Debug, Deserialize)]
pub struct Fixture {
    pub synthetic: bool,
    pub spec: String,
    pub company: Company,
    pub classes: Vec<Class>,
    pub ledger: Ledger,
    pub evidence: Vec<Evidence>,
    pub pool: Pool,
    pub valuations: Vec<Valuation>,
    pub material_events: Vec<Event>,
    pub approvals: Vec<Approval>,
    pub rounds: Vec<Round>,
    pub instruments: Vec<Instrument>,
    pub pre_seed_capitalization: PreSeedCap,
    pub statements: Vec<Statement>,
    pub vdr_artifact: Vdr,
    pub scenario: Scenario,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Company {
    pub issuer_id: String,
    pub as_of: String,
    pub authorized_by_class: BTreeMap<String, i128>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Class {
    pub class_id: String,
    pub seniority: u32,
    pub original_issue_price: Option<String>,
    pub liq_pref_multiple: Option<String>,
    pub participation: Option<String>,
    pub evidence: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Ledger {
    pub export: String,
    pub totals: BTreeMap<String, i128>,
    pub rows: Vec<LedgerRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerRow {
    pub holding_id: String,
    pub holder_id: String,
    pub class_id: String,
    pub shares: i128,
    pub evidence: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub evidence_id: String,
    pub kind: String,
    pub holder_id: Option<String>,
    pub shares: Option<i128>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pool {
    #[serde(rename = "poolId")]
    pub pool_id: String,
    pub reserved: i128,
    pub grants: Vec<Grant>,
    pub forfeits: Vec<Movement>,
    pub exercises: Vec<Movement>,
    pub stated: PoolStated,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PoolStated {
    pub outstanding: i128,
    pub exercised: i128,
    pub available: i128,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Grant {
    pub grant_id: String,
    pub holder_id: String,
    pub grant_date: String,
    pub shares: i128,
    pub strike: String,
    pub vest_start: String,
    pub cliff_months: i64,
    pub vest_months: i64,
    pub approval: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Movement {
    pub grant_id: String,
    pub shares: i128,
    pub date: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Valuation {
    pub valuation_id: String,
    pub valuation_date: String,
    pub fmv_per_common: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Event {
    pub event: String,
    pub date: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Approval {
    pub approval_id: String,
    pub covers: Vec<String>,
    pub approval_hash: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub round_id: String,
    pub close_date: String,
    pub price_per_share: String,
    pub shares: BTreeMap<String, i128>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instrument {
    pub instrument_id: String,
    pub holder_id: String,
    pub kind: String,
    pub purchase_amount: i128,
    pub valuation_cap: Option<i128>,
    pub cap_basis: Option<String>,
    pub interest_rate: Option<String>,
    pub interest: Option<String>,
    pub day_count: Option<String>,
    pub discount: Option<String>,
    pub date: Option<String>,
    pub converted_at: Option<String>,
    pub recorded_shares: Option<i128>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreSeedCap {
    pub issued_common: i128,
    pub options_outstanding: i128,
    pub unissued_pool: i128,
    pub standard_price: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Statement {
    pub statement_id: String,
    pub reported_fd: i128,
    pub rows: BTreeMap<String, i128>,
    pub reported_pct: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vdr {
    pub as_of: String,
    pub printed_pct: BTreeMap<String, String>,
    pub tolerance_pp: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scenario {
    pub scenario_id: String,
    pub label: String,
    pub date: String,
    pub price: String,
    pub new_money: i128,
}

impl Fixture {
    pub fn parse(s: &str) -> Result<Fixture, String> {
        let f: Fixture = serde_json::from_str(s).map_err(|e| format!("fixture: {e}"))?;
        if f.spec != "tracn.cap.fixture.v1" {
            return Err(format!("fixture: unknown spec {:?}", f.spec));
        }
        Ok(f)
    }
    pub fn ferrow() -> Fixture {
        Fixture::parse(FERROW_Q3).expect("Ferrow fixture parses")
    }
    pub fn grant(&self, id: &str) -> Option<&Grant> {
        self.pool.grants.iter().find(|g| g.grant_id == id)
    }
    pub fn instrument(&self, id: &str) -> Option<&Instrument> {
        self.instruments.iter().find(|i| i.instrument_id == id)
    }
}
