//! Serviços do cálculo: clássico (`SimplesNacionalObservabilidadeService`) e não assistido
//! (`CalculoSimplesUnificadoService` + `SimplesNacionalNaoAssistidoService`), mais a montagem da resposta.

use super::calculo::{self, Trib};
use super::cod::{self, Cod};
use super::entrada::{ItemIn, OpIn};
use super::escolha::{self, AnexoAliq, Fatos, Linha, Par};
use super::processo::{self, aliquota_da_linha, erro_global, processar_item, Ctx, ErroDet, ItemProc, NaCtx, ResolItem, Resolv};
use super::repo::{self, Regime};
use super::super::erro::Falha;
use super::super::param::data_valida;
use super::super::Dados;
use super::util::{branco, inteiro, trim_java};
use crate::decimal::Decimal;
use crate::json::{Json, NullMode};

/// Fim antecipado: erros de validação (422) ou falha de sistema.
pub enum Fim {
    /// 400 `mensagem-incompreensivel` (corpo ilegível): o texto do `detail`.
    Mensagem(String),
    Erros(Vec<ErroDet>),
    Falha(Falha),
}

impl From<Falha> for Fim {
    fn from(f: Falha) -> Fim {
        Fim::Falha(f)
    }
}

type R<T> = Result<T, Fim>;

fn txt(o: &Option<String>) -> &str {
    o.as_deref().unwrap_or("null")
}

fn nao_branco(o: &Option<String>) -> bool {
    matches!(o, Some(s) if !branco(s))
}

// Java: LocalDate.parse(valor.trim())
fn parse_data(o: &Option<String>) -> Option<String> {
    let t = trim_java(o.as_deref()?);
    if data_valida(t) {
        Some(t.to_string())
    } else {
        None
    }
}

fn erro_data(erros: &mut Vec<ErroDet>, o: &Option<String>) -> Option<String> {
    match o {
        Some(s) if !branco(s) => match parse_data(o) {
            Some(d) => Some(d),
            None => {
                erros.push(erro_global(&cod::DATA_INVALIDA, "data", ["Data inválida, recebido: '", s, "' (esperado YYYY-MM-DD)."].concat()));
                None
            }
        },
        _ => {
            erros.push(erro_global(&cod::DATA_INVALIDA, "data", "A data do fato gerador é obrigatória.".to_string()));
            None
        }
    }
}

fn globais_id_versao(op: &OpIn, erros: &mut Vec<ErroDet>) {
    if !nao_branco(&op.id) {
        erros.push(erro_global(&cod::DADO_GLOBAL_AUSENTE, "id", "O identificador da operação (id) é obrigatório.".to_string()));
    }
    if !nao_branco(&op.versao) {
        erros.push(erro_global(&cod::DADO_GLOBAL_AUSENTE, "versao", "A versão do payload (versao) é obrigatória.".to_string()));
    }
}

fn valida_tp_ente_gov(op: &OpIn, erros: &mut Vec<ErroDet>) {
    if nao_branco(&op.tp_ente_gov) {
        let v = inteiro(&op.tp_ente_gov);
        if !matches!(v, Some(1..=4)) {
            erros.push(erro_global(
                &cod::TPENTEGOV_INVALIDO,
                "tpEnteGov",
                ["Tipo de ente governamental inválido, recebido: '", txt(&op.tp_ente_gov), "' (esperado 1, 2, 3 ou 4)."].concat(),
            ));
        }
    }
}

fn itens_vazios(op: &OpIn, erros: &mut Vec<ErroDet>) {
    if op.itens.as_ref().map_or(true, |l| l.is_empty()) {
        erros.push(erro_global(&cod::ITENS_VAZIOS, "itens", "A lista de itens é obrigatória e não pode estar vazia.".to_string()));
    }
}

fn tp_doc_nao_suportado(op: &OpIn) -> ErroDet {
    erro_global(
        &cod::TPDOC_NAO_SUPORTADO,
        "tpDoc",
        ["Tipo de documento não suportado pelo cálculo do Simples Nacional, recebido: '", txt(&op.tp_doc), "'."].concat(),
    )
}

