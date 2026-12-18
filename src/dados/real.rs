//! `REAL` do SQLite como `BigDecimal` do Java, sem ponto flutuante.
//!
//! As consultas trazem a coluna como `CAST(col AS TEXT)`: o SQLite escreve o `double` com 15 dígitos
//! significativos (`%!.15g`). Tirando os zeros finais sobra a representação decimal mais curta que
//! faz ida e volta (qualquer decimal mais curto que identifica o `double` coincide com o arredondamento
//! a 15 dígitos). O Java chama `BigDecimal.valueOf(double)` = `new BigDecimal(Double.toString(d))`:
//! este módulo reescreve o texto como o `Double.toString` (forma plana de 10^-3 a 10^7, com ao menos uma
//! casa; fora disso notação científica `d.dddE±n`) e entrega a `Decimal::parse`.
//! Limite conhecido: um `double` que precise de 16 ou 17 dígitos sairia arredondado (os dados atuais
//! têm no máximo 4 dígitos; `scripts/` e o teste de paridade conferem a base de referência).

use crate::decimal::Decimal;

/// Texto do SQLite (`0.9`, `60.0`, `1.0e-05`, `-3.5`) para `BigDecimal.valueOf(double)`.
pub fn de_texto_sqlite(s: &str) -> Option<Decimal> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut digitos: Vec<u8> = Vec::new();
    let mut frac: i64 = 0;
    let mut ponto = false;
    while i < b.len() {
        match b[i] {
            b'0'..=b'9' => {
                digitos.push(b[i]);
                if ponto {
                    frac += 1;
                }
            }
            b'.' if !ponto => ponto = true,
            _ => break,
        }
        i += 1;
    }
    let mut exp: i64 = 0;
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        let mut eneg = false;
        if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
            eneg = b[i] == b'-';
            i += 1;
        }
        let mut any = false;
        while i < b.len() && b[i].is_ascii_digit() {
            exp = exp * 10 + (b[i] - b'0') as i64;
            any = true;
            i += 1;
        }
        if !any {
            return None;
        }
        if eneg {
            exp = -exp;
        }
    }
    if i != b.len() || digitos.is_empty() {
        return None;
    }
    // valor = digitos × 10^e
    let mut e = exp - frac;
    while digitos.first() == Some(&b'0') {
        digitos.remove(0);
    }
    while digitos.last() == Some(&b'0') {
        digitos.pop();
        e += 1;
    }
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if digitos.is_empty() {
        out.push_str("0.0");
        return Decimal::parse(&out).ok();
    }
    let n = digitos.len() as i64;
    let sci = e + n - 1; // expoente do primeiro dígito
    let d: &str = std::str::from_utf8(&digitos).ok()?;
    if (-3..7).contains(&sci) {
        if sci >= 0 {
            let inteira = (sci + 1) as usize;
            if digitos.len() <= inteira {
                out.push_str(d);
                for _ in 0..(inteira - digitos.len()) {
                    out.push('0');
                }
                out.push_str(".0");
            } else {
                out.push_str(&d[..inteira]);
                out.push('.');
                out.push_str(&d[inteira..]);
            }
        } else {
            out.push_str("0.");
            for _ in 0..(-sci - 1) {
                out.push('0');
            }
            out.push_str(d);
        }
    } else {
        out.push_str(&d[..1]);
        out.push('.');
        if digitos.len() > 1 {
            out.push_str(&d[1..]);
        } else {
            out.push('0');
        }
        out.push('E');
        out.push_str(&sci.to_string());
    }
    Decimal::parse(&out).ok()
}

#[cfg(test)]
mod tests {
    use super::de_texto_sqlite;

    fn t(s: &str) -> String {
        de_texto_sqlite(s).unwrap().to_string()
    }

    #[test]
    fn como_double_to_string() {
        assert_eq!(t("0.9"), "0.9");
        assert_eq!(t("60.0"), "60.0");
        assert_eq!(t("0.0"), "0.0");
        assert_eq!(t("100.0"), "100.0");
        assert_eq!(t("8.4"), "8.4");
        assert_eq!(t("3.285"), "3.285");
        assert_eq!(t("0.365"), "0.365");
        assert_eq!(t("-2.50"), "-2.5");
        assert_eq!(t("1234567.0"), "1234567.0");
    }

    #[test]
    fn notacao_cientifica_do_java() {
        // Double.toString(1.0E-5) = "1.0E-5" -> BigDecimal 0.000010
        assert_eq!(t("1.0e-05"), "0.000010");
        // Double.toString(1.0E7) = "1.0E7" -> BigDecimal 1.0E+7
        assert_eq!(t("10000000.0"), "1.0E+7");
        assert_eq!(t("0.001"), "0.001");
    }

    #[test]
    fn invalidos() {
        assert!(de_texto_sqlite("").is_none());
        assert!(de_texto_sqlite("abc").is_none());
        assert!(de_texto_sqlite("1e").is_none());
    }
}
