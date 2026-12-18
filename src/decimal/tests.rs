use super::mag::Mag;
use super::RoundingMode::*;
use super::*;
use std::cmp::Ordering;

fn d(s: &str) -> Decimal {
    Decimal::parse(s).unwrap()
}

fn ts(x: &Decimal) -> String {
    x.to_string()
}

// ---------- big integer ----------

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 11
    }
}

fn rand_mag(g: &mut Lcg, limbs: usize) -> Mag {
    let mut s = String::new();
    for _ in 0..limbs * 9 {
        s.push((b'0' + (g.next() % 10) as u8) as char);
    }
    Mag::from_dec_digits(s.as_bytes())
}

#[test]
fn mag_divrem_identity_fuzz() {
    let mut g = Lcg(42);
    for i in 0..400 {
        let n = 1 + (g.next() % 9) as usize;
        let u = rand_mag(&mut g, n);
        let n = 1 + (g.next() % 5) as usize;
        let v = rand_mag(&mut g, n);
        if v.is_zero() {
            continue;
        }
        let (q, r) = u.divrem(&v);
        assert_eq!(r.cmp(&v), Ordering::Less, "case {i}");
        assert_eq!(q.mul(&v).add(&r), u, "case {i}");
    }
}

#[test]
fn mag_matches_u128() {
    let mut g = Lcg(7);
    for _ in 0..500 {
        let a = ((g.next() as u128) << 64) | ((g.next() as u128) << 20) | g.next() as u128;
        let b = ((g.next() as u128) % (1 << 70)) + 1;
        let (ma, mb) = (Mag::from_dec_digits(a.to_string().as_bytes()), Mag::from_dec_digits(b.to_string().as_bytes()));
        let (q, r) = ma.divrem(&mb);
        assert_eq!(q.to_dec_string(), (a / b).to_string());
        assert_eq!(r.to_dec_string(), (a % b).to_string());
    }
}

#[test]
fn mag_knuth_add_back_case() {
    // classic case that exercises the "add back" step of algorithm D
    let u = Mag::from_dec_digits(b"340282366920938463463374607431768211455"); // 2^128-1
    let v = Mag::from_dec_digits(b"18446744073709551617"); // 2^64+1
    let (q, r) = u.divrem(&v);
    assert_eq!(q.mul(&v).add(&r), u);
}

#[test]
fn mag_pow10_and_text() {
    assert_eq!(Mag::pow10(0).to_dec_string(), "1");
    assert_eq!(Mag::pow10(30).to_dec_string(), format!("1{}", "0".repeat(30)));
    assert_eq!(Mag::zero().to_dec_string(), "0");
}

// ---------- parse ----------

#[test]
fn parse_scale_rules() {
    assert_eq!(d("0.50").scale(), 2);
    assert_eq!(d("1E-8").scale(), 8);
    assert_eq!(d("1E3").scale(), -3);
    assert_eq!(d("1.5E2").scale(), -1);
    assert_eq!(d("00012").scale(), 0);
    assert_eq!(ts(&d("00012")), "12");
    assert_eq!(ts(&d(".5")), "0.5");
    assert_eq!(ts(&d("5.")), "5");
    assert_eq!(ts(&d("+1.0")), "1.0");
    assert_eq!(ts(&d("-0.0")), "0.0");
    assert_eq!(d("-0.0").signum(), 0);
}

#[test]
fn parse_errors() {
    for s in ["", ".", "abc", "1e", "1.2.3", " 1", "1 ", "--1", "1E+", "E5"] {
        assert_eq!(Decimal::parse(s).unwrap_err(), DecimalError::Parse, "{s:?}");
    }
}

// ---------- add / subtract / multiply ----------

#[test]
fn add_subtract_scales() {
    assert_eq!(ts(&d("0.1").add(&d("0.20"))), "0.30");
    assert_eq!(ts(&d("1").subtract(&d("1.00"))), "0.00");
    assert_eq!(ts(&d("-5").add(&d("3"))), "-2");
    assert_eq!(ts(&d("2").subtract(&d("5"))), "-3");
    assert_eq!(ts(&d("1E+2").add(&d("1"))), "101");
    assert_eq!(ts(&d("0.001").subtract(&d("0.001"))), "0.000");
}

