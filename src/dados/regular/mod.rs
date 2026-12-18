//! Motor do regime regular: `POST /regime-geral`, `POST /observabilidade/regime-geral` e `POST /nfse/base-calculo`.
//! Especificação: `docs/regras-regime-regular.md`. O Java é o padrão: divergência numérica ou de texto é defeito do port.

mod calculo;
mod cod;
mod entrada;
mod expr;
mod nfse;
mod obs;
mod repo;
mod saida;

use super::erro::base_url;
use super::saida as base_saida;
use super::{Dados, Saida};
use crate::decimal::Decimal;
use crate::http::{Method, Request, Response, Router};
use crate::json::Json;
use cod::*;
use entrada::*;

const API: &str = "/api/calculadora";

/// Registra as três rotas POST do regime regular.
pub(super) fn rotas(r: Router<Dados>) -> Router<Dados> {
    r.route(Method::Post, &[API, "/regime-geral"].concat(), h_regime_geral)
        .route(Method::Post, &[API, "/observabilidade/regime-geral"].concat(), h_observabilidade)
        .route(Method::Post, &[API, "/nfse/base-calculo"].concat(), h_nfse)
}

fn h_regime_geral(d: &Dados, r: &Request) -> Response {
    match regime_geral(d, r) {
        Ok(x) => x,
        Err(e) => problema(&e, r),
    }
}

fn h_observabilidade(d: &Dados, r: &Request) -> Response {
    match obs::tratar(d, r) {
        Ok(x) => x,
        Err(e) => problema(&e, r),
    }
}

fn h_nfse(_: &Dados, r: &Request) -> Response {
    match nfse::tratar(r) {
        Ok(x) => x,
        Err(e) => problema(&e, r),
    }
}

/// `ProblemDetail` do projeto: `type`, `title`, `status`, `detail` (se houver), `instance`, `timestamp`.
pub(super) fn problema(e: &Erro, r: &Request) -> Response {
    let c = e.cod;
    let tipo = [&base_url(r), "/errors/", c.slug].concat();
    let corpo = Json::obj()
        .put("type", Json::str(&tipo))
        .put("title", Json::str(c.titulo))
        .put("status", Json::int(c.status as i64))
        .opt("detail", e.detail.as_deref().map(Json::str))
        .put("instance", Json::str(&r.raw_path))
        .put("timestamp", Json::Str(super::erro::agora_iso()))
        .build();
    base_saida::erro(c.status, corpo.to_string_compact())
}

/// Corpo da requisição como JSON.
// A CONFIRMAR: a mensagem do Spring para corpo vazio ou JSON malformado cita a assinatura do método do controlador.
pub(super) fn ler_corpo(r: &Request) -> R<Json> {
    let txt = match std::str::from_utf8(&r.body) {
        Ok(t) => t,
        Err(_) => return Err(Erro::novo(&ILEGIVEL, "JSON parse error: Invalid UTF-8 middle byte".to_string())),
    };
    if txt.trim().is_empty() {
        return Err(Erro::novo(&ILEGIVEL, "Required request body is missing".to_string()));
    }
    crate::json::parse(txt).map_err(|e| Erro::novo(&ILEGIVEL, ["JSON parse error: ", &e.to_string()].concat()))
}

/// `MethodArgumentNotValidException`: 400 `Campos inválidos.` com `[campo: mensagem] ` por violação.
pub(super) fn campos_invalidos(v: &[Viol]) -> Erro {
    let mut d = String::from("Um ou mais campos são inválidos - ");
    for x in v {
        d.push('[');
        d.push_str(&x.campo);
        d.push_str(": ");
        d.push_str(&x.msg);
        d.push_str("] ");
    }
    Erro::novo(&VALIDACAO, d)
}

/// Dados da operação já resolvidos (UF, data, tipo de DF-e), antes de calcular os itens.
pub(super) struct Resolvida {
    pub uf: String,
    pub data: String,
    pub tipo: Option<repo::TipoDfe>,
}

