//! # billing-core
//! Pure model of the `billing` schema (0122_billing.sql). Amounts are fixed-point with 4 decimals
//! (`numeric(12,4)` in SQL) stored as `i64` ten-thousandths: never floats.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// numeric(12,4): value * 10_000.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct Amount(pub i64);
impl Amount {
    pub const SCALE: i64 = 10_000;
    /// numeric(12,4) max = 99_999_999.9999
    pub const MAX: Amount = Amount(999_999_999_999);
    pub fn from_units(u: i64) -> Self {
        Amount(u * Self::SCALE)
    }
    pub fn checked_add(self, o: Amount) -> Option<Amount> {
        self.0
            .checked_add(o.0)
            .filter(|v| v.abs() <= Self::MAX.0)
            .map(Amount)
    }
    pub fn checked_mul(self, qty: i64) -> Option<Amount> {
        self.0
            .checked_mul(qty)
            .filter(|v| v.abs() <= Self::MAX.0)
            .map(Amount)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum App {
    OpJourney,
    BlenderTripo,
    Sound,
    Reactor,
    Gravy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceRow {
    pub provider: String,
    pub sku: String,
    pub version: u32,
    /// Credits per unit; `None` = unknown price (fails closed).
    pub credits_per_unit: Option<Amount>,
    pub usd_per_unit: Option<Amount>,
    pub source_url: Option<String>,
    pub effective_from_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quote {
    pub app: App,
    pub idempotency_key: String,
    pub provider: String,
    pub sku: String,
    pub price_version: u32,
    pub qty: i64,
    pub credits: Amount,
    pub usd: Amount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    Hold,
    Release,
    Settle,
    Refund,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub seq: u64,
    pub app: App,
    pub idempotency_key: String,
    pub kind: EntryKind,
    pub credits: Amount,
    pub usd: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetPolicy {
    pub app: App,
    pub max_credits_per_job: Amount,
    pub max_credits_per_day: Amount,
    pub require_confirm_above: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BillingError {
    #[error("no price for {provider}/{sku} (fails closed)")]
    UnknownPrice { provider: String, sku: String },
    #[error("quantity must be > 0")]
    BadQty,
    #[error("amount overflows numeric(12,4)")]
    Overflow,
    #[error("over budget: {0}")]
    OverBudget(&'static str),
    #[error("insufficient balance")]
    Insufficient,
    #[error("duplicate idempotency key {0:?} for app")]
    Duplicate(String),
    #[error("no open hold for key {0:?}")]
    NoHold(String),
    #[error("refund exceeds settled amount")]
    RefundTooLarge,
    #[error("confirmation required above threshold")]
    NeedsConfirm,
}

/// Latest price version effective at `now_ms`. Unknown (missing row or null price) fails closed.
pub fn price_at<'a>(
    catalog: &'a [PriceRow],
    provider: &str,
    sku: &str,
    now_ms: u64,
) -> Result<&'a PriceRow, BillingError> {
    catalog
        .iter()
        .filter(|p| p.provider == provider && p.sku == sku && p.effective_from_ms <= now_ms)
        .max_by_key(|p| p.version)
        .filter(|p| p.credits_per_unit.is_some() && p.usd_per_unit.is_some())
        .ok_or_else(|| BillingError::UnknownPrice {
            provider: provider.into(),
            sku: sku.into(),
        })
}

pub fn quote(
    catalog: &[PriceRow],
    app: App,
    key: &str,
    provider: &str,
    sku: &str,
    qty: i64,
    now_ms: u64,
) -> Result<Quote, BillingError> {
    if qty <= 0 {
        return Err(BillingError::BadQty);
    }
    let p = price_at(catalog, provider, sku, now_ms)?;
    let credits = p
        .credits_per_unit
        .unwrap()
        .checked_mul(qty)
        .ok_or(BillingError::Overflow)?;
    let usd = p
        .usd_per_unit
        .unwrap()
        .checked_mul(qty)
        .ok_or(BillingError::Overflow)?;
    Ok(Quote {
        app,
        idempotency_key: key.into(),
        provider: provider.into(),
        sku: sku.into(),
        price_version: p.version,
        qty,
        credits,
        usd,
    })
}

/// In-memory append-only ledger for one credit account. Balance is a projection of entries.
#[derive(Debug, Clone, Default)]
pub struct Ledger {
    pub granted: Amount,
    entries: Vec<LedgerEntry>,
    keys: BTreeSet<(App, String, u8)>,
}

fn kind_tag(k: EntryKind) -> u8 {
    k as u8
}

impl Ledger {
    pub fn new(granted: Amount) -> Self {
        Ledger {
            granted,
            ..Default::default()
        }
    }
    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }
    fn sum(&self, f: impl Fn(&LedgerEntry) -> bool) -> i64 {
        self.entries
            .iter()
            .filter(|e| f(e))
            .map(|e| e.credits.0)
            .sum()
    }
    fn open_hold(&self, app: App, key: &str) -> Option<Amount> {
        let has = |k| self.keys.contains(&(app, key.to_string(), kind_tag(k)));
        if has(EntryKind::Hold) && !has(EntryKind::Release) && !has(EntryKind::Settle) {
            self.entries
                .iter()
                .find(|e| e.app == app && e.idempotency_key == key && e.kind == EntryKind::Hold)
                .map(|e| e.credits)
        } else {
            None
        }
    }
    /// Available = granted - settled + refunded - open holds.
    pub fn available(&self) -> Amount {
        let settled = self.sum(|e| e.kind == EntryKind::Settle);
        let refunded = self.sum(|e| e.kind == EntryKind::Refund);
        let held: i64 = self
            .entries
            .iter()
            .filter(|e| e.kind == EntryKind::Hold)
            .filter_map(|e| self.open_hold(e.app, &e.idempotency_key))
            .map(|a| a.0)
            .sum();
        Amount(self.granted.0 - settled + refunded - held)
    }
    fn push(
        &mut self,
        app: App,
        key: &str,
        kind: EntryKind,
        credits: Amount,
        usd: Amount,
    ) -> Result<(), BillingError> {
        if !self.keys.insert((app, key.to_string(), kind_tag(kind))) {
            return Err(BillingError::Duplicate(key.into()));
        }
        let seq = self.entries.len() as u64 + 1;
        self.entries.push(LedgerEntry {
            seq,
            app,
            idempotency_key: key.into(),
            kind,
            credits,
            usd,
        });
        Ok(())
    }
    /// Place a hold for a quote, enforcing the budget policy. `confirmed` = user saw the cost card.
    pub fn hold(
        &mut self,
        q: &Quote,
        policy: &BudgetPolicy,
        spent_today: Amount,
        confirmed: bool,
    ) -> Result<(), BillingError> {
        if q.credits > policy.max_credits_per_job {
            return Err(BillingError::OverBudget("per job"));
        }
        if spent_today
            .checked_add(q.credits)
            .ok_or(BillingError::Overflow)?
            > policy.max_credits_per_day
        {
            return Err(BillingError::OverBudget("per day"));
        }
        if q.credits > policy.require_confirm_above && !confirmed {
            return Err(BillingError::NeedsConfirm);
        }
        if q.credits > self.available() {
            return Err(BillingError::Insufficient);
        }
        self.push(q.app, &q.idempotency_key, EntryKind::Hold, q.credits, q.usd)
    }
    pub fn release(&mut self, app: App, key: &str) -> Result<(), BillingError> {
        let h = self
            .open_hold(app, key)
            .ok_or_else(|| BillingError::NoHold(key.into()))?;
        self.push(app, key, EntryKind::Release, h, Amount(0))
    }
    /// Settle at the actual cost (may differ from the hold; capped at the hold).
    pub fn settle(
        &mut self,
        app: App,
        key: &str,
        actual: Amount,
        usd: Amount,
    ) -> Result<(), BillingError> {
        let h = self
            .open_hold(app, key)
            .ok_or_else(|| BillingError::NoHold(key.into()))?;
        if actual > h {
            return Err(BillingError::OverBudget("actual exceeds hold"));
        }
        self.push(app, key, EntryKind::Settle, actual, usd)
    }
    pub fn refund(
        &mut self,
        app: App,
        key: &str,
        credits: Amount,
        usd: Amount,
    ) -> Result<(), BillingError> {
        let settled = self
            .entries
            .iter()
            .find(|e| e.app == app && e.idempotency_key == key && e.kind == EntryKind::Settle)
            .map(|e| e.credits)
            .ok_or_else(|| BillingError::NoHold(key.into()))?;
        if credits > settled {
            return Err(BillingError::RefundTooLarge);
        }
        self.push(app, key, EntryKind::Refund, credits, usd)
    }
    /// Per-app settled-minus-refunded totals (pure projection of the ledger).
    pub fn totals(&self) -> BTreeMap<App, Amount> {
        let mut m = BTreeMap::new();
        for e in &self.entries {
            let d = match e.kind {
                EntryKind::Settle => e.credits.0,
                EntryKind::Refund => -e.credits.0,
                _ => 0,
            };
            m.entry(e.app).or_insert(Amount(0)).0 += d;
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cat() -> Vec<PriceRow> {
        vec![
            PriceRow {
                provider: "xai".into(),
                sku: "image".into(),
                version: 1,
                credits_per_unit: Some(Amount(20_000)),
                usd_per_unit: Some(Amount(700)),
                source_url: None,
                effective_from_ms: 0,
            },
            PriceRow {
                provider: "xai".into(),
                sku: "image".into(),
                version: 2,
                credits_per_unit: Some(Amount(30_000)),
                usd_per_unit: Some(Amount(700)),
                source_url: None,
                effective_from_ms: 100,
            },
            PriceRow {
                provider: "tripo".into(),
                sku: "free".into(),
                version: 1,
                credits_per_unit: None,
                usd_per_unit: None,
                source_url: None,
                effective_from_ms: 0,
            },
        ]
    }
    fn pol() -> BudgetPolicy {
        BudgetPolicy {
            app: App::OpJourney,
            max_credits_per_job: Amount::from_units(10),
            max_credits_per_day: Amount::from_units(20),
            require_confirm_above: Amount::from_units(5),
        }
    }
    #[test]
    fn versioned_price() {
        assert_eq!(price_at(&cat(), "xai", "image", 50).unwrap().version, 1);
        assert_eq!(price_at(&cat(), "xai", "image", 100).unwrap().version, 2);
    }
    #[test]
    fn unknown_price_fails_closed() {
        assert!(matches!(
            quote(&cat(), App::BlenderTripo, "k", "tripo", "free", 1, 0),
            Err(BillingError::UnknownPrice { .. })
        ));
        assert!(matches!(
            quote(&cat(), App::Sound, "k", "nope", "x", 1, 0),
            Err(BillingError::UnknownPrice { .. })
        ));
        assert!(matches!(
            quote(&cat(), App::Sound, "k", "xai", "image", 0, 0),
            Err(BillingError::BadQty)
        ));
    }
    #[test]
    fn hold_settle_refund_balance() {
        let mut l = Ledger::new(Amount::from_units(10));
        let q = quote(&cat(), App::OpJourney, "job1", "xai", "image", 2, 0).unwrap();
        assert_eq!(q.credits, Amount::from_units(4));
        l.hold(&q, &pol(), Amount(0), false).unwrap();
        assert_eq!(l.available(), Amount::from_units(6));
        assert!(matches!(
            l.hold(&q, &pol(), Amount(0), false),
            Err(BillingError::Duplicate(_))
        ));
        l.settle(App::OpJourney, "job1", Amount::from_units(3), Amount(1400))
            .unwrap();
        assert_eq!(l.available(), Amount::from_units(7));
        assert!(matches!(
            l.refund(App::OpJourney, "job1", Amount::from_units(4), Amount(0)),
            Err(BillingError::RefundTooLarge)
        ));
        l.refund(App::OpJourney, "job1", Amount::from_units(1), Amount(0))
            .unwrap();
        assert_eq!(l.available(), Amount::from_units(8));
        assert_eq!(l.totals()[&App::OpJourney], Amount::from_units(2));
        // same key in another app is independent
        let q2 = Quote {
            app: App::Sound,
            ..q
        };
        l.hold(&q2, &pol(), Amount(0), false).unwrap();
    }
    #[test]
    fn budget_and_confirm() {
        let mut l = Ledger::new(Amount::from_units(100));
        let big = quote(&cat(), App::OpJourney, "a", "xai", "image", 4, 200).unwrap(); // 12
        assert!(matches!(
            l.hold(&big, &pol(), Amount(0), true),
            Err(BillingError::OverBudget("per job"))
        ));
        let mid = quote(&cat(), App::OpJourney, "b", "xai", "image", 2, 200).unwrap(); // 6
        assert!(matches!(
            l.hold(&mid, &pol(), Amount(0), false),
            Err(BillingError::NeedsConfirm)
        ));
        assert!(matches!(
            l.hold(&mid, &pol(), Amount::from_units(15), true),
            Err(BillingError::OverBudget("per day"))
        ));
        l.hold(&mid, &pol(), Amount(0), true).unwrap();
        l.release(App::OpJourney, "b").unwrap();
        assert_eq!(l.available(), Amount::from_units(100));
        assert!(l.settle(App::OpJourney, "b", Amount(1), Amount(0)).is_err());
    }
    #[test]
    fn insufficient_and_overflow() {
        let mut l = Ledger::new(Amount::from_units(1));
        let q = quote(&cat(), App::OpJourney, "a", "xai", "image", 1, 0).unwrap();
        assert!(matches!(
            l.hold(&q, &pol(), Amount(0), true),
            Err(BillingError::Insufficient)
        ));
        assert!(matches!(
            quote(&cat(), App::OpJourney, "a", "xai", "image", i64::MAX / 2, 0),
            Err(BillingError::Overflow)
        ));
    }
}
