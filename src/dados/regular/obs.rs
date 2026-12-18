//! `POST /observabilidade/regime-geral` (`ObservabilidadeService`, doc seção 14): mesmo cálculo, mas cada item
//! devolve o próprio estado e a lista de erros; só os erros globais interrompem (422).

use super::calculo;
use super::cod::*;
use super::entrada::*;
use super::saida::{self, Tributos};
use super::{aviso, contexto, ASSINATURA_OBS, ler_corpo, oper_json, ok_calculo, resolver_operacao};
use super::super::erro::{agora_iso, base_url};
use super::super::saida as base_saida;
use super::super::Dados;
use crate::http::{Request, Response};
use crate::json::Json;

fn titulo_val(v: &str) -> &'static str {
    match v {
        "VAL-001" => "Campo obrigatório não informado",
        "VAL-002" => "Campo obrigatório em branco",
        "VAL-003" => "Lista ou campo não pode estar vazio",
        "VAL-004" => "Tamanho fora do intervalo permitido",
        "VAL-005" => "Valor abaixo do mínimo permitido",
        "VAL-006" => "Valor acima do máximo permitido",
        "VAL-007" => "Valor decimal abaixo do mínimo permitido",
        "VAL-008" => "Valor decimal acima do máximo permitido",
        "VAL-009" => "Formato inválido",
        "VAL-010" => "Quantidade de dígitos inválida",
        "VAL-011" => "E-mail inválido",
        "VAL-012" => "Valor deve ser positivo",
        "VAL-013" => "Valor deve ser positivo ou zero",
        "VAL-014" => "Condição não atendida",
        "VAL-015" => "Condição atendida indevidamente",
        _ => "Erro de validação não categorizado",
    }
}

/// `ErroDetalhe`.
struct Det {
    tipo: String,
    titulo: String,
    code: String,
    pointer: String,
    detail: Option<String>,
}

impl Det {
    fn json(&self) -> Json {
        Json::obj()
            .put("type", Json::str(&self.tipo))
            .put("title", Json::str(&self.titulo))
            .put("code", Json::str(&self.code))
            .put("pointer", Json::str(&self.pointer))
            .opt("detail", self.detail.as_deref().map(Json::str))
            .build()
    }
}

fn tipo_erro(r: &Request, com_api: bool, code: &str) -> String {
    [base_url(r).as_str(), if com_api { "/api" } else { "" }, "/calculadora/observabilidade/erros?codigo=", code].concat()
}

/// `Campo '%s' %s, recebido: '%s'`.
fn detalhe_val(v: &Viol) -> String {
    let mut s = ["Campo '", &v.campo, "' ", &v.msg].concat();
    if let Some(x) = &v.recebido {
        s.push_str(", recebido: '");
        s.push_str(x);
        s.push('\'');
    }
    s
}

/// `#/` + campo, com `[n]` virando `/n` e `.` virando `/`.
fn ponteiro_global(campo: &str) -> String {
    let mut p = String::from("#/");
    for c in campo.chars() {
        match c {
            '[' => p.push('/'),
            ']' => {}
            '.' => p.push('/'),
            x => p.push(x),
        }
    }
    p
}

/// `ErrosCalculoException`: 422 `about:blank`.
fn erros_422(r: &Request, erros: &[Det]) -> Response {
    let corpo = Json::obj()
        .put("type", Json::str("about:blank"))
        .put("title", Json::str("Erros no processamento do cálculo"))
        .put("status", Json::int(422))
        .put("detail", Json::Str(["O cálculo contém ", &erros.len().to_string(), " erro(s)."].concat()))
        .put("instance", Json::str(&r.raw_path))
        .put("timestamp", Json::Str(agora_iso()))
        .put("errors", Json::Arr(erros.iter().map(|e| e.json()).collect()))
        .build();
    base_saida::erro(422, corpo.to_string_compact())
}

