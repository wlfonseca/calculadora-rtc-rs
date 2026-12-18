//! Motor do Simples Nacional: `POST /observabilidade/simples-nacional` (clássico) e `.../nao-assistido`, mais as rotas de
//! apoio (`erros`, `atividades`, `versao`). Especificação: `docs/regras-simples-nacional.md`. O Java é o padrão:
//! divergência numérica ou de texto é defeito do port.

mod atividades;
mod calculo;
mod cod;
mod entrada;
mod escolha;
mod processo;
mod repo;
mod servico;
mod util;

use super::erro::{agora_iso, base_url, Falha};
use super::regular::entrada::R;
use super::regular::leitura;
use super::saida::{self as base_saida, Cache, Saida};
use super::{db, Dados};
use crate::http::{Method, Request, Response, Router};
use crate::json::Json;
use entrada::OpIn;
use servico::Fim;

const API: &str = "/api/calculadora";
const OBS: &str = "/api/calculadora/observabilidade/simples-nacional";

const ASSIN_CLASSICO: &str = "public org.springframework.http.ResponseEntity<br.gov.serpro.rtc.api.simplesnacional.model.output.ObservabilidadeSimplesDomain> br.gov.serpro.rtc.api.simplesnacional.controller.SimplesNacionalController.calcularTributosSimplesNacional(br.gov.serpro.rtc.api.simplesnacional.model.input.OperacaoSimplesInput)";
const ASSIN_NA: &str = "public org.springframework.http.ResponseEntity<br.gov.serpro.rtc.api.simplesnacional.model.output.ObservabilidadeSimplesDomain> br.gov.serpro.rtc.api.simplesnacional.controller.SimplesNacionalController.calcularTributosSimplesNacionalNaoAssistido(br.gov.serpro.rtc.api.simplesnacional.model.input.OperacaoSimplesNaoAssistidaInput)";

const CSS_TOMCAT: &str = "<style type=\"text/css\">body {font-family:Tahoma,Arial,sans-serif;} h1, h2, h3, b {color:white;background-color:#525D76;} h1 {font-size:22px;} h2 {font-size:16px;} h3 {font-size:14px;} p {font-size:12px;} a {color:black;} .line {height:1px;background-color:#525D76;border:none;}</style>";

/// Página de erro do Tomcat (antes do Spring).
fn tomcat(status: u16, nome: &str) -> Response {
    let corpo = ["<!doctype html><html lang=\"en\"><head><title>HTTP Status ", &status.to_string(), " – ", nome, "</title>", CSS_TOMCAT, "</head><body><h1>HTTP Status ", &status.to_string(), " – ", nome, "</h1></body></html>"].concat();
    Response::new(status).header("content-type", "text/html;charset=utf-8").header("content-language", "en").body(corpo.into_bytes())
}

/// `404` do Spring (`NoResourceFoundException`): o caminho dentro do contexto, sem `/api` nem barras nas pontas.
fn spring_404(r: &Request) -> Response {
    let p = r.raw_path.as_str();
    let dentro = p.strip_prefix("/api").unwrap_or(p).trim_matches('/');
    Falha::Spring { status: 404, title: "Not Found", detail: ["No static resource ", dentro, "."].concat() }.render(r)
}

/// O que acontece antes do roteamento do Spring: `%2F` no caminho (Tomcat) e barra final (404).
fn pre(r: &Request) -> Option<Response> {
    let p = r.raw_path.as_str();
    if p.contains("%2F") || p.contains("%2f") {
        return Some(tomcat(400, "Bad Request"));
    }
    if p.len() > 1 && p.ends_with('/') {
        return Some(spring_404(r));
    }
    None
}

/// `ProblemDetail` do projeto (`ApiExceptionHandler`): `type` em `/errors/<slug>`, `timestamp` e `errors` opcional.
fn problema(r: &Request, status: u16, slug: &str, title: &str, detail: &str, errors: Option<Json>) -> Response {
    let tipo = [&base_url(r), "/errors/", slug].concat();
    let corpo = Json::obj()
        .put("type", Json::str(&tipo))
        .put("title", Json::str(title))
        .put("status", Json::int(status as i64))
        .put("detail", Json::str(detail))
        .put("instance", Json::str(&r.raw_path))
        .put("timestamp", Json::Str(agora_iso()))
        .opt("errors", errors)
        .build();
    base_saida::erro(status, corpo.to_string_compact())
}

