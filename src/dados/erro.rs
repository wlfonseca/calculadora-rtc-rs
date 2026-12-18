//! Erros das rotas: `ProblemDetail` (RFC 9457) do Spring, do jeito que o Java os escreve.
//!
//! Dois formatos:
//! * Spring puro: `type` `about:blank`, `title` = frase HTTP, sem `timestamp`.
//! * Projeto (`ApiExceptionHandler`): `type` = `scheme://host/errors/<path>` (host sem porta), `title` do
//!   `ProblemType` e a propriedade extra `timestamp` (`Instant`).
//! Campos sempre na ordem `type`, `title`, `status`, `detail`, `instance`, `timestamp`.

use super::saida;
use crate::http::{Request, Response};
use crate::json::Json;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum Falha {
    Spring { status: u16, title: &'static str, detail: String },
    Projeto { status: u16, title: &'static str, path: &'static str, detail: String },
    /// 404 sem corpo nem `Content-Type` (`ResponseEntity.notFound().build()`).
    SemCorpo,
}

impl Falha {
    pub fn ausente(nome: &str) -> Falha {
        let mut d = String::from("Required parameter '");
        d.push_str(nome);
        d.push_str("' is not present.");
        Falha::Spring { status: 400, title: "Bad Request", detail: d }
    }

    /// `MethodArgumentTypeMismatchException`: o detalhe termina com um espaço, como no Java.
    pub fn tipo(nome: &str, valor: &str) -> Falha {
        let mut d = String::from("Parâmetro inválido [");
        d.push_str(nome);
        d.push_str(": ");
        d.push_str(valor);
        d.push_str("] ");
        Falha::Projeto { status: 400, title: "Tipo de argumento inválido", path: "tipo-argumento-invalido", detail: d }
    }

    /// `@Pattern` da interface OpenAPI (validação de método do Spring).
    pub fn validacao() -> Falha {
        Falha::Spring { status: 400, title: "Bad Request", detail: "Validation failure".to_string() }
    }

    pub fn sigla(sigla: &str) -> Falha {
        let mut d = String::from("Sigla DFe inválida: ");
        d.push_str(sigla);
        Falha::Projeto { status: 422, title: "Sigla DFe não reconhecida", path: "sigla-dfe-nao-reconhecida", detail: d }
    }

    pub fn ncm_nao_encontrada(ncm: &str, data: &str) -> Falha {
        let mut d = String::from("NCM de código ");
        d.push_str(ncm);
        d.push_str(" não encontrada para a data ");
        d.push_str(data);
        Falha::Projeto { status: 404, title: "NCM não encontrada", path: "ncm-nao-encontrada", detail: d }
    }

    pub fn nbs_nao_encontrada(nbs: &str, data: &str) -> Falha {
        let mut d = String::from("NBS de código ");
        d.push_str(nbs);
        d.push_str(" não encontrada para a data ");
        d.push_str(data);
        Falha::Projeto { status: 404, title: "NBS não encontrada", path: "nbs-nao-encontrada", detail: d }
    }

    /// `tipo` é `CBS e IBS`, `IS` ou a sigla de DF-e informada.
    pub fn classificacao_nao_encontrada(codigo: &str, tipo: &str, data: &str) -> Falha {
        let mut d = String::from("Classificação tributária não encontrada para código ");
        d.push_str(codigo);
        d.push_str(" e data ");
        d.push_str(data);
        d.push_str(" (");
        d.push_str(tipo);
        d.push(')');
        Falha::Projeto {
            status: 404,
            title: "Classificação tributária não encontrada",
            path: "classificacao-tributaria-nao-encontrada",
            detail: d,
        }
    }

    pub fn aliquota_nao_encontrada(tributo: i64, uf: Option<i64>, municipio: Option<i64>, data: &str) -> Falha {
        let mut d = String::from("Alíquota de referencia ou padrão não encontrada para o tributo com id ");
        d.push_str(&tributo.to_string());
        d.push_str(", UF ");
        match uf {
            Some(v) => d.push_str(&v.to_string()),
            None => d.push_str("null"),
        }
        d.push_str(", município ");
        match municipio {
            Some(v) => d.push_str(&v.to_string()),
            None => d.push_str("null"),
        }
        d.push_str(" e data ");
        d.push_str(data);
        Falha::Projeto { status: 404, title: "Alíquota não encontrada", path: "aliquota-nao-encontrada", detail: d }
    }

    /// `ValidationException` do Jakarta e qualquer outra exceção sem tratamento próprio: 500 de "erro de sistema".
    pub fn sistema(detail: &str) -> Falha {
        Falha::Projeto {
            status: 500,
            title: "Erro de sistema não previsto",
            path: "erro-de-sistema-nao-previsto",
            detail: detail.to_string(),
        }
    }

    pub fn generico_validacao(detail: &str) -> Falha {
        Falha::Projeto { status: 422, title: "Erro genérico de validação", path: "erro-generico-validacao", detail: detail.to_string() }
    }

    /// `AliquotaNegativaException` (CAL-005): 422.
    pub fn negativa(detail: &str) -> Falha {
        Falha::Projeto { status: 422, title: "Alíquota negativa", path: "aliquota-negativa", detail: detail.to_string() }
    }

    pub fn status(&self) -> u16 {
        match self {
            Falha::Spring { status, .. } | Falha::Projeto { status, .. } => *status,
            Falha::SemCorpo => 404,
        }
    }

    /// Escreve a resposta de erro para a requisição.
    pub fn render(&self, req: &Request) -> Response {
        match self {
            Falha::SemCorpo => saida::sem_corpo(404),
            Falha::Spring { status, title, detail } => {
                let corpo = problema("about:blank", title, *status, detail, req, false);
                saida::erro(*status, corpo)
            }
            Falha::Projeto { status, title, path, detail } => {
                let mut tipo = base_url(req);
                tipo.push_str("/errors/");
                tipo.push_str(path);
                let corpo = problema(&tipo, title, *status, detail, req, true);
                saida::erro(*status, corpo)
            }
        }
    }
}

/// 404 do Spring para caminho sem rota (`NoResourceFoundException`).
pub fn rota_inexistente(req: &Request) -> Response {
    let mut detalhe = String::from("No static resource ");
    // O caminho dentro do contexto: sem o `/api` inicial nem a barra.
    let p = req.raw_path.as_str();
    let dentro = p.strip_prefix("/api").unwrap_or(p);
    detalhe.push_str(dentro.trim_start_matches('/'));
    detalhe.push('.');
    Falha::Spring { status: 404, title: "Not Found", detail: detalhe }.render(req)
}

/// 405 do Spring; o servidor acrescenta `Allow`.
pub fn metodo_nao_permitido(req: &Request) -> Response {
    let mut d = String::from("Method '");
    d.push_str(req.method.as_str());
    d.push_str("' is not supported.");
    Falha::Spring { status: 405, title: "Method Not Allowed", detail: d }.render(req)
}

pub(super) fn problema(tipo: &str, title: &str, status: u16, detail: &str, req: &Request, com_timestamp: bool) -> String {
    let mut b = Json::obj()
        .put("type", Json::str(tipo))
        .put("title", Json::str(title))
        .put("status", Json::int(status as i64))
        .put("detail", Json::str(detail))
        .put("instance", Json::str(&req.raw_path));
    if com_timestamp {
        b = b.put("timestamp", Json::Str(agora_iso()));
    }
    b.build().to_string_compact()
}

/// `scheme://host`, sem porta (`ServletUriComponentsBuilder.fromCurrentRequestUri`, `getHost()`).
pub(super) fn base_url(req: &Request) -> String {
    let esquema = match req.header("x-forwarded-proto") {
        Some("https") => "https",
        _ => "http",
    };
    let host = req.header("host").unwrap_or("localhost");
    let host = if host.starts_with('[') {
        match host.find(']') {
            Some(i) => &host[..=i],
            None => host,
        }
    } else {
        match host.find(':') {
            Some(i) => &host[..i],
            None => host,
        }
    };
    let mut s = String::from(esquema);
    s.push_str("://");
    s.push_str(host);
    s
}

fn dois(out: &mut String, v: u64) {
    if v < 10 {
        out.push('0');
    }
    out.push_str(&v.to_string());
}

/// Dias desde 1970-01-01 para (ano, mês, dia) do calendário gregoriano.
pub fn civil_de_dias(dias: i64) -> (i64, u64, u64) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Data de hoje (UTC) como `AAAA-MM-DD` (`LocalDate.now()`).
pub fn hoje() -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (a, m, d) = civil_de_dias((s / 86_400) as i64);
    let mut out = String::new();
    out.push_str(&a.to_string());
    out.push('-');
    dois(&mut out, m);
    out.push('-');
    dois(&mut out, d);
    out
}

