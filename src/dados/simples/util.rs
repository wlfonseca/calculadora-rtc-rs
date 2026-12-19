//! Pequenas funções com a semântica de `String`/`Integer` do Java.

/// Caracteres que `Character.isWhitespace` aceita (não inclui os espaços sem quebra U+00A0, U+2007 e U+202F).
pub fn ws_java(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | '\u{1c}'..='\u{1f}' | ' ' | '\u{1680}' | '\u{2000}'..='\u{2006}' | '\u{2008}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{205f}' | '\u{3000}')
}

/// `String.isBlank()`.
pub fn branco(s: &str) -> bool {
    s.chars().all(ws_java)
}

/// `String.trim()`: remove tudo o que for menor ou igual a U+0020.
pub fn trim_java(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// `valor != null && !valor.isBlank()`.
pub fn informado(v: &Option<String>) -> bool {
    matches!(v, Some(s) if !branco(s))
}

/// `Integer.valueOf(valor.trim())`, ou `None` se vazio/branco ou inválido.
pub fn inteiro(v: &Option<String>) -> Option<i64> {
    match v {
        Some(s) if !branco(s) => trim_java(s).parse::<i32>().ok().map(i64::from),
        _ => None,
    }
}

/// `\d{1,int_max}(\.\d{1,frac_max})?` (dígitos ASCII).
pub fn formato_decimal(s: &str, int_max: usize, frac_max: usize) -> bool {
    let (i, f) = match s.find('.') {
        Some(p) => (&s[..p], Some(&s[p + 1..])),
        None => (s, None),
    };
    let ok = |x: &str, max: usize| !x.is_empty() && x.len() <= max && x.bytes().all(|c| c.is_ascii_digit());
    ok(i, int_max) && f.map_or(true, |x| ok(x, frac_max))
}