// Java: SimplesNacionalObservabilidadeService.validarEscopo
fn escopo_classico(d: &Dados, op: &OpIn, data: &Option<String>, erros: &mut Vec<ErroDet>) -> Result<(), Falha> {
    if !nao_branco(&op.tp_doc) {
        erros.push(erro_global(&cod::TPDOC_AUSENTE, "tpDoc", "O tipo de documento fiscal (tpDoc) é obrigatório e não foi informado.".to_string()));
    } else {
        match inteiro(&op.tp_doc) {
            None => erros.push(tp_doc_nao_suportado(op)),
            Some(tp) => {
                if let Some(dt) = data {
                    if repo::tp_doc_sem_tratamento(d, tp, dt)? {
                        erros.push(erro_global(
                            &cod::TPDOC_NAO_SUPORTADO,
                            "tpDoc",
                            ["Tipo de documento fiscal (tpDoc) de código ", &tp.to_string(), " ainda não possui tratamento implementado no cálculo do Simples Nacional."].concat(),
                        ));
                    } else if !repo::tp_doc_suportado(d, tp, dt)? {
                        erros.push(tp_doc_nao_suportado(op));
                    }
                }
            }
        }
    }
    let crt = match inteiro(&op.crt) {
        Some(c @ 1..=4) => c,
        _ => {
            erros.push(erro_global(
                &cod::CRT_INVALIDO,
                "CRT",
                ["O Código de Regime Tributário (CRT) é obrigatório e deve ser 1, 2, 3 ou 4, recebido: '", txt(&op.crt), "'."].concat(),
            ));
            return Ok(());
        }
    };
    let tp_informado = nao_branco(&op.tp_regime);
    let mut tp: Option<i64> = None;
    if tp_informado {
        tp = inteiro(&op.tp_regime);
        if !matches!(tp, Some(1 | 2)) {
            erros.push(erro_global(
                &cod::TPREGIMEIBSCBS_INVALIDO,
                "tpRegimeIBSCBS",
                ["Tipo de regime de apuração do IBS/CBS inválido, recebido: '", txt(&op.tp_regime), "' (esperado 1 ou 2)."].concat(),
            ));
            return Ok(());
        }
    }
    if crt == 4 && tp_informado {
        erros.push(erro_global(&cod::TPREGIMEIBSCBS_INCOMPATIVEL, "tpRegimeIBSCBS", "CRT=4 (MEI) não admite tpRegimeIBSCBS algum (regra C21a-30 da NT 2026.005).".to_string()));
    } else if (crt == 1 || crt == 2) && tp == Some(2) {
        erros.push(erro_global(
            &cod::TPREGIMEIBSCBS_INCOMPATIVEL,
            "tpRegimeIBSCBS",
            ["CRT=", &crt.to_string(), " não admite tpRegimeIBSCBS=2 (regra C21a-10 da NT 2026.005)."].concat(),
        ));
    } else if crt == 3 && tp == Some(1) {
        erros.push(erro_global(&cod::TPREGIMEIBSCBS_INCOMPATIVEL, "tpRegimeIBSCBS", "CRT=3 não admite tpRegimeIBSCBS=1 (regra C21a-20 da NT 2026.005).".to_string()));
    }
    if crt == 4 {
        erros.push(erro_global(
            &cod::OPERACAO_FORA_ESCOPO,
            "CRT",
            "Operação fora do escopo do cálculo do Simples Nacional: MEI (CRT=4) está fora do Evento de Tributação do Simples Nacional.".to_string(),
        ));
    }
    if tp == Some(1) {
        erros.push(erro_global(
            &cod::OPERACAO_FORA_ESCOPO,
            "tpRegimeIBSCBS",
            "Operação fora do escopo do cálculo do Simples Nacional: optante pelo regime regular do IBS/CBS (tpRegimeIBSCBS=1) tem a tributação calculada pelo regime regular, não por este endpoint.".to_string(),
        ));
    }
    if crt == 3 && !tp_informado {
        erros.push(erro_global(
            &cod::OPERACAO_FORA_ESCOPO,
            "CRT",
            "Operação fora do escopo do cálculo do Simples Nacional: CRT=3 sem tpRegimeIBSCBS=2 (regime normal puro) não é Simples Nacional.".to_string(),
        ));
    }
    Ok(())
}