/// `Instant.now().toString()`: fração em 3, 6 ou 9 dígitos, ou ausente se zero.
pub fn agora_iso() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let s = d.as_secs();
    let ns = d.subsec_nanos() as u64;
    let (a, m, dia) = civil_de_dias((s / 86_400) as i64);
    let resto = s % 86_400;
    let mut out = String::new();
    out.push_str(&a.to_string());
    out.push('-');
    dois(&mut out, m);
    out.push('-');
    dois(&mut out, dia);
    out.push('T');
    dois(&mut out, resto / 3600);
    out.push(':');
    dois(&mut out, (resto % 3600) / 60);
    out.push(':');
    dois(&mut out, resto % 60);
    if ns != 0 {
        out.push('.');
        let (v, w) = if ns % 1_000_000 == 0 {
            (ns / 1_000_000, 3)
        } else if ns % 1000 == 0 {
            (ns / 1000, 6)
        } else {
            (ns, 9)
        };
        let t = v.to_string();
        for _ in 0..(w - t.len()) {
            out.push('0');
        }
        out.push_str(&t);
    }
    out.push('Z');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil() {
        assert_eq!(civil_de_dias(0), (1970, 1, 1));
        assert_eq!(civil_de_dias(20_805), (2026, 12, 18));
        assert_eq!(civil_de_dias(19_782), (2024, 2, 29));
    }

    #[test]
    fn instante() {
        let t = agora_iso();
        assert!(t.ends_with('Z') && t.len() >= 20 && t.as_bytes()[10] == b'T', "{t}");
    }
}