#[test]
fn multiply_scale_is_sum_and_exact() {
    // 333.33 * 0.5 = 166.665, scale 2 + 1
    let p = d("333.33").multiply(&d("0.5"));
    assert_eq!(ts(&p), "166.665");
    assert_eq!(p.scale(), 3);
    // engine path: base in scale 8, no rounding in multiply, then setScale(8)
    let p = d("333.33000000").multiply(&d("0.5"));
    assert_eq!(ts(&p), "166.665000000");
    assert_eq!(ts(&p.set_scale(8, HalfEven)), "166.66500000");
    assert_eq!(ts(&p.set_scale(2, HalfEven)), "166.66");
    assert_eq!(ts(&p.set_scale(2, HalfUp)), "166.67");
    assert_eq!(ts(&d("-2").multiply(&d("3.0"))), "-6.0");
    assert_eq!(ts(&d("0").multiply(&d("-3.0"))), "0.0");
}

#[test]
fn multiply_with_34_digit_rates() {
    let rate = d("0.01867380622521988789135487");
    let base = d("987654.32");
    let p = rate.multiply(&base);
    assert_eq!(p.scale(), 28);
    assert_eq!(p.divide_scale(&base, 26, HalfEven).unwrap().to_plain_string(), rate.to_plain_string());
    let r = d("1.6839379378389463610262954").multiply(&d("100"));
    assert_eq!(ts(&r), "168.3937937838946361026295400");
    // products beyond 34 digits stay exact
    let big = d("99999999999999.99999999").multiply(&d("99999999999999.99999999"));
    assert_eq!(big.scale(), 16);
    let expect = d("1E+28").subtract(&d("2000000")).add(&d("0.0000000000000001"));
    assert_eq!(big.compare_to(&expect), Ordering::Equal);
}

// ---------- rounding ----------

#[test]
fn half_even_ties() {
    assert_eq!(ts(&d("0.125").set_scale(2, HalfEven)), "0.12");
    assert_eq!(ts(&d("0.135").set_scale(2, HalfEven)), "0.14");
    assert_eq!(ts(&d("0.005").set_scale(2, HalfEven)), "0.00");
    assert_eq!(ts(&d("0.015").set_scale(2, HalfEven)), "0.02");
    assert_eq!(ts(&d("-0.125").set_scale(2, HalfEven)), "-0.12");
    assert_eq!(ts(&d("2.005").set_scale(2, HalfEven)), "2.00");
    assert_eq!(ts(&d("0.1250001").set_scale(2, HalfEven)), "0.13");
    assert_eq!(ts(&d("0.1249999").set_scale(2, HalfEven)), "0.12");
}

#[test]
fn rounding_modes() {
    assert_eq!(ts(&d("0.125").set_scale(2, HalfUp)), "0.13");
    assert_eq!(ts(&d("-0.125").set_scale(2, HalfUp)), "-0.13");
    assert_eq!(ts(&d("0.125").set_scale(2, HalfDown)), "0.12");
    assert_eq!(ts(&d("0.129").set_scale(2, Down)), "0.12");
    assert_eq!(ts(&d("-0.129").set_scale(2, Down)), "-0.12");
    assert_eq!(ts(&d("0.121").set_scale(2, Up)), "0.13");
    assert_eq!(ts(&d("-0.121").set_scale(2, Up)), "-0.13");
    assert_eq!(ts(&d("0.121").set_scale(2, Ceiling)), "0.13");
    assert_eq!(ts(&d("-0.129").set_scale(2, Ceiling)), "-0.12");
    assert_eq!(ts(&d("0.129").set_scale(2, Floor)), "0.12");
    assert_eq!(ts(&d("-0.121").set_scale(2, Floor)), "-0.13");
    // exact values are never changed by any mode
    for m in [Up, Down, Ceiling, Floor, HalfUp, HalfDown, HalfEven] {
        assert_eq!(ts(&d("0.120").set_scale(2, m)), "0.12");
    }
}