// Java: CalculadoraService.java:calcularTributos (validações da operação)
pub(super) fn resolver_operacao(d: &Dados, op: &Op) -> R<Resolvida> {
    let municipio = op.municipio.unwrap_or(0);
    let uf = match &op.uf {
        Some(u) => u.clone(),
        None => repo::uf_do_municipio(d, municipio)?,
    };
    repo::validar_uf(d, &uf)?;
    repo::validar_municipio(d, municipio, &uf)?;
    let data = match op.fato_gerador() {
        Some(x) => x.to_string(),
        None => return Err(Erro::novo(&REG021, "A data do fato gerador não foi informada.".to_string())),
    };
    let tipo = repo::tipo_dfe(d, op.tp_doc, &data)?;
    Ok(Resolvida { uf, data, tipo })
}

pub(super) fn contexto<'a>(d: &'a Dados, op: &Op, r: &'a Resolvida) -> calculo::Ctx<'a> {
    calculo::Ctx { d, data: &r.data, municipio: op.municipio.unwrap_or(0), uf: &r.uf, tipo: r.tipo.as_ref(), tp_ente: op.tp_ente() }
}

/// `oper`: grupo de compra governamental com o redutor vigente.
pub(super) fn oper_json(d: &Dados, op: &Op, data: &str) -> R<Option<Json>> {
    let g = match &op.compra_gov {
        Some(g) => g,
        None => return Ok(None),
    };
    let p = repo::redutor(d, op.tp_ente(), data)?;
    let gcg = Json::obj()
        .opt("tpEnteGov", g.tp_ente.map(Json::int))
        .put("pRedutor", saida::aliquota(&p))
        .opt("tpOperGov", g.tp_oper.map(Json::int))
        .build();
    Ok(Some(Json::obj().put("gCompraGov", gcg).build()))
}

/// `AvisoDadosSimuladosService.getWarningDadosSimulados`.
pub(super) fn aviso(data: &str, itens: &[Item]) -> Option<&'static str> {
    if data > "2026-12-31" {
        return Some("6");
    }
    if data > "2025-12-31" && itens.iter().any(|i| matches!(i.cst.as_deref(), Some("010" | "220" | "221"))) {
        return Some("5");
    }
    None
}

/// Resposta 200 do cálculo: JSON e cabeçalhos `X-CALC-*`.
pub(super) fn ok_calculo(d: &Dados, json: Json, aviso: Option<&str>) -> R<Response> {
    let mut resp = Saida::novo(json, super::saida::Cache::Padrao).render();
    resp = resp.header("x-calc-db-version", &repo::versao_db(d)?).header("x-calc-app-version", &d.versao_app);
    if let Some(a) = aviso {
        resp = resp.header("x-warning-dados-simulados", a);
    }
    Ok(resp)
}

fn regime_geral(d: &Dados, r: &Request) -> R<Response> {
    let j = ler_corpo(r)?;
    let op = Op::de_json(&j)?;
    let mut v = op.validar_globais();
    let itens_in = op.itens.clone().unwrap_or_default();
    for (i, it) in itens_in.iter().enumerate() {
        v.extend(it.validar(&["itens[", &i.to_string(), "]."].concat()));
    }
    if !v.is_empty() {
        return Err(campos_invalidos(&v));
    }
    let res = resolver_operacao(d, &op)?;
    let ctx = contexto(d, &op, &res);
    let mut feitos: Vec<(i64, bool, saida::Tributos)> = Vec::with_capacity(itens_in.len());
    for mut it in itens_in.into_iter() {
        let t = calculo::processar_item(&ctx, &mut it)?;
        feitos.push((it.numero.unwrap_or(0), it.aliquotas.is_some(), t));
    }
    let oper = oper_json(d, &op, &res.data)?;
    feitos.sort_by_key(|x| x.0);
    let refs: Vec<&saida::Tributos> = feitos.iter().map(|x| &x.2).collect();
    let objetos: Vec<Json> = feitos
        .iter()
        .map(|(n, sim, t)| Json::obj().put("nObj", Json::int(*n)).put("tribCalc", saida::tributos_json(t)).put("calculoSimulado", Json::Bool(*sim)).build())
        .collect();
    let json = Json::obj().opt("oper", oper).put("objetos", Json::Arr(objetos)).put("total", saida::total_json(&refs)).build();
    let a = aviso(&res.data, op.itens.as_deref().unwrap_or(&[]));
    ok_calculo(d, json, a)
}

/// Só para o teste de cobertura das expressões do banco.
pub fn expressao_reconhecida(e: &str) -> bool {
    let t = e.trim();
    t.is_empty() || expr::CONHECIDAS.contains(&t)
}

#[allow(dead_code)]
fn _usa(_: &Decimal) {}
