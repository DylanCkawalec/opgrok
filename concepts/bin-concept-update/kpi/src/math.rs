//! Integer KPI math. Money is i64 cents; runway and growth are i64 tenths. No floats,
//! so the same inputs give the same digits everywhere.

pub type Cents = i64;

/// n / d rounded half away from zero. `d` must be positive.
pub fn div_round(n: i128, d: i128) -> i128 {
    assert!(d > 0, "div_round: divisor must be positive");
    let q = n / d;
    let r = n % d;
    if 2 * r.abs() >= d {
        q + n.signum()
    } else {
        q
    }
}

/// n / d rounded toward negative infinity. `d` must be positive.
pub fn div_floor(n: i128, d: i128) -> i128 {
    assert!(d > 0, "div_floor: divisor must be positive");
    let q = n / d;
    if n % d != 0 && n < 0 {
        q - 1
    } else {
        q
    }
}

/// "4802900" or "4802900.50" or "-50000" -> cents.
pub fn parse_usd(s: &str) -> Result<Cents, String> {
    let t = s.trim();
    let (neg, t) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t),
    };
    let (whole, frac) = match t.split_once('.') {
        Some((w, f)) => (w, f),
        None => (t, ""),
    };
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("not a USD amount: `{s}`"));
    }
    if frac.len() > 2 || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("not a USD amount (max 2 decimals): `{s}`"));
    }
    let w: i64 = whole.parse().map_err(|_| format!("USD overflow: `{s}`"))?;
    let f: i64 = if frac.is_empty() {
        0
    } else {
        format!("{frac:0<2}").parse().unwrap_or(0)
    };
    let c = w
        .checked_mul(100)
        .and_then(|x| x.checked_add(f))
        .ok_or_else(|| format!("USD overflow: `{s}`"))?;
    Ok(if neg { -c } else { c })
}

/// cents -> "4802900" when whole dollars, else "4802900.50".
pub fn fmt_usd(c: Cents) -> String {
    let sign = if c < 0 { "-" } else { "" };
    let a = c.unsigned_abs();
    if a % 100 == 0 {
        format!("{sign}{}", a / 100)
    } else {
        format!("{sign}{}.{:02}", a / 100, a % 100)
    }
}

fn group(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// cents -> "$4,802,900" (whole dollars, half away from zero) for prose and the PDF.
pub fn usd_display(c: Cents) -> String {
    let d = div_round(c as i128, 100) as i64;
    let sign = if d < 0 { "-" } else { "" };
    format!("{sign}${}", group(d.unsigned_abs()))
}

pub fn count_display(n: i64) -> String {
    let sign = if n < 0 { "-" } else { "" };
    format!("{sign}{}", group(n.unsigned_abs()))
}

/// tenths -> "15.8".
pub fn fmt_tenths(t: i64) -> String {
    let sign = if t < 0 { "-" } else { "" };
    let a = t.unsigned_abs();
    format!("{sign}{}.{}", a / 10, a % 10)
}

/// "15.8" / "15" / "-3.2" -> tenths.
pub fn parse_tenths(s: &str) -> Result<i64, String> {
    let t = s.trim();
    let (neg, t) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t),
    };
    let (w, f) = t.split_once('.').unwrap_or((t, "0"));
    if w.is_empty()
        || f.len() != 1
        || !w.bytes().all(|b| b.is_ascii_digit())
        || !f.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(format!("not a one-decimal number: `{s}`"));
    }
    let v: i64 = w.parse::<i64>().map_err(|e| e.to_string())? * 10 + f.parse::<i64>().unwrap();
    Ok(if neg { -v } else { v })
}

/// Operating net burn for one month: disbursements minus collections. Financing is
/// not operating cash and never reduces burn. Negative burn means cash-flow positive.
pub fn net_burn(collections: Cents, disbursements: Cents) -> Cents {
    disbursements - collections
}