fn oper_json(op: &OpIn, regime: Option<&Regime>, na: bool) -> Json {
    let s = |o: &Option<String>| o.as_deref().map(Json::str);
    Json::obj()
        .opt("data", s(&op.data))
        .opt("tpDoc", s(&op.tp_doc))
        .opt("CRT", s(&op.crt))
        .opt("tpRegimeIBSCBS", s(&op.tp_regime))
        .opt("opSimpNac", if na { s(&op.op_simp_nac) } else { None })
        .opt("regApIBSCBSSN", if na { s(&op.reg_ap_ibscbs) } else { None })
        .opt("regApTribSN", if na { s(&op.reg_ap_trib) } else { None })
        .opt("tpEnteGov", s(&op.tp_ente_gov))
        .opt("regimeApuracao", regime.map(|r| Json::str(&r.codigo)))
        .build()
}

pub fn erro_json(base: &str, e: &ErroDet) -> Json {
    let tipo = [base, "/calculadora/observabilidade/simples-nacional/erros?codigo=", e.cod.code].concat();
    Json::obj()
        .put("type", Json::str(&tipo))
        .put("title", Json::str(e.cod.titulo))
        .put("code", Json::str(e.cod.code))
        .put("pointer", Json::str(&e.pointer))
        .opt("detail", e.detail.as_deref().map(Json::str))
        .build()
}

fn objeto_json(base: &str, p: &ItemProc) -> Json {
    Json::obj()
        .put("nObj", Json::int(p.nobj))
        .put("estadoItem", Json::str(p.estado.nome()))
        .opt("motivoEstado", p.motivo.as_ref().map(calculo::motivo_json))
        .opt("tribCalc", p.trib.as_ref().map(calculo::trib_json))
        .opt("erros", if p.erros.is_empty() { None } else { Some(Json::Arr(p.erros.iter().map(|e| erro_json(base, e)).collect())) })
        .build()
}

fn resolucao_item_json(r: &ResolItem) -> Json {
    let plano = |d: &Option<Decimal>| match d {
        Some(v) => Json::Str(v.to_plain_string()),
        None => Json::Null,
    };
    let s = |o: &Option<String>| match o {
        Some(v) => Json::str(v),
        None => Json::Null,
    };
    let st = |o: Option<&'static str>| o.map_or(Json::Null, Json::str);
    Json::obj_with(NullMode::Write)
        .put("numero", r.numero.map_or(Json::Null, Json::int))
        .put("cAtivSN", s(&r.c_ativ))
        .put("anexoAplicado", s(&r.anexo))
        .put("tipoAliquota", st(r.tipo))
        .put("regraAliquota", st(r.regra))
        .put("pIBSSN", plano(&r.p_ibs))
        .put("pCBSSN", plano(&r.p_cbs))
        .put("motivo", Json::str(r.motivo))
        .put("avisos", Json::Arr(r.avisos.iter().map(|a| Json::str(a)).collect()))
        .build()
}

/// `ObservabilidadeSimplesDomain` em JSON: `oper`, `resolucaoAliquotas`, `objetos` (por `nObj`) e `total`.
fn montar(base: &str, oper: Json, resolucao: Option<Json>, procs: &[ItemProc]) -> Json {
    let mut ordem: Vec<usize> = (0..procs.len()).collect();
    ordem.sort_by_key(|i| procs[*i].nobj);
    let objetos: Vec<Json> = ordem.iter().map(|i| objeto_json(base, &procs[*i])).collect();
    let tribs: Vec<&Trib> = ordem.iter().filter_map(|i| procs[*i].trib.as_ref()).collect();
    Json::obj().put("oper", oper).opt("resolucaoAliquotas", resolucao).put("objetos", Json::Arr(objetos)).opt("total", calculo::total_json(&tribs)).build()
}

