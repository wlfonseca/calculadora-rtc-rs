//! Faithful port of the subset of `java.math.BigDecimal` used by the Java engines:
//! an arbitrary-size unscaled integer plus an `i32` scale. No floating point anywhere.

mod mag;

use mag::Mag;
use std::cmp::Ordering;
use std::fmt;

/// `java.math.RoundingMode` (without `UNNECESSARY`, which the engines never use).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingMode {
    Up,
    Down,
    Ceiling,
    Floor,
    HalfUp,
    HalfDown,
    HalfEven,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecimalError {
    /// Java: `NumberFormatException`.
    Parse,
    /// Java: `ArithmeticException` (division by zero / undefined).
    DivisionByZero,
}

/// `value = (-1)^neg * mag * 10^-scale`. Zero is never negative.
#[derive(Clone, Debug)]
pub struct Decimal {
    neg: bool,
    mag: Mag,
    scale: i32,
}

/// Java `MathContext.DECIMAL128` precision.
pub const DECIMAL128_DIGITS: u32 = 34;

fn digit_count(m: &Mag) -> u32 {
    m.to_dec_string().len() as u32
}

/// Rounds `num/den` (magnitudes) to an integer magnitude according to `mode`.
/// Returns (rounded, exact).
fn div_round(num: &Mag, den: &Mag, neg: bool, mode: RoundingMode) -> (Mag, bool) {
    let (q, r) = num.divrem(den);
    if r.is_zero() {
        return (q, true);
    }
    let twice = r.add(&r).cmp(den);
    let up = match mode {
        RoundingMode::Up => true,
        RoundingMode::Down => false,
        RoundingMode::Ceiling => !neg,
        RoundingMode::Floor => neg,
        RoundingMode::HalfUp => twice != Ordering::Less,
        RoundingMode::HalfDown => twice == Ordering::Greater,
        RoundingMode::HalfEven => twice == Ordering::Greater || (twice == Ordering::Equal && q.is_odd()),
    };
    (if up { q.add(&Mag::from_u64(1)) } else { q }, false)
}

impl Decimal {
    fn make(neg: bool, mag: Mag, scale: i32) -> Decimal {
        let neg = neg && !mag.is_zero();
        Decimal { neg, mag, scale }
    }

    /// `new BigDecimal(BigInteger.valueOf(unscaled), scale)`.
    pub fn new(unscaled: i64, scale: i32) -> Decimal {
        Decimal::make(unscaled < 0, Mag::from_u64(unscaled.unsigned_abs()), scale)
    }

    /// `BigDecimal.ZERO` (scale 0).
    pub fn zero() -> Decimal {
        Decimal::new(0, 0)
    }

    pub fn one() -> Decimal {
        Decimal::new(1, 0)
    }

    pub fn from_i64(v: i64) -> Decimal {
        Decimal::new(v, 0)
    }