#[test]
fn set_scale_up_and_negative() {
    assert_eq!(ts(&d("1.5").set_scale(8, HalfEven)), "1.50000000");
    assert_eq!(ts(&d("0").set_scale(8, HalfEven)), "0E-8");
    assert_eq!(ts(&d("1234").set_scale(-2, HalfEven)), "1.2E+3");
    assert_eq!(ts(&d("1250").set_scale(-2, HalfEven)), "1.2E+3");
    assert_eq!(ts(&d("1350").set_scale(-2, HalfEven)), "1.4E+3");
    // rounding that turns into zero keeps the target scale and no sign
    let z = d("-0.004").set_scale(2, HalfEven);
    assert_eq!(ts(&z), "0.00");
    assert_eq!(z.signum(), 0);
}

// ---------- divide ----------

#[test]
fn divide_decimal128() {
    assert_eq!(ts(&d("1").divide(&d("3")).unwrap()), "0.3333333333333333333333333333333333");
    assert_eq!(ts(&d("2").divide(&d("3")).unwrap()), "0.6666666666666666666666666666666667");
    assert_eq!(ts(&d("-1").divide(&d("3")).unwrap()), "-0.3333333333333333333333333333333333");
    assert_eq!(ts(&d("1").divide(&d("4")).unwrap()), "0.25");
    assert_eq!(ts(&d("1").divide(&d("8")).unwrap()), "0.125");
    assert_eq!(ts(&d("6").divide(&d("2")).unwrap()), "3");
    assert_eq!(ts(&d("100").divide(&d("100")).unwrap()), "1");
    assert_eq!(ts(&d("10").divide(&d("4")).unwrap()), "2.5");
    // preferred scale = dividend scale - divisor scale
    assert_eq!(ts(&d("1.00").divide(&d("1")).unwrap()), "1.00");
    assert_eq!(ts(&d("1.00").divide(&d("2")).unwrap()), "0.50");
    assert_eq!(ts(&d("200.00000000").divide(&d("100")).unwrap()), "2.00000000");
    assert_eq!(ts(&d("0.3").divide(&d("0.7")).unwrap()), "0.4285714285714285714285714285714286");
    // zero dividend: zero at the preferred scale
    assert_eq!(ts(&d("0").divide(&d("5")).unwrap()), "0");
    assert_eq!(ts(&d("0.00").divide(&d("3")).unwrap()), "0.00");
    // big magnitude: 34 significant digits
    assert_eq!(d("1234567890123456789012345678").divide(&d("7")).unwrap().precision(), 34);
}

#[test]
fn divide_errors() {
    assert_eq!(d("1").divide(&d("0")).unwrap_err(), DecimalError::DivisionByZero);
    assert_eq!(d("0").divide(&d("0.00")).unwrap_err(), DecimalError::DivisionByZero);
    assert_eq!(d("1").divide_scale(&d("0"), 8, HalfEven).unwrap_err(), DecimalError::DivisionByZero);
}

#[test]
fn divide_with_scale() {
    assert_eq!(ts(&d("1").divide_scale(&d("3"), 8, HalfEven).unwrap()), "0.33333333");
    assert_eq!(ts(&d("2").divide_scale(&d("3"), 8, HalfEven).unwrap()), "0.66666667");
    assert_eq!(ts(&d("5").divide_scale(&d("100"), 8, HalfEven).unwrap()), "0.05000000");
    assert_eq!(ts(&d("12.5").divide_scale(&d("100"), 8, HalfEven).unwrap()), "0.12500000");
    assert_eq!(ts(&d("0.000000005").divide_scale(&d("1"), 8, HalfEven).unwrap()), "0E-8");
    assert_eq!(ts(&d("0.000000015").divide_scale(&d("1"), 8, HalfEven).unwrap()), "2E-8");
    assert_eq!(ts(&d("1").divide_scale(&d("3"), 2, Up).unwrap()), "0.34");
    assert_eq!(ts(&d("-1").divide_scale(&d("3"), 2, Floor).unwrap()), "-0.34");
    assert_eq!(ts(&d("1000").divide_scale(&d("3"), -1, HalfEven).unwrap()), "3.3E+2");
}

