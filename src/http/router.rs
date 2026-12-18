//! Tabela de rotas: método + padrão com segmentos literais e variáveis `{nome}`.
//!
//! Precedência (parecida com a do Spring): entre os padrões que casam, vence o de menos
//! variáveis; empatando, o que tem literal na primeira posição em que diferem.
//! Variável não casa segmento vazio.

use super::request::{Method, Request};
use super::response::Response;

/// Handler: função simples; o estado compartilhado vem por referência (o servidor guarda um `Arc`).
pub type Handler<S> = fn(&S, &Request) -> Response;

enum Seg {
    Lit(String),
    Var(String),
}

struct Route<S> {
    method: Method,
    segs: Vec<Seg>,
    handler: Handler<S>,
}

pub struct Router<S> {
    routes: Vec<Route<S>>,
    pub(crate) not_found: Option<Handler<S>>,
    pub(crate) not_allowed: Option<Handler<S>>,
}

pub enum Resolved<S> {
    Found(Handler<S>, Vec<(String, String)>),
    NotFound,
    /// Valor do cabeçalho `Allow`.
    NotAllowed(String),
}

impl<S> Default for Router<S> {
    fn default() -> Self {
        Router::new()
    }
}

impl<S> Router<S> {
    pub fn new() -> Router<S> {
        Router { routes: Vec::new(), not_found: None, not_allowed: None }
    }

    /// Registra uma rota. Erro de programação (padrão inválido ou duplicado) derruba na partida.
    pub fn route(mut self, method: Method, pattern: &str, handler: Handler<S>) -> Router<S> {
        assert!(pattern.starts_with('/'), "padrão deve começar com /");
        let mut segs = Vec::new();
        let rest = &pattern[1..];
        if !rest.is_empty() {
            for s in rest.split('/') {
                if s.starts_with('{') && s.ends_with('}') && s.len() > 2 {
                    segs.push(Seg::Var(s[1..s.len() - 1].to_string()));
                } else {
                    assert!(!s.is_empty() && !s.contains(['{', '}']), "segmento inválido");
                    segs.push(Seg::Lit(s.to_string()));
                }
            }
        }
        for r in &self.routes {
            if r.method == method && same_shape(&r.segs, &segs) {
                panic!("rota duplicada: {pattern}");
            }
        }
        self.routes.push(Route { method, segs, handler });
        self
    }

    /// Corpo da resposta 404 (o status é sempre o que o handler devolver).
    pub fn on_not_found(mut self, h: Handler<S>) -> Router<S> {
        self.not_found = Some(h);
        self
    }

    /// Corpo da resposta 405; o servidor acrescenta `Allow`.
    pub fn on_method_not_allowed(mut self, h: Handler<S>) -> Router<S> {
        self.not_allowed = Some(h);
        self
    }

    /// Atende a requisição: resolve a rota, grava as variáveis de caminho e chama o handler
    /// (ou o de 404/405; no 405 acrescenta `Allow`). O servidor e os testes usam o mesmo caminho.
    pub fn dispatch(&self, state: &S, req: &mut Request) -> Response {
        match self.resolve(req.method, &req.segments) {
            Resolved::Found(h, params) => {
                req.params = params;
                h(state, req)
            }
            Resolved::NotFound => match self.not_found {
                Some(h) => h(state, req),
                None => Response::new(404),
            },
            Resolved::NotAllowed(allow) => {
                let r = match self.not_allowed {
                    Some(h) => h(state, req),
                    None => Response::new(405),
                };
                // Um handler que já escreveu o `Allow` (o Simples usa o texto exato do Spring) não é sobrescrito.
                if r.headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("allow")) {
                    r
                } else {
                    r.header("Allow", &allow)
                }
            }
        }
    }

    /// HEAD usa as rotas de GET.
    pub fn resolve(&self, method: Method, segments: &[String]) -> Resolved<S> {
        let want = if method == Method::Head { Method::Get } else { method };
        let mut best: Option<(&Route<S>, usize)> = None;
        let mut allowed = [false; 7];
        let mut any = false;
        for r in &self.routes {
            if !matches(&r.segs, segments) {
                continue;
            }
            any = true;
            allowed[r.method as usize] = true;
            if r.method != want {
                continue;
            }
            let nvars = r.segs.iter().filter(|s| matches!(s, Seg::Var(_))).count();
            let better = match best {
                None => true,
                Some((b, bv)) => nvars < bv || (nvars == bv && more_literal(&r.segs, &b.segs)),
            };
            if better {
                best = Some((r, nvars));
            }
        }
        if let Some((r, _)) = best {
            let mut params = Vec::new();
            for (s, v) in r.segs.iter().zip(segments) {
                if let Seg::Var(n) = s {
                    params.push((n.clone(), v.clone()));
                }
            }
            return Resolved::Found(r.handler, params);
        }
        if !any {
            return Resolved::NotFound;
        }
        let mut allow = String::new();
        for m in [Method::Get, Method::Head, Method::Post, Method::Put, Method::Delete, Method::Patch, Method::Options] {
            let on = allowed[m as usize] || (m == Method::Head && allowed[Method::Get as usize]);
            if on {
                if !allow.is_empty() {
                    allow.push_str(", ");
                }
                allow.push_str(m.as_str());
            }
        }
        Resolved::NotAllowed(allow)
    }
}

fn matches(segs: &[Seg], path: &[String]) -> bool {
    segs.len() == path.len()
        && segs.iter().zip(path).all(|(s, p)| match s {
            Seg::Lit(l) => l == p,
            Seg::Var(_) => !p.is_empty(),
        })
}

fn same_shape(a: &[Seg], b: &[Seg]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| match (x, y) {
            (Seg::Lit(p), Seg::Lit(q)) => p == q,
            (Seg::Var(_), Seg::Var(_)) => true,
            _ => false,
        })
}

/// `a` tem literal onde `b` tem variável, na primeira posição em que diferem.
fn more_literal(a: &[Seg], b: &[Seg]) -> bool {
    for (x, y) in a.iter().zip(b) {
        match (x, y) {
            (Seg::Lit(_), Seg::Var(_)) => return true,
            (Seg::Var(_), Seg::Lit(_)) => return false,
            _ => {}
        }
    }
    false
}