/// Mean of a window, rounded half away from zero to the cent. `None` for an empty window.
pub fn mean(values: &[Cents]) -> Option<Cents> {
    if values.is_empty() {
        return None;
    }
    let s: i128 = values.iter().map(|v| *v as i128).sum();
    Some(div_round(s, values.len() as i128) as Cents)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runway {
    /// Months of runway in tenths, floored (conservative: never rounds up).
    Months(i64),
    /// Burn is zero or negative: the company is not consuming cash. Typed, never a number.
    DefaultAlive,
}

/// Runway = cash / monthly burn, floored to a tenth of a month.
pub fn runway(cash: Cents, burn: Cents) -> Runway {
    if burn <= 0 {
        return Runway::DefaultAlive;
    }
    if cash <= 0 {
        return Runway::Months(0);
    }
    Runway::Months(div_floor(cash as i128 * 10, burn as i128) as i64)
}

/// Period-over-period growth in tenths of a percent, half away from zero.
/// `None` when the base is not positive (growth from zero is not a percentage).
pub fn growth_tenths(prev: Cents, cur: Cents) -> Option<i64> {
    if prev <= 0 {
        return None;
    }
    Some(div_round((cur as i128 - prev as i128) * 1000, prev as i128) as i64)
}

/// ARR is twelve times end-of-period MRR. One definition, printed with the number.
pub fn arr(mrr: Cents) -> Cents {
    mrr * 12
}

/// Cash roll-forward residual: bank close minus (open + collections - disbursements + financing).
/// Zero means the bank balance is fully explained by the recorded flows.
pub fn residual(open: Cents, coll: Cents, disb: Cents, fin: Cents, close: Cents) -> Cents {
    close - (open + coll - disb + fin)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recon {
    Match,
    Mismatch,
}

impl Recon {
    pub fn as_str(self) -> &'static str {
        match self {
            Recon::Match => "match",
            Recon::Mismatch => "mismatch",
        }
    }
}

/// Compare a reported figure `a` with the ledger figure `b`. Both are kept; the
/// result is a verdict and a signed delta (b - a). Nothing is averaged or overwritten.
pub fn reconcile(a: i64, b: i64, tolerance: i64) -> (Recon, i64) {
    let d = b - a;
    if d.abs() <= tolerance {
        (Recon::Match, d)
    } else {
        (Recon::Mismatch, d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounding() {
        assert_eq!(div_round(5, 2), 3);
        assert_eq!(div_round(-5, 2), -3);
        assert_eq!(div_round(4, 3), 1);
        assert_eq!(div_floor(-1, 10), -1);
        assert_eq!(div_floor(19, 10), 1);
    }
    #[test]
    fn usd_roundtrip_and_display() {
        assert_eq!(parse_usd("4802900").unwrap(), 480_290_000);
        assert_eq!(parse_usd("12.5").unwrap(), 1250);
        assert_eq!(parse_usd("-50000").unwrap(), -5_000_000);
        assert!(parse_usd("1,000").is_err());
        assert!(parse_usd("1.234").is_err());
        assert_eq!(fmt_usd(480_290_000), "4802900");
        assert_eq!(fmt_usd(-1250), "-12.50");
        assert_eq!(usd_display(480_290_000), "$4,802,900");
        assert_eq!(usd_display(-5_000_000), "-$50,000");
        assert_eq!(count_display(1234), "1,234");
    }
    #[test]
    fn tenths() {
        assert_eq!(fmt_tenths(158), "15.8");
        assert_eq!(fmt_tenths(-32), "-3.2");
        assert_eq!(parse_tenths("15.8").unwrap(), 158);
        assert_eq!(parse_tenths("18").unwrap(), 180);
        assert!(parse_tenths("1.25").is_err());
    }
    #[test]
    fn ferrow_q3_reference_numbers() {
        // Synthetic Ferrow Systems Q3 2026: burn Jul 284,100 Aug 339,300 Sep 285,700.
        let b = mean(&[28_410_000, 33_930_000, 28_570_000]).unwrap();
        assert_eq!(fmt_usd(b), "303033.33");
        assert_eq!(runway(480_290_000, b), Runway::Months(158));
        assert_eq!(growth_tenths(14_190_000, 16_340_000), Some(152));
        assert_eq!(arr(16_340_000), 196_080_000);
    }
    #[test]
    fn runway_edges() {
        assert_eq!(runway(100, 0), Runway::DefaultAlive);
        assert_eq!(runway(100, -5), Runway::DefaultAlive);
        assert_eq!(runway(-100, 5), Runway::Months(0));
        assert_eq!(growth_tenths(0, 10), None);
    }
    #[test]
    fn reconcile_keeps_both() {
        assert_eq!(
            reconcile(576_200_000, 571_200_000, 0),
            (Recon::Mismatch, -5_000_000)
        );
        assert_eq!(reconcile(5, 5, 0), (Recon::Match, 0));
        assert_eq!(residual(100, 10, 30, 0, 80), 0);
    }
}
