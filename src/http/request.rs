//! Requisição já decodificada: método, segmentos de caminho, query, cabeçalhos e corpo.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method {
    Get,
    Head,
    Post,
    Put,
    Delete,
    Patch,
    Options,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Head => "HEAD",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
            Method::Patch => "PATCH",
            Method::Options => "OPTIONS",
        }
    }

    pub fn parse(s: &[u8]) -> Option<Method> {
        Some(match s {
            b"GET" => Method::Get,
            b"HEAD" => Method::Head,
            b"POST" => Method::Post,
            b"PUT" => Method::Put,
            b"DELETE" => Method::Delete,
            b"PATCH" => Method::Patch,
            b"OPTIONS" => Method::Options,
            _ => return None,
        })
    }
}

pub struct Request {
    pub method: Method,
    /// 0 para HTTP/1.0, 1 para HTTP/1.1.
    pub version_minor: u8,
    /// Alvo como veio na linha de requisição (ainda codificado).
    pub raw_target: String,
    /// Parte do alvo antes de `?` (ainda codificada).
    pub raw_path: String,
    /// Caminho decodificado por segmento. `%2F` fica dentro do segmento, não separa.
    /// `.` e `..` não são normalizados: são segmentos literais.
    pub segments: Vec<String>,
    /// Query decodificada (percent-decoding, `+` vira espaço), na ordem de chegada.
    pub query: Vec<(String, String)>,
    /// Nomes em minúsculas, na ordem de chegada.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Variáveis `{nome}` da rota que casou.
    pub params: Vec<(String, String)>,
}

impl Request {
    /// Monta uma requisição a partir do alvo (`/a/b?x=1`). Devolve `None` se o alvo for inválido
    /// (não começa com `/`, `%` malformado, UTF-8 inválido, byte nulo).
    pub fn new(method: Method, target: &str) -> Option<Request> {
        if !target.starts_with('/') {
            return None;
        }
        let (raw_path, raw_query) = match target.find('?') {
            Some(i) => (&target[..i], Some(&target[i + 1..])),
            None => (target, None),
        };
        let mut segments = Vec::new();
        let rest = &raw_path[1..];
        if !rest.is_empty() {
            for s in rest.split('/') {
                segments.push(decode(s, false)?);
            }
            if segments.last().is_some_and(|s| s.is_empty()) {
                segments.pop(); // barra final não conta
            }
        }
        let mut query = Vec::new();
        if let Some(q) = raw_query {
            for pair in q.split('&') {
                if pair.is_empty() {
                    continue;
                }
                let (k, v) = match pair.find('=') {
                    Some(i) => (&pair[..i], &pair[i + 1..]),
                    None => (pair, ""),
                };
                query.push((decode(k, true)?, decode(v, true)?));
            }
        }
        Some(Request {
            method,
            version_minor: 1,
            raw_target: target.to_string(),
            raw_path: raw_path.to_string(),
            segments,
            query,
            headers: Vec::new(),
            body: Vec::new(),
            params: Vec::new(),
        })
    }

    pub fn with_header(mut self, name: &str, value: &str) -> Request {
        self.headers.push((name.to_ascii_lowercase(), value.to_string()));
        self
    }

    pub fn with_body(mut self, body: Vec<u8>) -> Request {
        self.body = body;
        self
    }

    /// Primeiro valor do cabeçalho (nome sem diferenciar maiúsculas).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// Primeiro valor do parâmetro de query com esse nome.
    pub fn query_param(&self, name: &str) -> Option<&str> {
        self.query.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// Variável de caminho da rota que casou.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Percent-decoding estrito: `%` mal formado, UTF-8 inválido e `%00` devolvem `None`.
fn decode(s: &str, plus: bool) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => {
                let v = hex(*b.get(i + 1)?)? << 4 | hex(*b.get(i + 2)?)?;
                if v == 0 {
                    return None;
                }
                out.push(v);
                i += 3;
            }
            b'+' if plus => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}