fn parametrizacao_regime(op: &OpIn, data: &str) -> ErroDet {
    erro_global(
        &cod::PARAMETRIZACAO_INDISPONIVEL,
        "CRT",
        ["Não há parametrização de regime de apuração do Simples Nacional vigente para CRT=", txt(&op.crt), " e tpRegimeIBSCBS=", txt(&op.tp_regime), " na data '", data, "'."].concat(),
    )
}

fn compra_gov_sem_vigencia(data: &str) -> ErroDet {
    erro_global(
        &cod::COMPRA_GOV_SEM_VIGENCIA,
        "tpEnteGov",
        ["Não há parametrização de transição de compra governamental vigente para a data '", data, "'."].concat(),
    )
}

/// `POST /observabilidade/simples-nacional`.
pub fn classico(d: &Dados, op: &OpIn, base: &str) -> R<Json> {
    let mut erros = Vec::new();
    globais_id_versao(op, &mut erros);
    let data = erro_data(&mut erros, &op.data);
    escopo_classico(d, op, &data, &mut erros)?;
    valida_tp_ente_gov(op, &mut erros);
    itens_vazios(op, &mut erros);
    if !erros.is_empty() {
        return Err(Fim::Erros(erros));
    }
    let data = data.unwrap_or_default();
    let crt = inteiro(&op.crt).unwrap_or(0);
    let (crt_b, tp_b) = match crt {
        1 => (1, None),
        2 => (2, None),
        _ => (3, Some(2)),
    };
    let regime = match repo::regime(d, "CRT", Some(crt_b), tp_b, None, None, &data)? {
        Some(r) => r,
        None => return Err(Fim::Erros(vec![parametrizacao_regime(op, &data)])),
    };
    let tp_ente = inteiro(&op.tp_ente_gov);
    let mut fator = None;
    if tp_ente.is_some_and(|t| t != 1) {
        fator = Some(repo::fator_transicao(d, &data)?.ok_or_else(|| Fim::Erros(vec![compra_gov_sem_vigencia(&data)]))?);
    }
    let tp_doc = inteiro(&op.tp_doc).unwrap_or(0);
    let documento = repo::tipo_dfe_calculo(d, tp_doc, &data)?;
    let sigla = match &documento {
        Some(doc) => repo::sigla_vigente(d, doc.tpdf_id, &data)?,
        None => None,
    };
    let permite = match &documento {
        Some(doc) => repo::permite_ncm_zero(d, doc.tpdf_id, &data)?,
        None => false,
    };
    let ctx = Ctx {
        d,
        data: &data,
        tp_doc,
        regime: &regime,
        tp_ente,
        fator,
        vocab: None,
        normalizar_c_ativ: false,
        admite_is: true,
        casas: None,
        sigla,
        permite_ncm_zero: permite,
    };
    let itens = op.itens.as_deref().unwrap_or(&[]);
    // Java: o `item.numero()` de um elemento nulo lança NPE ao montar a lista, antes de processar qualquer item.
    if itens.iter().any(|i| i.nulo) {
        return Err(Fim::Falha(Falha::sistema("Cannot invoke \"br.gov.serpro.rtc.api.simplesnacional.model.input.ItemSimplesInput.numero()\" because \"item\" is null")));
    }
    let mut procs = Vec::with_capacity(itens.len());
    for (i, it) in itens.iter().enumerate() {
        procs.push(processar_item(&ctx, it, i, &Resolv::Classico(it))?);
    }
    Ok(montar(base, oper_json(op, None, false), None, &procs))
}

// ---- não assistido ----