    /// `new BigDecimal(String)`: optional sign, digits with at most one `.`, optional `E[+-]n`.
    pub fn parse(s: &str) -> Result<Decimal, DecimalError> {
        let b = s.as_bytes();
        let mut i = 0;
        let mut neg = false;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            neg = b[i] == b'-';
            i += 1;
        }
        let mut digits: Vec<u8> = Vec::new();
        let mut frac = 0i64;
        let mut seen_dot = false;
        while i < b.len() {
            match b[i] {
                b'0'..=b'9' => {
                    digits.push(b[i]);
                    if seen_dot {
                        frac += 1;
                    }
                }
                b'.' if !seen_dot => seen_dot = true,
                _ => break,
            }
            i += 1;
        }
        if digits.is_empty() {
            return Err(DecimalError::Parse);
        }
        let mut exp = 0i64;
        if i < b.len() {
            if b[i] != b'e' && b[i] != b'E' {
                return Err(DecimalError::Parse);
            }
            i += 1;
            let mut eneg = false;
            if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
                eneg = b[i] == b'-';
                i += 1;
            }
            if i >= b.len() {
                return Err(DecimalError::Parse);
            }
            while i < b.len() {
                if !b[i].is_ascii_digit() {
                    return Err(DecimalError::Parse);
                }
                exp = exp * 10 + (b[i] - b'0') as i64;
                if exp > i32::MAX as i64 {
                    return Err(DecimalError::Parse);
                }
                i += 1;
            }
            if eneg {
                exp = -exp;
            }
        }
        let scale = frac - exp;
        if scale > i32::MAX as i64 || scale < i32::MIN as i64 {
            return Err(DecimalError::Parse);
        }
        Ok(Decimal::make(neg, Mag::from_dec_digits(&digits), scale as i32))
    }

    pub fn scale(&self) -> i32 {
        self.scale
    }

    /// `signum()`: -1, 0 or 1.
    pub fn signum(&self) -> i32 {
        if self.mag.is_zero() {
            0
        } else if self.neg {
            -1
        } else {
            1
        }
    }

    /// `precision()`: digits of the unscaled value (1 for zero).
    pub fn precision(&self) -> u32 {
        digit_count(&self.mag)
    }

    pub fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }

    pub fn negate(&self) -> Decimal {
        Decimal::make(!self.neg, self.mag.clone(), self.scale)
    }

    pub fn abs(&self) -> Decimal {
        Decimal::make(false, self.mag.clone(), self.scale)
    }

    /// Unscaled magnitude brought to `target` scale (target >= self.scale).
    fn mag_at(&self, target: i32) -> Mag {
        let diff = (target as i64 - self.scale as i64) as u32;
        if diff == 0 {
            self.mag.clone()
        } else {
            self.mag.mul(&Mag::pow10(diff))
        }
    }

    pub fn add(&self, o: &Decimal) -> Decimal {
        let scale = self.scale.max(o.scale);
        let (a, b) = (self.mag_at(scale), o.mag_at(scale));
        if self.neg == o.neg {
            return Decimal::make(self.neg, a.add(&b), scale);
        }
        match a.cmp(&b) {
            Ordering::Equal => Decimal::make(false, Mag::zero(), scale),
            Ordering::Greater => Decimal::make(self.neg, a.sub(&b), scale),
            Ordering::Less => Decimal::make(o.neg, b.sub(&a), scale),
        }
    }

    pub fn subtract(&self, o: &Decimal) -> Decimal {
        self.add(&o.negate())
    }

    /// Exact; result scale is the sum of the scales (Java `multiply`).
    pub fn multiply(&self, o: &Decimal) -> Decimal {
        Decimal::make(self.neg != o.neg, self.mag.mul(&o.mag), self.scale + o.scale)
    }

    /// `compareTo`: ignores scale.
    pub fn compare_to(&self, o: &Decimal) -> Ordering {
        let (sa, sb) = (self.signum(), o.signum());
        if sa != sb {
            return sa.cmp(&sb);
        }
        if sa == 0 {
            return Ordering::Equal;
        }
        let scale = self.scale.max(o.scale);
        let c = self.mag_at(scale).cmp(&o.mag_at(scale));
        if self.neg {
            c.reverse()
        } else {
            c
        }
    }

    /// Java `equals`: same unscaled value AND same scale (2.0 != 2.00).
    pub fn equals_scale(&self, o: &Decimal) -> bool {
        self.scale == o.scale && self.neg == o.neg && self.mag == o.mag
    }

    /// Java `max`: `this` when equal.
    pub fn max(&self, o: &Decimal) -> Decimal {
        if self.compare_to(o) != Ordering::Less { self.clone() } else { o.clone() }
    }

    /// Java `min`: `this` when equal.
    pub fn min(&self, o: &Decimal) -> Decimal {
        if self.compare_to(o) != Ordering::Greater { self.clone() } else { o.clone() }
    }

    /// `setScale(n, mode)`.
    pub fn set_scale(&self, new_scale: i32, mode: RoundingMode) -> Decimal {
        if new_scale >= self.scale {
            return Decimal::make(self.neg, self.mag_at(new_scale), new_scale);
        }
        let drop = (self.scale as i64 - new_scale as i64) as u32;
        let (q, _) = div_round(&self.mag, &Mag::pow10(drop), self.neg, mode);
        Decimal::make(self.neg, q, new_scale)
    }

    /// `divide(divisor, scale, roundingMode)`.
    pub fn divide_scale(&self, o: &Decimal, scale: i32, mode: RoundingMode) -> Result<Decimal, DecimalError> {
        if o.is_zero() {
            return Err(DecimalError::DivisionByZero);
        }
        // result unscaled = round(ua * 10^e / ub) with e = scale - sa + sb
        let e = scale as i64 - self.scale as i64 + o.scale as i64;
        let (num, den) = if e >= 0 {
            (self.mag.mul(&Mag::pow10(e as u32)), o.mag.clone())
        } else {
            (self.mag.clone(), o.mag.mul(&Mag::pow10((-e) as u32)))
        };
        let neg = self.neg != o.neg;
        let (q, _) = div_round(&num, &den, neg, mode);
        Ok(Decimal::make(neg, q, scale))
    }

    /// `divide(divisor, new MathContext(precision, HALF_EVEN))`.
    /// Exact quotients are stripped down to the preferred scale (`this.scale - divisor.scale`).
    pub fn divide_mc(&self, o: &Decimal, precision: u32) -> Result<Decimal, DecimalError> {
        if o.is_zero() {
            return Err(DecimalError::DivisionByZero);
        }
        let preferred = self.scale as i64 - o.scale as i64;
        if self.is_zero() {
            return Ok(Decimal::make(false, Mag::zero(), preferred.clamp(i32::MIN as i64, i32::MAX as i64) as i32));
        }
        let (da, db) = (digit_count(&self.mag) as i64, digit_count(&o.mag) as i64);
        let k = (precision as i64 + 2 + db - da).max(0);
        let num = self.mag.mul(&Mag::pow10(k as u32));
        let (q, r) = num.divrem(&o.mag);
        let neg = self.neg != o.neg;
        let dq = digit_count(&q) as i64;
        let drop = (dq - precision as i64).max(0);
        let mut scale = self.scale as i64 - o.scale as i64 + k;
        let mut exact = r.is_zero();
        let mut res = q;
        if drop > 0 {
            let p = Mag::pow10(drop as u32);
            let (qq, rem) = res.divrem(&p);
            let twice = rem.add(&rem).cmp(&p);
            // sticky bit: a non-zero global remainder breaks a tie upward
            let ord = if twice == Ordering::Equal && !r.is_zero() { Ordering::Greater } else { twice };
            let up = ord == Ordering::Greater || (ord == Ordering::Equal && qq.is_odd());
            exact = exact && rem.is_zero();
            res = if up { qq.add(&Mag::from_u64(1)) } else { qq };
            scale -= drop;
            if digit_count(&res) as i64 > precision as i64 {
                res = res.divrem_small(10).0; // 10^precision -> 10^(precision-1)
                scale -= 1;
            }
        }
        let mut out = Decimal::make(neg, res, scale as i32);
        if exact {
            out = out.strip_to_scale(preferred);
        }
        Ok(out)
    }

    /// `divide(divisor, MathContext.DECIMAL128)`.
    pub fn divide(&self, o: &Decimal) -> Result<Decimal, DecimalError> {
        self.divide_mc(o, DECIMAL128_DIGITS)
    }

    /// Removes trailing zeros while `scale > preferred`.
    fn strip_to_scale(mut self, preferred: i64) -> Decimal {
        while (self.scale as i64) > preferred && !self.mag.is_zero() {
            let (q, r) = self.mag.divrem_small(10);
            if r != 0 {
                break;
            }
            self.mag = q;
            self.scale -= 1;
        }
        self
    }

    /// `stripTrailingZeros()`: zero becomes `BigDecimal.ZERO` (scale 0, Java 8+).
    pub fn strip_trailing_zeros(&self) -> Decimal {
        if self.is_zero() {
            return Decimal::zero();
        }
        self.clone().strip_to_scale(i64::MIN)
    }

    /// `movePointLeft(n)`: scale becomes `max(scale + n, 0)`; `n == 0` returns `this`.
    pub fn move_point_left(&self, n: i32) -> Decimal {
        if n == 0 {
            return self.clone();
        }
        let ns = self.scale + n;
        let d = Decimal::make(self.neg, self.mag.clone(), ns);
        if ns < 0 { d.set_scale(0, RoundingMode::Down) } else { d }
    }

    /// `movePointRight(n)`: scale becomes `max(scale - n, 0)`; `n == 0` returns `this`.
    pub fn move_point_right(&self, n: i32) -> Decimal {
        if n == 0 {
            return self.clone();
        }
        let ns = self.scale - n;
        let d = Decimal::make(self.neg, self.mag.clone(), ns);
        if ns < 0 { d.set_scale(0, RoundingMode::Down) } else { d }
    }

    /// `toPlainString()`.
    pub fn to_plain_string(&self) -> String {
        let digits = self.mag.to_dec_string();
        let mut out = String::new();
        if self.neg {
            out.push('-');
        }
        if self.scale == 0 {
            out.push_str(&digits);
        } else if self.scale < 0 {
            if self.is_zero() {
                return "0".to_string();
            }
            out.push_str(&digits);
            out.extend(std::iter::repeat('0').take((-(self.scale as i64)) as usize));
        } else {
            let sc = self.scale as usize;
            if digits.len() > sc {
                out.push_str(&digits[..digits.len() - sc]);
                out.push('.');
                out.push_str(&digits[digits.len() - sc..]);
            } else {
                out.push_str("0.");
                out.extend(std::iter::repeat('0').take(sc - digits.len()));
                out.push_str(&digits);
            }
        }
        out
    }
}

/// `BigDecimal.toString()`: scientific notation when `scale < 0` or adjusted exponent < -6.
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = self.mag.to_dec_string();
        let mut out = String::new();
        if self.neg {
            out.push('-');
        }
        if self.scale == 0 {
            out.push_str(&digits);
            return f.write_str(&out);
        }
        let adjusted = -(self.scale as i64) + (digits.len() as i64 - 1);
        if self.scale > 0 && adjusted >= -6 {
            let sc = self.scale as usize;
            if digits.len() > sc {
                out.push_str(&digits[..digits.len() - sc]);
                out.push('.');
                out.push_str(&digits[digits.len() - sc..]);
            } else {
                out.push_str("0.");
                out.extend(std::iter::repeat('0').take(sc - digits.len()));
                out.push_str(&digits);
            }
        } else {
            out.push_str(&digits[..1]);
            if digits.len() > 1 {
                out.push('.');
                out.push_str(&digits[1..]);
            }
            if adjusted != 0 {
                out.push('E');
                if adjusted > 0 {
                    out.push('+');
                }
                out.push_str(&adjusted.to_string());
            }
        }
        f.write_str(&out)
    }
}

#[cfg(test)]
mod tests;