/// Erro de negócio do item `i` (`-1` para os globais).
fn det_negocio(r: &Request, e: &Erro, i: i64) -> (Estado, Det) {
    let c = e.cod;
    if c.codigo.is_empty() {
        // exceção sem `codigoErro`: CAL-999 / FALHA_TECNICA
        let d = Det {
            tipo: tipo_erro(r, true, "CAL-999"),
            titulo: "Erro de sistema não previsto".to_string(),
            code: "CAL-999".to_string(),
            pointer: ["#/itens/", &i.to_string()].concat(),
            detail: e.detail.clone(),
        };
        return (Estado::Falha, d);
    }
    let mut p = ["#/itens/", &i.to_string()].concat();
    if let Some(f) = c.campo {
        p.push('/');
        p.push_str(f);
    }
    let d = Det { tipo: tipo_erro(r, true, c.codigo), titulo: c.titulo.to_string(), code: c.codigo.to_string(), pointer: p, detail: e.detail.clone() };
    (c.estado, d)
}

struct Res {
    nobj: i64,
    estado: Estado,
    trib: Option<Tributos>,
    erros: Vec<Det>,
}

pub fn tratar(d: &Dados, r: &Request) -> R<Response> {
    let j = ler_corpo(r, ASSINATURA_OBS)?;
    let op = Op::de_json(&j)?;
    // Bean Validation global, sem as propriedades `itens[...]`
    let globais: Vec<Det> = op
        .validar_globais()
        .iter()
        .filter(|v| !v.campo.starts_with("itens["))
        .map(|v| Det {
            tipo: tipo_erro(r, false, v.val),
            titulo: titulo_val(v.val).to_string(),
            code: v.val.to_string(),
            pointer: ponteiro_global(&v.campo),
            detail: Some(detalhe_val(v)),
        })
        .collect();
    if !globais.is_empty() {
        return Ok(erros_422(r, &globais));
    }
    let res = match resolver_operacao(d, &op) {
        Ok(x) => x,
        Err(e) => return Ok(erros_422(r, &[det_negocio(r, &e, -1).1])),
    };
    let ctx = contexto(d, &op, &res);
    let mut feitos: Vec<Res> = Vec::new();
    let itens = op.itens.clone().unwrap_or_default();
    for (i, mut it) in itens.into_iter().enumerate() {
        if it.nulo {
            return Err(Erro::sistema("java.lang.IllegalArgumentException: HV000116: The object to be validated must not be null."));
        }
        let nobj = it.nobj(i);
        let sim = it.aliquotas.is_some();
        let viol = it.validar("");
        if !viol.is_empty() {
            let erros = viol
                .iter()
                .map(|v| Det {
                    tipo: tipo_erro(r, true, v.val),
                    titulo: titulo_val(v.val).to_string(),
                    code: v.val.to_string(),
                    pointer: ["#/itens/", &i.to_string(), "/", &v.campo].concat(),
                    detail: Some(detalhe_val(v)),
                })
                .collect();
            feitos.push(Res { nobj, estado: Estado::Inconsistencia, trib: None, erros });
            continue;
        }
        match calculo::processar_item(&ctx, &mut it) {
            Ok(t) => feitos.push(Res { nobj, estado: if sim { Estado::CalculoSimulado } else { Estado::Calculado }, trib: Some(t), erros: Vec::new() }),
            Err(e) => {
                let (estado, det) = det_negocio(r, &e, i as i64);
                feitos.push(Res { nobj, estado, trib: None, erros: vec![det] });
            }
        }
    }
    feitos.sort_by_key(|x| x.nobj);
    let oper = oper_json(d, &op, &res.data)?;
    let objetos: Vec<Json> = feitos
        .iter()
        .map(|x| {
            Json::obj()
                .put("nObj", Json::int(x.nobj))
                .put("estadoItem", Json::str(x.estado.nome()))
                .opt("tribCalc", x.trib.as_ref().map(saida::tributos_json))
                .opt("erros", if x.erros.is_empty() { None } else { Some(Json::Arr(x.erros.iter().map(|e| e.json()).collect())) })
                .build()
        })
        .collect();
    let calculados: Vec<&Tributos> = feitos.iter().filter(|x| matches!(x.estado, Estado::Calculado | Estado::CalculoSimulado)).filter_map(|x| x.trib.as_ref()).collect();
    let total = if calculados.is_empty() { None } else { Some(saida::total_json(&calculados)) };
    let json = Json::obj().opt("oper", oper).put("objetos", Json::Arr(objetos)).opt("total", total).build();
    let a = aviso(&res.data, op.itens.as_deref().unwrap_or(&[]));
    ok_calculo(d, json, a)
}