fn proibido(valor: &Option<String>, campo: &str, documento: &str, erros: &mut Vec<ErroDet>) {
    if nao_branco(valor) {
        erros.push(erro_global(
            &cod::CAMPO_REGIME_PROIBIDO,
            campo,
            ["O campo ", campo, " não pertence ao vocabulário de regime do ", documento, ", recebido: '", txt(valor), "'."].concat(),
        ));
    }
}

fn regime_crt(op: &OpIn, erros: &mut Vec<ErroDet>) {
    let crt = match inteiro(&op.crt) {
        Some(c @ 1..=4) => c,
        _ => {
            erros.push(erro_global(
                &cod::CRT_INVALIDO,
                "CRT",
                ["O Código de Regime Tributário (CRT) é obrigatório e deve ser 1, 2, 3 ou 4, recebido: '", txt(&op.crt), "'."].concat(),
            ));
            return;
        }
    };
    if !nao_branco(&op.tp_regime) {
        return;
    }
    let tp = match inteiro(&op.tp_regime) {
        Some(t @ 1..=2) => t,
        _ => {
            erros.push(erro_global(
                &cod::TPREGIMEIBSCBS_INVALIDO,
                "tpRegimeIBSCBS",
                ["Tipo de regime de apuração do IBS/CBS inválido, recebido: '", txt(&op.tp_regime), "' (esperado 1 ou 2)."].concat(),
            ));
            return;
        }
    };
    let inc = |m: String| erro_global(&cod::TPREGIMEIBSCBS_INCOMPATIVEL, "tpRegimeIBSCBS", m);
    if crt == 4 {
        erros.push(inc(if tp == 2 {
            "CRT=4 (MEI) não admite tpRegimeIBSCBS algum (regras C21a-10 e C21a-30 da NT 2026.005).".to_string()
        } else {
            "CRT=4 (MEI) não admite tpRegimeIBSCBS algum (regra C21a-30 da NT 2026.005).".to_string()
        }));
    } else if (crt == 1 || crt == 2) && tp == 2 {
        erros.push(inc(["CRT=", &crt.to_string(), " não admite tpRegimeIBSCBS=2 (regra C21a-10 da NT 2026.005)."].concat()));
    } else if crt == 3 && tp == 1 {
        erros.push(inc("CRT=3 não admite tpRegimeIBSCBS=1 (regra C21a-20 da NT 2026.005).".to_string()));
    }
}

fn campo_nfse(valor: &Option<String>, campo: &str, op_simp: i64, cod: &'static Cod, regra: &str, erros: &mut Vec<ErroDet>) {
    let optante = op_simp == 3 || op_simp == 4;
    if nao_branco(valor) {
        let v = inteiro(valor);
        if !matches!(v, Some(1..=3)) {
            erros.push(erro_global(cod, campo, ["O ", campo, " deve ser 1, 2 ou 3, recebido: '", txt(valor), "'."].concat()));
        } else if !optante {
            let extra = if campo == escolha::CAMPO_REGAPTRIBSN { " (regra E0162 da NFS-e)" } else { "" };
            erros.push(erro_global(cod, campo, ["O ", campo, " não pode ser informado com opSimpNac=", &op_simp.to_string(), " (não optante ou MEI)", extra, "."].concat()));
        }
    } else if optante {
        erros.push(erro_global(cod, campo, ["O ", campo, " é obrigatório com opSimpNac=", &op_simp.to_string(), " (", regra, ")."].concat()));
    }
}

fn regime_nfse(op: &OpIn, erros: &mut Vec<ErroDet>) {
    let o = match inteiro(&op.op_simp_nac) {
        Some(o @ 1..=4) => o,
        _ => {
            erros.push(erro_global(
                &cod::OPSIMPNAC_INVALIDO,
                "opSimpNac",
                ["A situação perante o Simples Nacional (opSimpNac) é obrigatória na NFS-e e deve ser 1, 2, 3 ou 4, recebido: '", txt(&op.op_simp_nac), "'."].concat(),
            ));
            return;
        }
    };
    campo_nfse(&op.reg_ap_ibscbs, escolha::CAMPO_REGAPIBSCBSSN, o, &cod::REGAPIBSCBSSN_INVALIDO, "regra 313 da NFS-e", erros);
    campo_nfse(&op.reg_ap_trib, escolha::CAMPO_REGAPTRIBSN, o, &cod::REGAPTRIBSN_INVALIDO, "regra E0166 da NFS-e, estendida pela NT 009", erros);
}

