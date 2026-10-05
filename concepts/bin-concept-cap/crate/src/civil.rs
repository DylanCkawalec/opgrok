//! Civil dates without a clock (the as-of date is always an input).

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's days_from_civil).
pub fn days(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// A parsed `YYYY-MM-DD`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub y: i64,
    pub m: u32,
    pub d: u32,
}

impl Date {
    pub fn parse(s: &str) -> Result<Date, String> {
        let p: Vec<&str> = s.split('-').collect();
        if p.len() != 3 || p[0].len() != 4 || p[1].len() != 2 || p[2].len() != 2 {
            return Err(format!("bad date {s:?} (want YYYY-MM-DD)"));
        }
        let y = p[0].parse().map_err(|_| format!("bad year in {s:?}"))?;
        let m: u32 = p[1].parse().map_err(|_| format!("bad month in {s:?}"))?;
        let d: u32 = p[2].parse().map_err(|_| format!("bad day in {s:?}"))?;
        if !(1..=12).contains(&m) || d == 0 || d > 31 {
            return Err(format!("bad date {s:?}"));
        }
        Ok(Date { y, m, d })
    }
    pub fn ordinal(&self) -> i64 {
        days(self.y, self.m, self.d)
    }
    /// Actual days from `self` to `to`.
    pub fn days_to(&self, to: &Date) -> i64 {
        to.ordinal() - self.ordinal()
    }
    /// Whole months from `self` to `to` (same rule as the brief's fixture_math.months_between).
    pub fn months_to(&self, to: &Date) -> i64 {
        (to.y - self.y) * 12 + (to.m as i64 - self.m as i64) - if to.d < self.d { 1 } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn day_counts() {
        let n = Date::parse("2026-07-15").unwrap();
        assert_eq!(n.days_to(&Date::parse("2026-09-30").unwrap()), 77);
        assert_eq!(n.days_to(&Date::parse("2027-01-31").unwrap()), 200);
        assert_eq!(
            Date::parse("2025-08-01")
                .unwrap()
                .months_to(&Date::parse("2026-08-01").unwrap()),
            12
        );
        assert_eq!(
            Date::parse("2026-01-15")
                .unwrap()
                .months_to(&Date::parse("2026-05-12").unwrap()),
            3
        );
        assert_eq!(days(1970, 1, 1), 0);
        assert!(Date::parse("2026-13-01").is_err() && Date::parse("26-01-01").is_err());
    }
}