/// 422 `ErrosCalculoException`.
fn erros_422(r: &Request, erros: &[processo::ErroDet]) -> Response {
    let base = base_url(r);
    let lista: Vec<Json> = erros.iter().map(|e| servico::erro_json(&base, e)).collect();
    let detalhe = ["O cálculo contém ", &erros.len().to_string(), " erro(s)."].concat();
    let corpo = Json::obj()
        .put("type", Json::str("about:blank"))
        .put("title", Json::str("Erros no processamento do cálculo do Simples Nacional"))
        .put("status", Json::int(422))
        .put("detail", Json::str(&detalhe))
        .put("instance", Json::str(&r.raw_path))
        .put("timestamp", Json::Str(agora_iso()))
        .put("errors", Json::Arr(lista))
        .build();
    base_saida::erro(422, corpo.to_string_compact())
}

/// Spring: só `application/json` (com ou sem parâmetros) é aceito; o resto é 415 `about:blank`.
fn tipo_nao_suportado(r: &Request) -> Option<Response> {
    let ct = r.header("content-type");
    let ok = ct.is_some_and(|c| c.split(';').next().is_some_and(|m| m.trim().eq_ignore_ascii_case("application/json")));
    if ok {
        return None;
    }
    let detalhe = ["Content-Type '", ct.unwrap_or("null"), "' is not supported."].concat();
    Some(Falha::Spring { status: 415, title: "Unsupported Media Type", detail: detalhe }.render(r))
}

fn versao_db(d: &Dados) -> Result<String, Falha> {
    let l = d.db.linhas("SELECT VRBD_VERSAO_BASE_DADO FROM VERSAO_BASE_DADO ORDER BY VRBD_ID DESC LIMIT 1", &[])?;
    Ok(l.first().and_then(|r| db::txt(r, 0)).unwrap_or("").to_string())
}

/// 200 com os cabeçalhos `X-CALC-*` (`VersaoAplicacaoService.getHeaders`).
fn ok_versionado(d: &Dados, json: Json) -> Result<Response, Falha> {
    let resp = Saida::novo(json, Cache::Padrao).render();
    Ok(resp.header("x-calc-app-version", &d.versao_app).header("x-calc-db-version", &versao_db(d)?))
}

fn corpo_de(d: &Dados, r: &Request, na: bool) -> Result<Json, Fim> {
    let j: R<Json> = leitura::ler(&r.body, if na { ASSIN_NA } else { ASSIN_CLASSICO });
    let j = match j {
        Ok(j) => j,
        Err(e) => return Err(Fim::Mensagem(e.detail.unwrap_or_default())),
    };
    let op = match OpIn::de_json(&j, na) {
        Ok(o) => o,
        Err(e) => return Err(Fim::Mensagem(e.detail.unwrap_or_default())),
    };
    let base = base_url(r);
    if na {
        servico::nao_assistido(d, &op, &base)
    } else {
        servico::classico(d, &op, &base)
    }
}

fn h_calculo(d: &Dados, r: &Request, na: bool) -> Response {
    if let Some(x) = pre(r) {
        return x;
    }
    if let Some(x) = tipo_nao_suportado(r) {
        return x;
    }
    match corpo_de(d, r, na) {
        Ok(j) => match ok_versionado(d, j) {
            Ok(x) => x,
            Err(f) => f.render(r),
        },
        Err(Fim::Mensagem(m)) => problema(r, 400, "mensagem-incompreensivel", "Mensagem incompreensível", &m, None),
        Err(Fim::Erros(e)) => erros_422(r, &e),
        Err(Fim::Falha(f)) => f.render(r),
    }
}

fn h_classico(d: &Dados, r: &Request) -> Response {
    h_calculo(d, r, false)
}

fn h_nao_assistido(d: &Dados, r: &Request) -> Response {
    h_calculo(d, r, true)
}

/// Todos os valores do parâmetro, na ordem (Spring junta com vírgula quando o destino é `String`).
fn valores<'a>(r: &'a Request, nome: &str) -> Vec<&'a str> {
    r.query.iter().filter(|(k, _)| k == nome).map(|(_, v)| v.as_str()).collect()
}