// ---------- strip / move point ----------

#[test]
fn strip_trailing_zeros_rules() {
    let z = d("0.00000000").strip_trailing_zeros();
    assert_eq!(ts(&z), "0");
    assert_eq!(z.scale(), 0);
    assert!(z.equals_scale(&Decimal::zero()));
    assert_eq!(d("0E+5").strip_trailing_zeros().scale(), 0);
    assert_eq!(ts(&d("0.0500").strip_trailing_zeros()), "0.05");
    assert_eq!(ts(&d("8.00").strip_trailing_zeros()), "8");
    assert_eq!(ts(&d("100").strip_trailing_zeros()), "1E+2");
    assert_eq!(d("100").strip_trailing_zeros().scale(), -2);
    assert_eq!(ts(&d("12.5000").strip_trailing_zeros()), "12.5");
}

#[test]
fn move_point() {
    // aliquot * 100 in scale 8 gives scale 6 (doc: "0.050000%")
    assert_eq!(ts(&d("0.00050000").move_point_right(2)), "0.050000");
    assert_eq!(ts(&d("0.05000000").move_point_right(2)), "5.000000");
    assert_eq!(ts(&d("0E-8").move_point_right(2)), "0.000000");
    assert_eq!(d("0E-8").move_point_right(2).scale(), 6);
    assert_eq!(ts(&d("5").move_point_right(2)), "500");
    assert_eq!(d("5").move_point_right(2).scale(), 0);
    assert_eq!(ts(&d("1.5").move_point_right(3)), "1500");
    assert_eq!(ts(&d("1.5").move_point_left(2)), "0.015");
    assert_eq!(d("1.5").move_point_left(2).scale(), 3);
    assert_eq!(ts(&d("1E+3").move_point_left(1)), "100");
    // n == 0 returns the same value and scale
    assert!(d("1E+3").move_point_right(0).equals_scale(&d("1E+3")));
    // negative n flips direction
    assert_eq!(ts(&d("1.5").move_point_left(-2)), "150");
}

// ---------- compare / equals / misc ----------

#[test]
fn compare_and_equals() {
    assert_eq!(d("2.0").compare_to(&d("2.00")), Ordering::Equal);
    assert!(!d("2.0").equals_scale(&d("2.00")));
    assert!(d("2.0").equals_scale(&d("2.0")));
    assert_eq!(d("0").compare_to(&d("0.000")), Ordering::Equal);
    assert!(!d("0").equals_scale(&d("0.0")));
    assert_eq!(d("-1").compare_to(&d("0.5")), Ordering::Less);
    assert_eq!(d("-2").compare_to(&d("-1")), Ordering::Less);
    assert_eq!(d("1E+3").compare_to(&d("999.9")), Ordering::Greater);
}

#[test]
fn max_min_negate_abs_signum_precision() {
    // equal values: Java returns `this`
    assert_eq!(ts(&d("2.0").max(&d("2.00"))), "2.0");
    assert_eq!(ts(&d("2.0").min(&d("2.00"))), "2.0");
    assert_eq!(ts(&d("1").max(&d("3"))), "3");
    assert_eq!(ts(&d("1").min(&d("3"))), "1");
    assert_eq!(ts(&d("1.50").negate()), "-1.50");
    assert_eq!(ts(&d("-1.50").abs()), "1.50");
    assert_eq!(ts(&d("0.00").negate()), "0.00");
    assert_eq!(d("-3").signum(), -1);
    assert_eq!(d("0.0").signum(), 0);
    assert_eq!(d("3").signum(), 1);
    assert_eq!(d("0").precision(), 1);
    assert_eq!(d("0.00000000").precision(), 1);
    assert_eq!(d("100").precision(), 3);
    assert_eq!(d("0.001").precision(), 1);
    assert_eq!(d("123.456").precision(), 6);
    assert_eq!(Decimal::from_i64(-7).scale(), 0);
}

