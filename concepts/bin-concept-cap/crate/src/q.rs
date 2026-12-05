//! Exact rationals over i128 (Mode 2: no floats; display rounding happens only at print).

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// A normalized rational: `d > 0`, `gcd(|n|, d) = 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Q {
    n: i128,
    d: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Q {
    pub const ZERO: Q = Q { n: 0, d: 1 };
    pub const ONE: Q = Q { n: 1, d: 1 };

    pub fn new(n: i128, d: i128) -> Q {
        assert!(d != 0, "zero denominator");
        let s = if d < 0 { -1 } else { 1 };
        let g = gcd(n, d).max(1);
        Q {
            n: s * n / g,
            d: s * d / g,
        }
    }
    pub fn int(n: i128) -> Q {
        Q { n, d: 1 }
    }
    pub fn numer(&self) -> i128 {
        self.n
    }
    pub fn denom(&self) -> i128 {
        self.d
    }
    /// Parses `"12"`, `"-3"`, `"0.12"`, `"72/95"`.
    pub fn parse(s: &str) -> Result<Q, String> {
        let s = s.trim();
        if let Some((a, b)) = s.split_once('/') {
            let n: i128 = a
                .trim()
                .parse()
                .map_err(|_| format!("bad rational {s:?}"))?;
            let d: i128 = b
                .trim()
                .parse()
                .map_err(|_| format!("bad rational {s:?}"))?;
            if d == 0 {
                return Err(format!("zero denominator in {s:?}"));
            }
            return Ok(Q::new(n, d));
        }
        if let Some((a, b)) = s.split_once('.') {
            let neg = a.starts_with('-');
            let ip: i128 = if a == "-" || a.is_empty() {
                0
            } else {
                a.parse().map_err(|_| format!("bad decimal {s:?}"))?
            };
            if b.is_empty() || !b.bytes().all(|c| c.is_ascii_digit()) {
                return Err(format!("bad decimal {s:?}"));
            }
            let scale = 10i128.pow(b.len() as u32);
            let fp: i128 = b.parse().unwrap();
            let n = ip.abs() * scale + fp;
            return Ok(Q::new(if neg { -n } else { n }, scale));
        }
        s.parse::<i128>()
            .map(Q::int)
            .map_err(|_| format!("bad number {s:?}"))
    }
    pub fn floor(&self) -> i128 {
        self.n.div_euclid(self.d)
    }
    pub fn ceil(&self) -> i128 {
        -(-self.n).div_euclid(self.d)
    }
    pub fn abs(&self) -> Q {
        Q {
            n: self.n.abs(),
            d: self.d,
        }
    }
    pub fn is_integer(&self) -> bool {
        self.d == 1
    }
    pub fn min(self, o: Q) -> Q {
        if self <= o {
            self
        } else {
            o
        }
    }
    pub fn max(self, o: Q) -> Q {
        if self >= o {
            self
        } else {
            o
        }
    }
    /// Display only: rounds half away from zero to `dp` decimals.
    pub fn fixed(&self, dp: u32) -> String {
        let scale = 10i128.pow(dp);
        let x = self.n.abs() * scale * 2 + self.d;
        let r = x / (2 * self.d); // round half up on the magnitude
        let sign = if self.n < 0 && r != 0 { "-" } else { "" };
        if dp == 0 {
            return format!("{sign}{r}");
        }
        format!(
            "{sign}{}.{:0width$}",
            r / scale,
            r % scale,
            width = dp as usize
        )
    }
    /// Percentage of `part` in `whole`, exact.
    pub fn pct(part: i128, whole: i128) -> Q {
        Q::new(part * 100, whole)
    }
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}/{}", self.n, self.d)
        }
    }
}

impl PartialOrd for Q {
    fn partial_cmp(&self, o: &Q) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Q {
    fn cmp(&self, o: &Q) -> Ordering {
        (self.n * o.d).cmp(&(o.n * self.d))
    }
}
impl Add for Q {
    type Output = Q;
    fn add(self, o: Q) -> Q {
        let g = gcd(self.d, o.d);
        Q::new(self.n * (o.d / g) + o.n * (self.d / g), self.d / g * o.d)
    }
}
impl Sub for Q {
    type Output = Q;
    fn sub(self, o: Q) -> Q {
        self + (-o)
    }
}
impl Neg for Q {
    type Output = Q;
    fn neg(self) -> Q {
        Q {
            n: -self.n,
            d: self.d,
        }
    }
}
impl Mul for Q {
    type Output = Q;
    fn mul(self, o: Q) -> Q {
        let g1 = gcd(self.n, o.d).max(1);
        let g2 = gcd(o.n, self.d).max(1);
        Q::new((self.n / g1) * (o.n / g2), (self.d / g2) * (o.d / g1))
    }
}
impl Div for Q {
    type Output = Q;
    fn div(self, o: Q) -> Q {
        assert!(o.n != 0, "division by zero");
        self * Q::new(o.d, o.n)
    }
}
impl From<i128> for Q {
    fn from(n: i128) -> Q {
        Q::int(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_ops_and_print() {
        assert_eq!(Q::parse("0.12").unwrap(), Q::new(3, 25));
        assert_eq!(Q::parse("72/95").unwrap() * Q::int(95), Q::int(72));
        assert_eq!(Q::parse("-1.5").unwrap(), Q::new(-3, 2));
        assert!(Q::parse("1/0").is_err() && Q::parse("x").is_err());
        assert_eq!(Q::new(231000, 73).fixed(2), "3164.38");
        assert_eq!(Q::new(1, 8).fixed(2), "0.13");
        assert_eq!(Q::new(-1, 8).fixed(2), "-0.13");
        assert_eq!(Q::new(7, 2).floor(), 3);
        assert_eq!(Q::new(7, 2).ceil(), 4);
        assert_eq!(Q::new(-7, 2).floor(), -4);
        assert!(Q::parse("0.28").unwrap() < Q::parse("0.31").unwrap());
        assert_eq!(Q::pct(3_000_000, 17_655_555).fixed(2), "16.99");
    }
}