fn juntado(r: &Request, nome: &str) -> Option<String> {
    let v = valores(r, nome);
    if v.is_empty() {
        None
    } else {
        Some(v.join(","))
    }
}

fn param_erro(r: &Request, slug: &str, title: &str, detail: &str, ponteiro: &str, detail_item: &str) -> Response {
    let item = Json::obj().put("title", Json::str(title)).put("pointer", Json::str(ponteiro)).put("detail", Json::str(detail_item)).build();
    problema(r, 400, slug, title, detail, Some(Json::Arr(vec![item])))
}

/// `@RequestParam @DateTimeFormat(iso = DATE) LocalDate data`: vazio conta como ausente.
fn param_data(r: &Request) -> Result<String, Response> {
    match juntado(r, "data") {
        None => {}
        Some(s) if s.is_empty() => {}
        Some(s) => {
            return if atividades::data_ok(&s) {
                Ok(s)
            } else {
                let d1 = ["Parâmetro inválido [data: ", &s, "]"].concat();
                Err(param_erro(r, "tipo-argumento-invalido", "Tipo de argumento inválido", &[&d1, " "].concat(), "#/data", &d1))
            };
        }
    }
    let m = "O parâmetro obrigatório 'data' (LocalDate) não foi informado.";
    Err(param_erro(r, "parametro-obrigatorio-ausente", "Parâmetro obrigatório ausente", m, "#/data", m))
}

fn h_atividades(d: &Dados, r: &Request) -> Response {
    if let Some(x) = pre(r) {
        return x;
    }
    let data = match param_data(r) {
        Ok(x) => x,
        Err(e) => return e,
    };
    let anexos = match atividades::converter_anexos(&valores(r, "anexos")) {
        Ok(a) => a,
        Err(f) => return f.render(r),
    };
    let res = atividades::lista(d, &data, &anexos, &juntado(r, "tpDoc"), &juntado(r, "cClassTrib"));
    match res.and_then(|j| ok_versionado(d, j)) {
        Ok(x) => x,
        Err(f) => f.render(r),
    }
}

fn h_atividade(d: &Dados, r: &Request) -> Response {
    if let Some(x) = pre(r) {
        return x;
    }
    let data = match param_data(r) {
        Ok(x) => x,
        Err(e) => return e,
    };
    let codigo = r.param("codigo").unwrap_or("");
    match atividades::por_codigo(d, codigo, &data, &juntado(r, "tpDoc"), &juntado(r, "cClassTrib")) {
        Ok(Some(j)) => match ok_versionado(d, j) {
            Ok(x) => x,
            Err(f) => f.render(r),
        },
        Ok(None) => Falha::SemCorpo.render(r),
        Err(f) => f.render(r),
    }
}

fn h_erros(d: &Dados, r: &Request) -> Response {
    let _ = d;
    if let Some(x) = pre(r) {
        return x;
    }
    let codigo = match juntado(r, "codigo") {
        Some(c) => c,
        None => {
            let m = "O parâmetro obrigatório 'codigo' (String) não foi informado.";
            return param_erro(r, "parametro-obrigatorio-ausente", "Parâmetro obrigatório ausente", m, "#/codigo", m);
        }
    };
    match cod::por_codigo(&codigo) {
        Some(c) => {
            let j = Json::obj().put("codigo", Json::str(&codigo)).put("titulo", Json::str(c.titulo)).put("descricao", Json::str(c.descricao)).build();
            Saida::novo(j, Cache::Padrao).render()
        }
        None => Falha::SemCorpo.render(r),
    }
}

fn h_versao(d: &Dados, r: &Request) -> Response {
    if let Some(x) = pre(r) {
        return x;
    }
    let res = (|| -> Result<Response, Falha> {
        let l = d.db.linhas("SELECT VRBD_VERSAO_BASE_DADO, VRBD_DESCRICAO, VRBD_DATA FROM VERSAO_BASE_DADO ORDER BY VRBD_ID DESC LIMIT 1", &[])?;
        let (num, desc, data) = match l.first() {
            Some(x) => (db::txt(x, 0), db::txt(x, 1), db::txt(x, 2).map(|s| s.chars().take(10).collect::<String>())),
            None => (None, None, None),
        };
        let j = Json::obj()
            .put("versaoApp", Json::str(&d.versao_app))
            .opt("versaoDb", num.map(Json::str))
            .opt("descricaoVersaoDb", desc.map(Json::str))
            .opt("dataVersaoDb", data.as_deref().map(Json::str))
            .put("arquivoDb", Json::str("calculadora-pro.db"))
            .put("ambiente", Json::str(&d.ambiente))
            .build();
        ok_versionado(d, j)
    })();
    res.unwrap_or_else(|f| f.render(r))
}