// ---------- formatting ----------

#[test]
fn to_string_scientific_rule() {
    assert_eq!(ts(&d("0E-8")), "0E-8"); // doc: "R$ 0E-8"
    assert_eq!(ts(&Decimal::new(0, 8)), "0E-8");
    assert_eq!(ts(&Decimal::new(0, 7)), "0E-7");
    assert_eq!(ts(&Decimal::new(0, 6)), "0.000000");
    assert_eq!(ts(&Decimal::new(0, 2)), "0.00");
    assert_eq!(ts(&Decimal::new(0, 0)), "0");
    assert_eq!(ts(&Decimal::new(1, 8)), "1E-8");
    assert_eq!(ts(&Decimal::new(99, 8)), "9.9E-7");
    assert_eq!(ts(&Decimal::new(100, 8)), "0.00000100");
    assert_eq!(ts(&Decimal::new(1000000, 8)), "0.01000000");
    assert_eq!(ts(&Decimal::new(1, 6)), "0.000001");
    assert_eq!(ts(&Decimal::new(-1, 8)), "-1E-8");
    assert_eq!(ts(&Decimal::new(-12345, 10)), "-0.0000012345");
    assert_eq!(ts(&Decimal::new(-12345, 11)), "-1.2345E-7");
    assert_eq!(ts(&d("200.00000000")), "200.00000000");
    assert_eq!(ts(&d("166.66500000")), "166.66500000");
    assert_eq!(ts(&d("1E+3")), "1E+3");
    assert_eq!(ts(&d("1.5E+3")), "1.5E+3");
    assert_eq!(ts(&Decimal::new(0, -3)), "0E+3");
    assert_eq!(ts(&Decimal::new(123, 0)), "123");
    assert_eq!(ts(&d("123.45")), "123.45");
}

#[test]
fn to_plain_string_rules() {
    assert_eq!(d("0E-8").to_plain_string(), "0.00000000");
    assert_eq!(d("1E-8").to_plain_string(), "0.00000001");
    assert_eq!(d("9.9E-7").to_plain_string(), "0.00000099");
    assert_eq!(d("1E+3").to_plain_string(), "1000");
    assert_eq!(d("1.5E+3").to_plain_string(), "1500");
    assert_eq!(Decimal::new(0, -3).to_plain_string(), "0");
    assert_eq!(d("-0.5").to_plain_string(), "-0.5");
    assert_eq!(d("-1E-8").to_plain_string(), "-0.00000001");
    assert_eq!(d("123.4500").to_plain_string(), "123.4500");
    assert_eq!(d("0.050000").to_plain_string(), "0.050000");
}

#[test]
fn engine_style_formatters() {
    // formatarMoeda: setScale(2, HALF_EVEN).toPlainString()
    assert_eq!(d("0E-8").set_scale(2, HalfEven).to_plain_string(), "0.00");
    assert_eq!(d("166.66500000").set_scale(2, HalfEven).to_plain_string(), "166.66");
    // formatarAliquota: setScale(4), strip zeros, min scale 2
    let a = d("0.0500").set_scale(4, HalfEven).strip_trailing_zeros();
    let a = if a.scale() < 2 { a.set_scale(2, HalfEven) } else { a };
    assert_eq!(a.to_plain_string(), "0.05");
    let a = d("0.12345").set_scale(4, HalfEven).strip_trailing_zeros();
    assert_eq!(a.to_plain_string(), "0.1234");
    let a = d("8").set_scale(4, HalfEven).strip_trailing_zeros();
    let a = if a.scale() < 2 { a.set_scale(2, HalfEven) } else { a };
    assert_eq!(a.to_plain_string(), "8.00");
}
