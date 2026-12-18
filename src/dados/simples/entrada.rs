//! Entrada do Simples: `OperacaoSimplesInput` (clássico) e `OperacaoSimplesNaoAssistidaInput`, lidas como o Jackson do
//! serviço (campos em ordem do documento, o último repetido vale, desconhecidos ignorados, texto coagido).

use super::super::regular::cod::Erro;
use super::super::regular::entrada::{inteiro, nao_desserializa, parse_err, raiz_invalida, texto, R};
use crate::json::Json;

const PKG: &str = "br.gov.serpro.rtc.api.simplesnacional.model.input.";

fn nome(simples: &str) -> String {
    [PKG, simples].concat()
}

#[derive(Clone, Default)]
pub struct ItemIn {
    /// Elemento `null` da lista.
    pub nulo: bool,
    pub numero: Option<i64>,
    pub c_ativ: Option<String>,
    pub c_class: Option<String>,
    pub nbs: Option<String>,
    pub ncm: Option<String>,
    pub base: Option<String>,
    pub valor_is: Option<String>,
    /// Só no clássico.
    pub p_ibs: Option<String>,
    pub p_cbs: Option<String>,
    /// Só no não assistido.
    pub trib_iss: Option<String>,
    pub tp_ret_iss: Option<String>,
    pub tp_bm: Option<String>,
}

#[derive(Clone, Default)]
pub struct ParIn {
    pub p_cbs: Option<String>,
    pub p_ibs: Option<String>,
}

#[derive(Clone, Default)]
pub struct AnexoIn {
    pub par: ParIn,
    pub sem_redistribuicao: Option<ParIn>,
}

#[derive(Clone, Default)]
pub struct AliquotasIn {
    pub fator_r: Option<bool>,
    pub impedimento_sublimite: Option<bool>,
    pub anexos: [Option<AnexoIn>; 5],
}

#[derive(Default)]
pub struct OpIn {
    pub id: Option<String>,
    pub versao: Option<String>,
    pub data: Option<String>,
    pub tp_doc: Option<String>,
    pub crt: Option<String>,
    pub tp_regime: Option<String>,
    pub op_simp_nac: Option<String>,
    pub reg_ap_ibscbs: Option<String>,
    pub reg_ap_trib: Option<String>,
    pub tp_ente_gov: Option<String>,
    pub aliquotas: Option<AliquotasIn>,
    pub itens: Option<Vec<ItemIn>>,
}

fn obj_ou_nulo<'a>(j: &'a Json, tipo: &str) -> R<Option<&'a [(String, Json)]>> {
    match j {
        Json::Null => Ok(None),
        Json::Obj(v) => Ok(Some(v)),
        _ => Err(raiz_invalida(tipo, j)),
    }
}

/// `Boolean` do Jackson: booleano, texto `true/false` (3 grafias), número (0 = falso) ou texto vazio (nulo).
// A CONFIRMAR: mensagem do Jackson para texto que não é booleano.
fn booleano(j: &Json) -> R<Option<bool>> {
    match j {
        Json::Null => Ok(None),
        Json::Bool(b) => Ok(Some(*b)),
        Json::Str(s) => match s.as_str() {
            "true" | "True" | "TRUE" => Ok(Some(true)),
            "false" | "False" | "FALSE" => Ok(Some(false)),
            "" => Ok(None),
            _ => Err(parse_err(
                &["Cannot deserialize value of type `java.lang.Boolean` from String \"", s, "\": only \"true\"/\"True\"/\"TRUE\" or \"false\"/\"False\"/\"FALSE\" recognized"].concat(),
            )),
        },
        Json::Num(s) => Ok(Some(s.trim_start_matches('-').bytes().any(|c| c != b'0' && c != b'.'))),
        _ => Err(nao_desserializa("java.lang.Boolean", j)),
    }
}

fn item(j: &Json, na: bool) -> R<ItemIn> {
    let tipo = nome(if na { "ItemSimplesUnificadoInput" } else { "ItemSimplesInput" });
    let campos = match obj_ou_nulo(j, &tipo)? {
        None => return Ok(ItemIn { nulo: true, ..ItemIn::default() }),
        Some(c) => c,
    };
    let mut it = ItemIn::default();
    for (k, v) in campos {
        match k.as_str() {
            "numero" => it.numero = inteiro(v, "java.lang.Integer")?,
            "cAtivSN" => it.c_ativ = texto(v)?,
            "cClassTrib" => it.c_class = texto(v)?,
            "nbs" | "NBS" => it.nbs = texto(v)?,
            "ncm" | "NCM" => it.ncm = texto(v)?,
            "baseCalculo" => it.base = texto(v)?,
            "valorImpostoSeletivo" => it.valor_is = texto(v)?,
            "pIBSSN" if !na => it.p_ibs = texto(v)?,
            "pCBSSN" if !na => it.p_cbs = texto(v)?,
            "tribISSQN" if na => it.trib_iss = texto(v)?,
            "tpRetISSQN" if na => it.tp_ret_iss = texto(v)?,
            "tpBM" if na => it.tp_bm = texto(v)?,
            _ => {}
        }
    }
    Ok(it)
}

