//! Leitura e conversão de parâmetros, na ordem e com as regras do Spring MVC.
//!
//! * `String` obrigatório: ausente = 400 `Required parameter`; vazio conta como presente.
//! * `LocalDate`/`Long`/enum: vazio conta como ausente (conversão devolve nulo); valor ilegível = 400
//!   `Tipo de argumento inválido` com o texto já decodificado.

use super::erro::Falha;
use crate::http::Request;

/// Parâmetro de texto obrigatório.
pub fn texto(req: &Request, nome: &str) -> Result<String, Falha> {
    match req.query_param(nome) {
        Some(v) => Ok(v.to_string()),
        None => Err(Falha::ausente(nome)),
    }
}

/// Parâmetro de texto opcional (vazio continua sendo texto vazio).
pub fn texto_opc(req: &Request, nome: &str) -> Option<String> {
    req.query_param(nome).map(|s| s.to_string())
}

fn dias_no_mes(a: u32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (a % 4 == 0 && a % 100 != 0) || a % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}

/// `LocalDate.parse`: só `AAAA-MM-DD` (4 dígitos ASCII no ano) com dia de calendário válido.
pub fn data_valida(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |i: usize, j: usize| -> Option<u32> {
        let mut v = 0u32;
        for &c in &b[i..j] {
            if !c.is_ascii_digit() {
                return None;
            }
            v = v * 10 + (c - b'0') as u32;
        }
        Some(v)
    };
    match (num(0, 4), num(5, 7), num(8, 10)) {
        (Some(a), Some(m), Some(d)) => (1..=12).contains(&m) && d >= 1 && d <= dias_no_mes(a, m),
        _ => false,
    }
}

/// Data obrigatória.
pub fn data(req: &Request, nome: &str) -> Result<String, Falha> {
    match req.query_param(nome) {
        None | Some("") => Err(Falha::ausente(nome)),
        Some(v) if data_valida(v) => Ok(v.to_string()),
        Some(v) => Err(Falha::tipo(nome, v)),
    }
}

/// Data opcional (`required = false`): ausente ou vazia vira `None`.
pub fn data_opc(req: &Request, nome: &str) -> Result<Option<String>, Falha> {
    match req.query_param(nome) {
        None | Some("") => Ok(None),
        Some(v) if data_valida(v) => Ok(Some(v.to_string())),
        Some(v) => Err(Falha::tipo(nome, v)),
    }
}

/// `Long.valueOf` depois de `trimAllWhitespace` (sinal opcional e só dígitos).
fn parse_long(v: &str) -> Option<i64> {
    let limpo: String = v.chars().filter(|c| !c.is_whitespace()).collect();
    let t = limpo.strip_prefix('+').unwrap_or(&limpo);
    let digitos = t.strip_prefix('-').unwrap_or(t);
    if digitos.is_empty() || !digitos.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if limpo.starts_with("+-") || limpo.starts_with("++") {
        return None;
    }
    t.parse::<i64>().ok()
}

/// `Long` obrigatório de query.
pub fn longo(req: &Request, nome: &str) -> Result<i64, Falha> {
    match req.query_param(nome) {
        None | Some("") => Err(Falha::ausente(nome)),
        Some(v) => parse_long(v).ok_or_else(|| Falha::tipo(nome, v)),
    }
}

/// `Long` opcional de query.
pub fn longo_opc(req: &Request, nome: &str) -> Result<Option<i64>, Falha> {
    match req.query_param(nome) {
        None | Some("") => Ok(None),
        Some(v) => parse_long(v).map(Some).ok_or_else(|| Falha::tipo(nome, v)),
    }
}

/// `Long` de variável de caminho.
pub fn longo_caminho(req: &Request, nome: &str) -> Result<i64, Falha> {
    let v = req.param(nome).unwrap_or("");
    parse_long(v).ok_or_else(|| Falha::tipo(nome, v))
}

/// Variável de caminho de texto.
pub fn caminho(req: &Request, nome: &str) -> String {
    req.param(nome).unwrap_or("").to_string()
}

/// `@Pattern(regexp = "^\\d{n}$")`.
pub fn so_digitos_de(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|c| c.is_ascii_digit())
}

/// `\d+` (`String.matches`).
pub fn so_digitos(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// `data >= 2027-01-01` (as datas são ISO, a ordem lexicográfica é a cronológica).
pub fn dados_simulados(data: &str) -> bool {
    data >= "2027-01-01"
}

/// `SiglasDFeEnum.normalizarSigla`: maiúsculas e sem espaço, hífen nem sublinhado.
pub fn normalizar_sigla(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_uppercase().chars() {
        if matches!(c, ' ' | '\t' | '\n' | '\u{0b}' | '\u{0c}' | '\r' | '-' | '_') {
            continue;
        }
        out.push(c);
    }
    out
}

const SIGLAS: [&str; 18] = [
    "NFEABI", "NFE", "NFCE", "CTE", "CTEOS", "CTESIMPLIFICADO", "BPE", "BPETA", "BPETM", "NF3E", "NFSE", "NFSEVIA", "NFCOM",
    "DERE", "DIR", "DUIMP", "NFAG", "NFGAS",
];

/// `SiglasDFeEnum.getPorSiglaNormalizada`: devolve o nome do item ou 422.
pub fn sigla_dfe(s: &str) -> Result<String, Falha> {
    let n = normalizar_sigla(s);
    if SIGLAS.contains(&n.as_str()) {
        Ok(n)
    } else {
        Err(Falha::sigla(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datas() {
        assert!(data_valida("2026-12-18"));
        assert!(data_valida("2024-02-29"));
        assert!(!data_valida("2025-02-29"));
        assert!(!data_valida("2026-99-99"));
        assert!(!data_valida("2027-1-1"));
        assert!(!data_valida("01/01/2027"));
        assert!(!data_valida("2027-06-01T00:00:00"));
        assert!(!data_valida("２０２７-01-01"));
    }

    #[test]
    fn longos() {
        assert_eq!(parse_long("12"), Some(12));
        assert_eq!(parse_long("+5"), Some(5));
        assert_eq!(parse_long("-5"), Some(-5));
        assert_eq!(parse_long("x"), None);
        assert_eq!(parse_long("1.5"), None);
        assert_eq!(parse_long("+-5"), None);
    }

    #[test]
    fn siglas() {
        assert_eq!(normalizar_sigla("nf-e"), "NFE");
        assert_eq!(sigla_dfe("NFe").unwrap(), "NFE");
        assert_eq!(sigla_dfe("CT-e Simplificado").unwrap(), "CTESIMPLIFICADO");
        assert!(sigla_dfe("XXX").is_err());
        assert!(sigla_dfe("").is_err());
    }
}
