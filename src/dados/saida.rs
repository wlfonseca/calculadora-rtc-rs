//! Respostas HTTP com os cabeçalhos que o serviço Java emite (Spring Security + `Cache-Control` do controlador).

use crate::http::Response;
use crate::json::Json;

const SEM_CACHE: &str = "no-cache, no-store, max-age=0, must-revalidate";
const VARY_JSON: &str = "origin,access-control-request-method,access-control-request-headers,accept-encoding";
const VARY_ERRO: &str = "Origin, Access-Control-Request-Method, Access-Control-Request-Headers";

/// Qual `Cache-Control` a rota escreve.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cache {
    /// Sem `Cache-Control` próprio: o Spring Security escreve `no-cache, no-store...`, `pragma` e `expires`.
    Padrao,
    /// `CacheControl.maxAge(1h).cachePublic()`: `max-age=3600, public`.
    UmaHora,
    /// Literal do controlador: `public, max-age=3600` (rotas 16 e 17).
    UmaHoraManual,
}

/// Resultado de uma rota que deu certo.
pub struct Saida {
    pub json: Json,
    pub cache: Cache,
    /// `x-warning-dados-simulados: 1`.
    pub aviso: bool,
}

impl Saida {
    pub fn novo(json: Json, cache: Cache) -> Saida {
        Saida { json, cache, aviso: false }
    }

    pub fn com_aviso(mut self, aviso: bool) -> Saida {
        self.aviso = aviso;
        self
    }

    pub fn render(&self) -> Response {
        let mut r = Response::new(200).header("content-type", "application/json");
        match self.cache {
            Cache::Padrao => {
                r = r.header("cache-control", SEM_CACHE).header("expires", "0").header("pragma", "no-cache");
            }
            Cache::UmaHora => r = r.header("cache-control", "max-age=3600, public"),
            Cache::UmaHoraManual => r = r.header("cache-control", "public, max-age=3600"),
        }
        r = r.header("vary", VARY_JSON);
        if self.aviso {
            r = r.header("x-warning-dados-simulados", "1");
        }
        r = seguranca(r);
        r.body(self.json.to_string_compact().into_bytes())
    }
}

fn seguranca(r: Response) -> Response {
    r.header("x-content-type-options", "nosniff").header("x-frame-options", "SAMEORIGIN").header("x-xss-protection", "0")
}

/// Erro com corpo `application/problem+json`.
pub fn erro(status: u16, corpo: String) -> Response {
    let r = Response::new(status)
        .header("content-type", "application/problem+json")
        .header("cache-control", SEM_CACHE)
        .header("expires", "0")
        .header("pragma", "no-cache")
        .header("vary", VARY_ERRO);
    seguranca(r).body(corpo.into_bytes())
}

/// Resposta sem corpo e sem `Content-Type`.
pub fn sem_corpo(status: u16) -> Response {
    let r = Response::new(status)
        .header("cache-control", SEM_CACHE)
        .header("expires", "0")
        .header("pragma", "no-cache")
        .header("vary", VARY_ERRO);
    seguranca(r)
}