// A CONFIRMAR: o Java consulta a versão remota pela rede; este serviço não faz chamada de rede e devolve só os dados locais
// (campos remotos ausentes e os três indicadores falsos).
fn h_versao_status(d: &Dados, r: &Request) -> Response {
    if let Some(x) = pre(r) {
        return x;
    }
    let res = (|| -> Result<Response, Falha> {
        let l = d.db.linhas("SELECT VRBD_VERSAO_BASE_DADO, VRBD_DATA FROM VERSAO_BASE_DADO ORDER BY VRBD_ID DESC LIMIT 1", &[])?;
        let (num, data) = match l.first() {
            Some(x) => (db::txt(x, 0), db::txt(x, 1).map(|s| s.chars().take(10).collect::<String>())),
            None => (None, None),
        };
        let j = Json::obj()
            .put("aplicacaoAtualizada", Json::Bool(false))
            .put("dbAtualizada", Json::Bool(false))
            .put("dataDbAtualizada", Json::Bool(false))
            .put("versaoAplicacaoLocal", Json::str(&d.versao_app))
            .opt("versaoDbLocal", num.map(Json::str))
            .opt("dataDbLocal", data.as_deref().map(Json::str))
            .build();
        ok_versionado(d, j)
    })();
    res.unwrap_or_else(|f| f.render(r))
}

/// 404 de qualquer caminho sem rota: Tomcat (fora de `/api`), firewall (`.` e `..`), 302 da raiz do contexto ou Spring.
fn nao_encontrada(_: &Dados, r: &Request) -> Response {
    if r.segments.iter().any(|s| s == "." || s == "..") {
        let corpo = Json::obj()
            .put("timestamp", Json::Str(agora_iso().split('.').next().unwrap_or("").trim_end_matches('Z').to_string() + "Z"))
            .put("status", Json::int(400))
            .put("error", Json::str("Bad Request"))
            .put("path", Json::str(&r.raw_path))
            .build();
        return Response::new(400).header("content-type", "application/json").body(corpo.to_string_compact().into_bytes());
    }
    if r.raw_path.contains("%2F") || r.raw_path.contains("%2f") {
        return tomcat(400, "Bad Request");
    }
    let p = r.raw_path.as_str();
    if p != "/api" && !p.starts_with("/api/") {
        return tomcat(404, "Not Found");
    }
    if p == "/api/" || p == "/api" {
        // A CONFIRMAR: o destino do redirecionamento (`Location`) não está no corpus.
        return base_saida::sem_corpo(302).header("location", "/api/swagger-ui/index.html");
    }
    spring_404(r)
}

/// 405 e `OPTIONS`; o cabeçalho `Allow` é exatamente o do Spring (sem espaços).
fn metodo_errado(_: &Dados, r: &Request) -> Response {
    let post = r.raw_path.trim_end_matches('/') == OBS || r.raw_path.trim_end_matches('/') == [OBS, "/nao-assistido"].concat();
    if r.method == Method::Options {
        return base_saida::sem_corpo(200).header("Allow", if post { "POST,OPTIONS" } else { "GET,HEAD,OPTIONS" });
    }
    super::erro::metodo_nao_permitido(r).header("Allow", if post { "POST" } else { "GET" })
}

/// Tabela de rotas do Simples.
pub fn router() -> Router<Dados> {
    Router::new()
        .route(Method::Post, OBS, h_classico)
        .route(Method::Post, &[OBS, "/nao-assistido"].concat(), h_nao_assistido)
        .route(Method::Get, &[OBS, "/erros"].concat(), h_erros)
        .route(Method::Get, &[API, "/simples-nacional/atividades"].concat(), h_atividades)
        .route(Method::Get, &[API, "/simples-nacional/atividades/{codigo}"].concat(), h_atividade)
        .route(Method::Get, "/api/versao", h_versao)
        .route(Method::Get, "/api/versao/status", h_versao_status)
        .on_not_found(nao_encontrada)
        .on_method_not_allowed(metodo_errado)
}
