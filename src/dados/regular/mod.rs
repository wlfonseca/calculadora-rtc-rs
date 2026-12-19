//! Motor do regime regular: `POST /regime-geral`, `POST /observabilidade/regime-geral` e `POST /nfse/base-calculo`.
//! Especificação: `docs/regras-regime-regular.md`. O Java é o padrão: divergência numérica ou de texto é defeito do port.

mod calculo;
pub(in crate::dados) mod cod;
pub(in crate::dados) mod entrada;
mod expr;
pub(in crate::dados) mod leitura;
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
    if let Some(x) = tipo_nao_suportado(r) {
        return x;
    }
    match regime_geral(d, r) {
        Ok(x) => x,
        Err(e) => problema(&e, r),
    }
}

fn h_observabilidade(d: &Dados, r: &Request) -> Response {
    if let Some(x) = tipo_nao_suportado(r) {
        return x;
    }
    match obs::tratar(d, r) {
        Ok(x) => x,
        Err(e) => problema(&e, r),
    }
}

fn h_nfse(_: &Dados, r: &Request) -> Response {
    if let Some(x) = tipo_nao_suportado(r) {
        return x;
    }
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

const ASSIN_RG: &str = "public org.springframework.http.ResponseEntity<br.gov.serpro.rtc.api.model.roc.ROCDomain> br.gov.serpro.rtc.api.controller.CalculadoraTributoController.calcularTributos(br.gov.serpro.rtc.api.model.input.OperacaoInput)";
const ASSIN_OBS: &str = "public org.springframework.http.ResponseEntity<br.gov.serpro.rtc.api.model.roc.ObservabilidadeROCDomain> br.gov.serpro.rtc.api.controller.ObservabilidadeController.calcularTributosObservabilidade(br.gov.serpro.rtc.api.model.input.OperacaoInput)";
const ASSIN_NFSE: &str = "public org.springframework.http.ResponseEntity<br.gov.serpro.rtc.api.model.output.nfse.NfseBaseCalculoOutput> br.gov.serpro.rtc.api.controller.NfseController.calcularBaseCalculo(br.gov.serpro.rtc.api.model.input.nfse.NfseBaseCalculoInput)";

/// Corpo da requisição como JSON (`assinatura`: método do controlador, para a mensagem de corpo ausente).
pub(super) fn ler_corpo(r: &Request, assinatura: &str) -> R<Json> {
    leitura::ler(&r.body, assinatura)
}

/// Spring: só `application/json` (com ou sem parâmetros) é aceito; o resto é 415 `about:blank`.
fn tipo_nao_suportado(r: &Request) -> Option<Response> {
    let ct = r.header("content-type");
    let ok = ct.map_or(false, |c| c.split(';').next().map_or(false, |m| m.trim().eq_ignore_ascii_case("application/json")));
    if ok {
        return None;
    }
    let detalhe = ["Content-Type '", ct.unwrap_or("null"), "' is not supported."].concat();
    Some(super::erro::Falha::Spring { status: 415, title: "Unsupported Media Type", detail: detalhe }.render(r))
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

pub(super) const ASSINATURA_OBS: &str = ASSIN_OBS;
pub(super) const ASSINATURA_NFSE: &str = ASSIN_NFSE;

pub(super) fn contexto<'a>(d: &'a Dados, op: &Op, r: &'a Resolvida) -> calculo::Ctx<'a> {
    calculo::Ctx { d, data: &r.data, municipio: op.municipio.unwrap_or(0), uf: &r.uf, tipo: r.tipo.as_ref(), tp_ente: op.tp_ente(), tp_doc: op.tp_doc }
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
    let j = ler_corpo(r, ASSIN_RG)?;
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
        if it.nulo {
            return Err(Erro::sistema("Cannot invoke \"br.gov.serpro.rtc.api.model.input.ItemOperacaoInput.getNumero()\" because \"item\" is null"));
        }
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

/// Validação de nomenclatura por tipo de documento (`ValidacaoNomenclaturaService.validar`, modo PERMISSIVO), usada
/// também pelo Simples (o serviço Java é o mesmo nos dois módulos). Devolve o código REG do erro e a mensagem.
pub(in crate::dados) fn nomenclatura_dfe(
    d: &Dados,
    data: &str,
    sigla: &str,
    id_class: i64,
    cod_class: &str,
    ncm: &Option<String>,
    nbs: &Option<String>,
) -> Result<(), (&'static str, String)> {
    let tipo = repo::TipoDfe { id: 0, tipo: 0, nome: sigla.to_string() };
    let cl = repo::Clas { id: id_class, codigo: cod_class.to_string(), cst: String::new() };
    let c = calculo::Ctx { d, data, municipio: 0, uf: "", tipo: None, tp_ente: None, tp_doc: None };
    calculo::validar_nomenclatura_dfe(&c, &tipo, &cl, ncm, nbs).map_err(|e| (e.cod.codigo, e.detail.unwrap_or_default()))
}

/// Só para o teste de cobertura das expressões do banco.
pub fn expressao_reconhecida(e: &str) -> bool {
    let t = e.trim();
    t.is_empty() || expr::CONHECIDAS.contains(&t)
}

#[allow(dead_code)]
fn _usa(_: &Decimal) {}