fn fora_do_escopo(nfse: bool, crt: Option<i64>, tp: Option<i64>, op_simp: Option<i64>, reg: Option<i64>, data: &str) -> ErroDet {
    let n = |o: Option<i64>| o.map_or("null".to_string(), |v| v.to_string());
    let (campo, motivo) = if nfse {
        let m = match op_simp {
            Some(1) => "prestador não optante pelo Simples Nacional (opSimpNac=1)".to_string(),
            Some(2) => "MEI (opSimpNac=2) está fora do cálculo do IBS e da CBS pelo Simples Nacional".to_string(),
            _ => ["não há enquadramento vigente na data '", data, "' para opSimpNac=", &n(op_simp), " e regApIBSCBSSN=", &n(reg)].concat(),
        };
        ("opSimpNac", m)
    } else {
        let m = if crt == Some(4) {
            "MEI (CRT=4) está fora do Evento de Tributação do Simples Nacional".to_string()
        } else if crt == Some(3) && tp.is_none() {
            "CRT=3 sem tpRegimeIBSCBS=2 (regime normal puro) não é Simples Nacional".to_string()
        } else {
            ["não há enquadramento vigente na data '", data, "' para ", &descrever_regime(false, crt, tp, op_simp, reg)].concat()
        };
        ("CRT", m)
    };
    erro_global(&cod::OPERACAO_FORA_ESCOPO, campo, ["Operação fora do escopo do cálculo do Simples Nacional: ", &motivo, "."].concat())
}

fn descrever_regime(nfse: bool, crt: Option<i64>, tp: Option<i64>, op_simp: Option<i64>, reg: Option<i64>) -> String {
    let n = |o: Option<i64>| o.map_or("null".to_string(), |v| v.to_string());
    if nfse {
        return ["opSimpNac=", &n(op_simp), ", regApIBSCBSSN=", &n(reg)].concat();
    }
    match tp {
        None => ["CRT=", &n(crt)].concat(),
        Some(_) => ["CRT=", &n(crt), ", tpRegimeIBSCBS=", &n(tp)].concat(),
    }
}

// Java: SimplesNacionalNaoAssistidoService.FonteRequisicao.obter
fn linha_da_requisicao(op: &OpIn) -> Result<Linha, Vec<ErroDet>> {
    let a = match &op.aliquotas {
        Some(a) => a,
        None => {
            return Err(vec![erro_global(
                &cod::ALIQUOTAS_EFETIVAS_AUSENTES,
                "aliquotasEfetivas",
                "A linha de alíquotas efetivas do contribuinte (aliquotasEfetivas) é obrigatória no cálculo não assistido quando o regime calcula tributos.".to_string(),
            )])
        }
    };
    let mut erros: Vec<ErroDet> = Vec::new();
    let mut par = |p_cbs: &Option<String>, p_ibs: &Option<String>, caminho: &str| -> Par {
        let mut conv = |v: &Option<String>, campo: &str, cod: &'static Cod| match aliquota_da_linha(v, ["#/aliquotasEfetivas/", caminho, "/", campo].concat(), cod) {
            Ok(x) => x,
            Err(e) => {
                erros.push(e);
                None
            }
        };
        let c = conv(p_cbs, "pCBSSN", &cod::ALIQUOTA_CBS_INVALIDA);
        let i = conv(p_ibs, "pIBSSN", &cod::ALIQUOTA_IBS_INVALIDA);
        Par { p_cbs: c, p_ibs: i }
    };
    let nomes = ["anexoI", "anexoII", "anexoIII", "anexoIV", "anexoV"];
    let mut anexos: [Option<AnexoAliq>; 5] = [None, None, None, None, None];
    for (i, nome) in nomes.iter().enumerate() {
        if let Some(x) = &a.anexos[i] {
            let principal = par(&x.par.p_cbs, &x.par.p_ibs, nome);
            let sem = match &x.sem_redistribuicao {
                Some(s) if nao_branco(&s.p_cbs) || nao_branco(&s.p_ibs) => Some(par(&s.p_cbs, &s.p_ibs, &[nome, "/semRedistribuicaoISS"].concat())),
                _ => None,
            };
            anexos[i] = Some(AnexoAliq { par: principal, sem });
        }
    }
    if !erros.is_empty() {
        return Err(erros);
    }
    Ok(Linha { fator_r: a.fator_r, impedimento: a.impedimento_sublimite == Some(true), anexos })
}