fn par(j: &Json, tipo: &str) -> R<Option<ParIn>> {
    let campos = match obj_ou_nulo(j, tipo)? {
        None => return Ok(None),
        Some(c) => c,
    };
    let mut p = ParIn::default();
    for (k, v) in campos {
        match k.as_str() {
            "pCBSSN" => p.p_cbs = texto(v)?,
            "pIBSSN" => p.p_ibs = texto(v)?,
            _ => {}
        }
    }
    Ok(Some(p))
}

fn anexo(j: &Json, nome_tipo: &str, com_iss: bool) -> R<Option<AnexoIn>> {
    let tipo = [PKG, "AliquotasEfetivasInput$", nome_tipo].concat();
    let campos = match obj_ou_nulo(j, &tipo)? {
        None => return Ok(None),
        Some(c) => c,
    };
    let mut a = AnexoIn::default();
    for (k, v) in campos {
        match k.as_str() {
            "pCBSSN" => a.par.p_cbs = texto(v)?,
            "pIBSSN" => a.par.p_ibs = texto(v)?,
            "semRedistribuicaoISS" if com_iss => a.sem_redistribuicao = par(v, &[PKG, "AliquotasEfetivasInput$ParAliquotasInput"].concat())?,
            _ => {}
        }
    }
    Ok(Some(a))
}

fn aliquotas(j: &Json) -> R<Option<AliquotasIn>> {
    let campos = match obj_ou_nulo(j, &nome("AliquotasEfetivasInput"))? {
        None => return Ok(None),
        Some(c) => c,
    };
    let mut a = AliquotasIn::default();
    for (k, v) in campos {
        match k.as_str() {
            "fatorR" => a.fator_r = booleano(v)?,
            "impedimentoSublimite" => a.impedimento_sublimite = booleano(v)?,
            "anexoI" => a.anexos[0] = anexo(v, "AnexoParUnicoInput", false)?,
            "anexoII" => a.anexos[1] = anexo(v, "AnexoParUnicoInput", false)?,
            "anexoIII" => a.anexos[2] = anexo(v, "AnexoComIssInput", true)?,
            "anexoIV" => a.anexos[3] = anexo(v, "AnexoComIssInput", true)?,
            "anexoV" => a.anexos[4] = anexo(v, "AnexoComIssInput", true)?,
            _ => {}
        }
    }
    Ok(Some(a))
}

impl OpIn {
    pub fn de_json(j: &Json, na: bool) -> R<OpIn> {
        let tipo = nome(if na { "OperacaoSimplesNaoAssistidaInput" } else { "OperacaoSimplesInput" });
        let campos = match j {
            Json::Obj(c) => c,
            _ => return Err(raiz_invalida(&tipo, j)),
        };
        let mut op = OpIn::default();
        for (k, v) in campos {
            match k.as_str() {
                "id" => op.id = texto(v)?,
                "versao" => op.versao = texto(v)?,
                "data" => op.data = texto(v)?,
                "tpDoc" => op.tp_doc = texto(v)?,
                "CRT" => op.crt = texto(v)?,
                "tpRegimeIBSCBS" => op.tp_regime = texto(v)?,
                "tpEnteGov" => op.tp_ente_gov = texto(v)?,
                "opSimpNac" if na => op.op_simp_nac = texto(v)?,
                "regApIBSCBSSN" if na => op.reg_ap_ibscbs = texto(v)?,
                "regApTribSN" if na => op.reg_ap_trib = texto(v)?,
                "aliquotasEfetivas" if na => op.aliquotas = aliquotas(v)?,
                "itens" => {
                    op.itens = match v {
                        Json::Null => None,
                        Json::Arr(l) => {
                            let mut out = Vec::with_capacity(l.len());
                            for e in l {
                                out.push(item(e, na)?);
                            }
                            Some(out)
                        }
                        _ => {
                            let t = ["java.util.ArrayList<", &nome(if na { "ItemSimplesUnificadoInput" } else { "ItemSimplesInput" }), ">"].concat();
                            return Err(nao_desserializa(&t, v));
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(op)
    }
}

#[allow(dead_code)]
fn _usa(_: &Erro) {}
