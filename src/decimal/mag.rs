//! Minimal unsigned arbitrary-precision integer (little-endian u32 limbs).
//! Only what `Decimal` needs: add, sub, mul, divrem, powers of ten, decimal text.

use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mag(Vec<u32>); // no trailing zero limbs; zero is empty

impl Mag {
    pub fn zero() -> Mag {
        Mag(Vec::new())
    }

    pub fn from_u64(v: u64) -> Mag {
        let mut m = Mag(vec![v as u32, (v >> 32) as u32]);
        m.trim();
        m
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn is_odd(&self) -> bool {
        self.0.first().map_or(false, |l| l & 1 == 1)
    }

    pub fn cmp(&self, o: &Mag) -> Ordering {
        if self.0.len() != o.0.len() {
            return self.0.len().cmp(&o.0.len());
        }
        for i in (0..self.0.len()).rev() {
            if self.0[i] != o.0[i] {
                return self.0[i].cmp(&o.0[i]);
            }
        }
        Ordering::Equal
    }

    pub fn add(&self, o: &Mag) -> Mag {
        let (a, b) = if self.0.len() >= o.0.len() { (&self.0, &o.0) } else { (&o.0, &self.0) };
        let mut r = Vec::with_capacity(a.len() + 1);
        let mut carry = 0u64;
        for i in 0..a.len() {
            let s = a[i] as u64 + *b.get(i).unwrap_or(&0) as u64 + carry;
            r.push(s as u32);
            carry = s >> 32;
        }
        if carry > 0 {
            r.push(carry as u32);
        }
        Mag(r)
    }

    /// Requires `self >= o`.
    pub fn sub(&self, o: &Mag) -> Mag {
        let mut r = Vec::with_capacity(self.0.len());
        let mut borrow = 0i64;
        for i in 0..self.0.len() {
            let t = self.0[i] as i64 - *o.0.get(i).unwrap_or(&0) as i64 - borrow;
            r.push(t as u32);
            borrow = (t < 0) as i64;
        }
        debug_assert!(borrow == 0);
        let mut m = Mag(r);
        m.trim();
        m
    }

    pub fn mul(&self, o: &Mag) -> Mag {
        if self.is_zero() || o.is_zero() {
            return Mag::zero();
        }
        let mut r = vec![0u32; self.0.len() + o.0.len()];
        for (i, &x) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &y) in o.0.iter().enumerate() {
                let t = x as u64 * y as u64 + r[i + j] as u64 + carry;
                r[i + j] = t as u32;
                carry = t >> 32;
            }
            r[i + o.0.len()] = carry as u32;
        }
        let mut m = Mag(r);
        m.trim();
        m
    }

    pub fn mul_small(&self, k: u32) -> Mag {
        self.mul(&Mag::from_u64(k as u64))
    }

    pub fn divrem_small(&self, d: u32) -> (Mag, u32) {
        let mut q = vec![0u32; self.0.len()];
        let mut rem = 0u64;
        for i in (0..self.0.len()).rev() {
            let cur = (rem << 32) | self.0[i] as u64;
            q[i] = (cur / d as u64) as u32;
            rem = cur % d as u64;
        }
        let mut m = Mag(q);
        m.trim();
        (m, rem as u32)
    }

    /// Knuth algorithm D. Panics on division by zero (callers check).
    pub fn divrem(&self, v: &Mag) -> (Mag, Mag) {
        assert!(!v.is_zero());
        if self.cmp(v) == Ordering::Less {
            return (Mag::zero(), self.clone());
        }
        if v.0.len() == 1 {
            let (q, r) = self.divrem_small(v.0[0]);
            return (q, Mag::from_u64(r as u64));
        }
        let n = v.0.len();
        let s = v.0[n - 1].leading_zeros();
        let vn = shl_limbs(&v.0, s, n);
        let mut un = shl_limbs(&self.0, s, self.0.len() + 1);
        let m = self.0.len() - n;
        let mut q = vec![0u32; m + 1];
        const B: u64 = 1 << 32;
        for j in (0..=m).rev() {
            let num = ((un[j + n] as u64) << 32) | un[j + n - 1] as u64;
            let mut qhat = num / vn[n - 1] as u64;
            let mut rhat = num % vn[n - 1] as u64;
            while qhat >= B || qhat * vn[n - 2] as u64 > ((rhat << 32) | un[j + n - 2] as u64) {
                qhat -= 1;
                rhat += vn[n - 1] as u64;
                if rhat >= B {
                    break;
                }
            }
            let mut borrow = 0i64;
            let mut carry = 0u64;
            for i in 0..n {
                let p = qhat * vn[i] as u64 + carry;
                carry = p >> 32;
                let t = un[i + j] as i64 - borrow - (p & 0xFFFF_FFFF) as i64;
                un[i + j] = t as u32;
                borrow = (t < 0) as i64;
            }
            let t = un[j + n] as i64 - borrow - carry as i64;
            un[j + n] = t as u32;
            if t < 0 {
                qhat -= 1;
                let mut c = 0u64;
                for i in 0..n {
                    let sum = un[i + j] as u64 + vn[i] as u64 + c;
                    un[i + j] = sum as u32;
                    c = sum >> 32;
                }
                un[j + n] = un[j + n].wrapping_add(c as u32);
            }
            q[j] = qhat as u32;
        }
        // remainder = un[0..n] >> s
        let mut r = vec![0u32; n];
        for i in 0..n {
            let lo = un[i] >> s;
            let hi = if s == 0 { 0 } else { un[i + 1] << (32 - s) };
            r[i] = lo | hi;
        }
        let mut qm = Mag(q);
        qm.trim();
        let mut rm = Mag(r);
        rm.trim();
        (qm, rm)
    }

    pub fn pow10(n: u32) -> Mag {
        let mut r = Mag::from_u64(1);
        let mut left = n;
        while left >= 9 {
            r = r.mul_small(1_000_000_000);
            left -= 9;
        }
        if left > 0 {
            r = r.mul_small(10u32.pow(left));
        }
        r
    }

    /// Decimal digits, no sign, "0" for zero.
    pub fn to_dec_string(&self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let mut chunks: Vec<u32> = Vec::new();
        let mut cur = self.clone();
        while !cur.is_zero() {
            let (q, r) = cur.divrem_small(1_000_000_000);
            chunks.push(r);
            cur = q;
        }
        let mut s = chunks.pop().unwrap().to_string();
        while let Some(c) = chunks.pop() {
            s.push_str(&format!("{:09}", c));
        }
        s
    }

    /// Parses ASCII digits (already validated, non-empty).
    pub fn from_dec_digits(d: &[u8]) -> Mag {
        let mut r = Mag::zero();
        for chunk in d.chunks(9) {
            let mut v = 0u32;
            for &c in chunk {
                v = v * 10 + (c - b'0') as u32;
            }
            r = r.mul_small(10u32.pow(chunk.len() as u32)).add(&Mag::from_u64(v as u64));
        }
        r
    }
}

fn shl_limbs(a: &[u32], s: u32, out_len: usize) -> Vec<u32> {
    let mut r = vec![0u32; out_len];
    for i in 0..a.len() {
        r[i] |= a[i] << s;
        if s > 0 && i + 1 < out_len {
            r[i + 1] |= a[i] >> (32 - s);
        }
    }
    r
}