/// `POST /observabilidade/simples-nacional/nao-assistido`.
pub fn nao_assistido(d: &Dados, op: &OpIn, base: &str) -> R<Json> {
    let mut erros = Vec::new();
    // validarCamposGlobais
    globais_id_versao(op, &mut erros);
    let data = erro_data(&mut erros, &op.data);
    valida_tp_ente_gov(op, &mut erros);
    itens_vazios(op, &mut erros);
    // validarDocumento
    let mut documento = None;
    if !nao_branco(&op.tp_doc) {
        erros.push(erro_global(&cod::TPDOC_AUSENTE, "tpDoc", "O tipo de documento fiscal (tpDoc) é obrigatório e não foi informado.".to_string()));
    } else {
        let tp = inteiro(&op.tp_doc);
        match (tp, &data) {
            (Some(t), Some(dt)) if repo::tp_doc_sem_tratamento(d, t, dt)? => erros.push(erro_global(
                &cod::TPDOC_NAO_SUPORTADO,
                "tpDoc",
                ["Tipo de documento fiscal (tpDoc) de código ", &t.to_string(), " ainda não possui tratamento implementado no cálculo do Simples Nacional."].concat(),
            )),
            (None, _) => erros.push(tp_doc_nao_suportado(op)),
            (Some(_), None) => {}
            (Some(t), Some(dt)) => match repo::tipo_dfe_calculo(d, t, dt)? {
                Some(doc) => documento = Some(doc),
                None => erros.push(tp_doc_nao_suportado(op)),
            },
        }
    }
    if let Some(doc) = &documento {
        let nfse = doc.vocabulario.as_deref() == Some("NFSE");
        if nfse {
            proibido(&op.crt, "CRT", "NFS-e", &mut erros);
            proibido(&op.tp_regime, "tpRegimeIBSCBS", "NFS-e", &mut erros);
            regime_nfse(op, &mut erros);
        } else {
            proibido(&op.op_simp_nac, "opSimpNac", "documento com CRT", &mut erros);
            proibido(&op.reg_ap_ibscbs, "regApIBSCBSSN", "documento com CRT", &mut erros);
            proibido(&op.reg_ap_trib, "regApTribSN", "documento com CRT", &mut erros);
            regime_crt(op, &mut erros);
        }
        if let (Some(m), Some(l)) = (doc.max_itens, &op.itens) {
            if l.len() as i64 > m {
                let q = if m == 1 { "exatamente 1 item".to_string() } else { ["no máximo ", &m.to_string(), " itens"].concat() };
                erros.push(erro_global(
                    &cod::QUANTIDADE_ITENS_INVALIDA,
                    "itens",
                    ["O documento ", trim_java(txt(&op.tp_doc)), " admite ", &q, ", recebidos ", &l.len().to_string(), "."].concat(),
                ));
            }
        }
    }
    let documento = match documento {
        Some(doc) if erros.is_empty() => doc,
        _ => return Err(Fim::Erros(erros)),
    };
    let data = data.unwrap_or_default();
    let nfse = documento.vocabulario.as_deref() == Some("NFSE");
    let vocab = documento.vocabulario.clone().unwrap_or_default();
    let sigla = repo::sigla_vigente(d, documento.tpdf_id, &data)?;
    let permite = repo::permite_ncm_zero(d, documento.tpdf_id, &data)?;
    let (crt, tp, os, rg, rt) = (inteiro(&op.crt), inteiro(&op.tp_regime), inteiro(&op.op_simp_nac), inteiro(&op.reg_ap_ibscbs), inteiro(&op.reg_ap_trib));
    let regime = match repo::regime(d, &vocab, crt, tp, os, rg, &data)? {
        Some(r) => r,
        None => return Err(Fim::Erros(vec![fora_do_escopo(nfse, crt, tp, os, rg, &data)])),
    };
    let calcula = regime.calcula == Some(true);
    let tp_ente = inteiro(&op.tp_ente_gov);
    let mut fator = None;
    if tp_ente.is_some_and(|t| t != 1) {
        fator = Some(repo::fator_transicao(d, &data)?.ok_or_else(|| Fim::Erros(vec![compra_gov_sem_vigencia(&data)]))?);
    }
    let linha = if calcula { Some(linha_da_requisicao(op).map_err(Fim::Erros)?) } else { None };
    let situacoes = if calcula { repo::situacoes(d, &data)? } else { Vec::new() };
    // avisos da operação
    let mut avisos: Vec<String> = Vec::new();
    if let Some(l) = &linha {
        let gera = regime.gera_ibs == Some(true);
        if gera == l.impedimento {
            avisos.push(
                [
                    "Regime de apuração ", &regime.codigo, " (", &descrever_regime(nfse, crt, tp, os, rg), ") diverge do indicador de impedimento por sublimite da linha de alíquotas (",
                    if l.impedimento { "true" } else { "false" }, ")",
                ]
                .concat(),
            );
        }
    }
    if rg == Some(2) && rt == Some(1) {
        avisos.push("regApIBSCBSSN 2 (excesso de sublimite) com regApTribSN 1: incoerente — quem excede o sublimite tem o ISS fora do Simples Nacional".to_string());
    }
    let ctx = Ctx {
        d,
        data: &data,
        tp_doc: inteiro(&op.tp_doc).unwrap_or(0),
        regime: &regime,
        tp_ente,
        fator,
        vocab: Some(&vocab),
        normalizar_c_ativ: true,
        admite_is: documento.admite_is == Some(true),
        casas: documento.casas,
        sigla,
        permite_ncm_zero: permite,
    };
    let mut fatos: Fatos = Vec::new();
    escolha::colocar(&mut fatos, escolha::CAMPO_CRT, crt);
    escolha::colocar(&mut fatos, escolha::CAMPO_REGAPIBSCBSSN, rg);
    escolha::colocar(&mut fatos, escolha::CAMPO_REGAPTRIBSN, rt);
    let na = linha.as_ref().map(|l| NaCtx { nfse, linha: l, fatos_op: fatos.clone(), situacoes: &situacoes });
    let vazio = ItemIn::default();
    let itens: Vec<&ItemIn> = op.itens.as_deref().unwrap_or(&[]).iter().map(|i| if i.nulo { &vazio } else { i }).collect();
    let mut procs = Vec::with_capacity(itens.len());
    for (i, it) in itens.iter().enumerate() {
        let r = match &na {
            Some(n) => Resolv::Na(it, n),
            None => Resolv::Nenhum,
        };
        procs.push(processar_item(&ctx, it, i, &r)?);
    }
    let resolucao = linha.as_ref().map(|l| {
        Json::obj_with(NullMode::Write)
            .put("fatorR", l.fator_r.map_or(Json::Null, Json::Bool))
            .put("indSublimite", Json::Bool(l.impedimento))
            .put("itens", Json::Arr(procs.iter().filter_map(|p| p.resolucao.as_ref()).map(resolucao_item_json).collect()))
            .put("avisos", Json::Arr(avisos.iter().map(|a| Json::str(a)).collect()))
            .build()
    });
    Ok(montar(base, oper_json(op, Some(&regime), true), resolucao, &procs))
}
