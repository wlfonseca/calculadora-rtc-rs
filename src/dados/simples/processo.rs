//! Processamento de um item (`ProcessadorItemSimples`): validações, tipo de receita, atividade, alíquotas e cálculo.

use super::calculo::{self, Estado, Insumo, Motivo, Trib};
use super::cod::{self, Cod};
use super::entrada::ItemIn;
use super::escolha::{self, CamposIss, Fatos, Linha};
use super::repo::{self, Atividade, Regime, Situacao, TipoReceita};
use super::util::{branco, formato_decimal, informado, trim_java};
use super::super::erro::Falha;
use super::super::nomenc;
use super::super::param::normalizar_sigla;
use super::super::regular;
use super::super::Dados;
use crate::decimal::Decimal;

const DESC_ALIQUOTA: &str = "até 3 dígitos inteiros e até 34 casas decimais, sem notação científica (ex.: 1.6839)";
const DESC_VALOR: &str = "até 13 dígitos inteiros e até 2 casas decimais, sem notação científica (ex.: 1000.00)";

/// `ErroDetalhe` (type, title, code, pointer, detail).
pub struct ErroDet {
    pub cod: &'static Cod,
    pub pointer: String,
    pub detail: Option<String>,
}

/// `ErroGlobalSimples.de`: ponteiro `#/campo`.
pub fn erro_global(cod: &'static Cod, campo: &str, detail: String) -> ErroDet {
    ErroDet { cod, pointer: ["#/", campo].concat(), detail: Some(detail) }
}

/// `ItemCollectorSimples`.
pub struct Coletor {
    index: usize,
    pub estado: Estado,
    pub erros: Vec<ErroDet>,
}

impl Coletor {
    fn novo(index: usize) -> Coletor {
        Coletor { index, estado: Estado::Calculado, erros: Vec::new() }
    }

    fn ponteiro(&self, campo: Option<&str>) -> String {
        match campo {
            None => ["#/itens/", &self.index.to_string()].concat(),
            Some(c) => ["#/itens/", &self.index.to_string(), "/", c].concat(),
        }
    }

    pub fn validacao(&mut self, cod: &'static Cod, campo: Option<&str>, detail: String) {
        if self.estado == Estado::Calculado {
            self.estado = Estado::Inconsistencia;
        }
        let pointer = self.ponteiro(campo);
        self.erros.push(ErroDet { cod, pointer, detail: Some(detail) });
    }

    fn no_ponteiro(&mut self, cod: &'static Cod, pointer: String, detail: String) {
        if self.estado == Estado::Calculado {
            self.estado = Estado::Inconsistencia;
        }
        self.erros.push(ErroDet { cod, pointer, detail: Some(detail) });
    }

    fn nao_implementado(&mut self, cod: &'static Cod, campo: &str, detail: String) {
        self.estado = Estado::NaoImplementado;
        let pointer = self.ponteiro(Some(campo));
        self.erros.push(ErroDet { cod, pointer, detail: Some(detail) });
    }

    fn falha_tecnica(&mut self, mensagem: Option<String>) {
        self.estado = Estado::Falha;
        let pointer = self.ponteiro(None);
        self.erros.push(ErroDet { cod: &cod::FALHA_TECNICA, pointer, detail: mensagem });
    }

    fn tem_erros(&self) -> bool {
        !self.erros.is_empty()
    }
}

/// `ContextoItemSimples`.
pub struct Ctx<'a> {
    pub d: &'a Dados,
    pub data: &'a str,
    pub tp_doc: i64,
    pub regime: &'a Regime,
    pub tp_ente: Option<i64>,
    pub fator: Option<Decimal>,
    pub vocab: Option<&'a str>,
    pub normalizar_c_ativ: bool,
    pub admite_is: bool,
    pub casas: Option<i64>,
    pub sigla: Option<String>,
    pub permite_ncm_zero: bool,
}

/// Dados da NFS-e/não assistido que o resolvedor de alíquotas precisa.
pub struct NaCtx<'a> {
    pub nfse: bool,
    pub linha: &'a Linha,
    pub fatos_op: Fatos,
    pub situacoes: &'a [Situacao],
}

pub enum Resolv<'a> {
    /// Sem alíquotas (regime que não calcula tributos).
    Nenhum,
    Classico(&'a ItemIn),
    Na(&'a ItemIn, &'a NaCtx<'a>),
}

/// `ResolucaoAliquotaItemDomain`.
pub struct ResolItem {
    pub numero: Option<i64>,
    pub c_ativ: Option<String>,
    pub anexo: Option<String>,
    pub tipo: Option<&'static str>,
    pub regra: Option<&'static str>,
    pub p_ibs: Option<Decimal>,
    pub p_cbs: Option<Decimal>,
    pub motivo: &'static str,
    pub avisos: Vec<String>,
}

struct Aliquotas {
    p_ibs: Option<Decimal>,
    p_cbs: Option<Decimal>,
    nao_calcular: bool,
    resolucao: Option<ResolItem>,
}

pub struct ItemProc {
    pub nobj: i64,
    pub estado: Estado,
    pub motivo: Option<Motivo>,
    pub trib: Option<Trib>,
    pub erros: Vec<ErroDet>,
    pub resolucao: Option<ResolItem>,
}

struct Ativ {
    c_ativ: Option<String>,
    atividade: Option<Atividade>,
    admissivel: bool,
}

// Java: ProcessadorItemSimples.converterNoFormato
fn converter(valor: &str, int_max: usize, frac_max: usize, desc: &str, col: &mut Coletor, campo: &str, cod: &'static Cod) -> Option<Decimal> {
    let texto = trim_java(valor);
    if formato_decimal(texto, int_max, frac_max) {
        return Decimal::parse(texto).ok();
    }
    let negativo = texto.strip_prefix('-').is_some_and(|r| formato_decimal(r, int_max, frac_max));
    let msg = if negativo {
        ["O valor não pode ser negativo, recebido: '", valor, "'."].concat()
    } else {
        ["O valor não é um número decimal válido, recebido: '", valor, "'. Informe ", desc, "."].concat()
    };
    col.validacao(cod, Some(campo), msg);
    None
}

fn validar_decimal(valor: &Option<String>, col: &mut Coletor, campo: &str, ausente: &'static Cod, invalido: &'static Cod) -> Option<Decimal> {
    match valor {
        Some(v) if !branco(v) => converter(v, 13, 2, DESC_VALOR, col, campo, invalido),
        _ => {
            col.validacao(ausente, Some(campo), "O campo é obrigatório e não foi informado.".to_string());
            None
        }
    }
}

// Java: ProcessadorItemSimples.validarAliquota
pub fn validar_aliquota(valor: &Option<String>, exigida: bool, col: &mut Coletor, campo: &str, ausente: &'static Cod, invalido: &'static Cod) -> Option<Decimal> {
    match valor {
        Some(v) if !branco(v) => converter(v, 3, 34, DESC_ALIQUOTA, col, campo, invalido),
        _ => {
            if exigida {
                col.validacao(ausente, Some(campo), "A alíquota é exigida para o cálculo do item e não foi informada.".to_string());
            }
            None
        }
    }
}

/// Alíquota informada na linha do contribuinte (`aliquotasEfetivas`): devolve o valor ou o erro de formato.
pub fn aliquota_da_linha(valor: &Option<String>, pointer: String, cod: &'static Cod) -> Result<Option<Decimal>, ErroDet> {
    let v = match valor {
        Some(v) if !branco(v) => v,
        _ => return Ok(None),
    };
    let texto = trim_java(v);
    if formato_decimal(texto, 3, 34) {
        return Ok(Decimal::parse(texto).ok());
    }
    let negativo = texto.strip_prefix('-').is_some_and(|r| formato_decimal(r, 3, 34));
    let msg = if negativo {
        ["O valor não pode ser negativo, recebido: '", v, "'."].concat()
    } else {
        ["O valor não é um número decimal válido, recebido: '", v, "'. Informe ", DESC_ALIQUOTA, "."].concat()
    };
    Err(ErroDet { cod, pointer, detail: Some(msg) })
}

fn is_nao_admitido(valor: &Option<String>, col: &mut Coletor) {
    let v = match valor {
        Some(v) if !branco(v) => v,
        _ => return,
    };
    if let Some(c) = converter(v, 13, 2, DESC_VALOR, col, "valorImpostoSeletivo", &cod::IS_INVALIDO) {
        if c.signum() != 0 {
            col.validacao(
                &cod::IS_NAO_ADMITIDO,
                Some("valorImpostoSeletivo"),
                ["O documento não tem Imposto Seletivo: o valor deve ser zero ou não ser informado, recebido: '", v, "'."].concat(),
            );
        }
    }
}

// Java: ProcessadorItemSimples.normalizarCAtivSN
pub fn normalizar_c_ativ(c: &Option<String>, completar_zero: bool) -> Option<String> {
    let v = match c {
        Some(v) if !branco(v) => trim_java(v),
        _ => return None,
    };
    if completar_zero && v.len() == 1 && v.as_bytes()[0].is_ascii_digit() {
        Some(["0", v].concat())
    } else {
        Some(v.to_string())
    }
}

fn vazio(o: &Option<String>) -> bool {
    o.as_deref().map_or(true, |s| s.is_empty())
}

fn so_digitos(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|c| c.is_ascii_digit())
}

/// Resultado do registro de uma exceção de nomenclatura: código, campo e mensagem; `None` = falha técnica.
fn registrar_nomenclatura(col: &mut Coletor, cod: &'static Cod, campo: Option<&str>, msg: String) {
    col.validacao(cod, campo, msg);
}

// Java: ValidacaoNomenclaturaAdapter.validarEstrutural
fn validar_estrutural(d: &Dados, ncm: &Option<String>, nbs: &Option<String>, data: &str, col: &mut Coletor) -> Result<bool, Falha> {
    if !vazio(ncm) && !vazio(nbs) {
        registrar_nomenclatura(col, &cod::NCM_NBS_SIMULTANEOS, Some("ncm"), "Não é permitido informar NCM e NBS simultaneamente para um item".to_string());
        return Ok(false);
    }
    if let Some(n) = ncm.as_deref().filter(|s| !s.is_empty()) {
        if !so_digitos(n, 8) {
            registrar_nomenclatura(col, &cod::NOMENCLATURA_FORMATO_INVALIDO, Some("ncm"), "O NCM deve conter exclusivamente 8 dígitos ASCII, sem espaços ou símbolos.".to_string());
            return Ok(false);
        }
    }
    if let Some(n) = nbs.as_deref().filter(|s| !s.is_empty()) {
        if !so_digitos(n, 9) {
            registrar_nomenclatura(col, &cod::NOMENCLATURA_FORMATO_INVALIDO, Some("nbs"), "O NBS deve conter exclusivamente 9 dígitos ASCII, sem espaços ou símbolos.".to_string());
            return Ok(false);
        }
    }
    if let Some(n) = ncm.as_deref().filter(|s| !s.is_empty()) {
        if !nomenc::existe_ncm(d, n, data)? {
            registrar_nomenclatura(col, &cod::NCM_NAO_ENCONTRADO, Some("ncm"), ["NCM de código ", n, " não encontrada para a data ", data].concat());
            return Ok(false);
        }
    }
    if let Some(n) = nbs.as_deref().filter(|s| !s.is_empty()) {
        if !nomenc::existe_nbs(d, n, data)? {
            registrar_nomenclatura(col, &cod::NBS_NAO_ENCONTRADO, Some("nbs"), ["NBS de código ", n, " não encontrada para a data ", data].concat());
            return Ok(false);
        }
    }
    Ok(true)
}

// Java: ValidacaoNomenclaturaAdapter.validarPorClassificacao
fn validar_por_classificacao(ctx: &Ctx, ncm: &Option<String>, nbs: &Option<String>, cl: Option<&repo::Classif>, estrutura_ok: bool, col: &mut Coletor) {
    let cl = match cl {
        Some(c) if estrutura_ok && !col.tem_erros() => c,
        _ => return,
    };
    let sigla = match &ctx.sigla {
        Some(s) => normalizar_sigla(s),
        None => {
            col.falha_tecnica(Some("Sigla TIPO_DFE ausente para o documento habilitado na data".to_string()));
            return;
        }
    };
    if let Err((reg, msg)) = regular::nomenclatura_dfe(ctx.d, ctx.data, &sigla, cl.id, &cl.codigo, ncm, nbs) {
        let ncm_campo = if !vazio(ncm) {
            Some("ncm")
        } else if !vazio(nbs) {
            Some("nbs")
        } else {
            None
        };
        match reg {
            "REG-011" => col.validacao(&cod::NCM_NAO_APLICAVEL, Some("ncm"), msg),
            "REG-012" => col.validacao(&cod::NBS_NAO_APLICAVEL, Some("nbs"), msg),
            "REG-015" => col.validacao(&cod::NCM_INCOMPLETO, Some("ncm"), msg),
            "REG-016" => col.validacao(&cod::NBS_INCOMPLETO, Some("nbs"), msg),
            "REG-030" => col.validacao(&cod::NOMENCLATURA_INCOMPATIVEL, ncm_campo, msg),
            "REG-033" => col.validacao(&cod::NOMENCLATURA_OBRIGATORIA, None, msg),
            _ => col.falha_tecnica(Some(msg)),
        }
    }
}

// Java: ProcessadorItemSimples.cClassTribNaoImplementado
fn class_nao_implementada(ctx: &Ctx, c: &Option<String>, col: &mut Coletor) -> Result<bool, Falha> {
    let c = match c {
        Some(c) if !branco(c) => trim_java(c),
        _ => return Ok(false),
    };
    if repo::tratamentos_nao_implementados(ctx.d, c, ctx.data)? == 0 {
        return Ok(false);
    }
    col.nao_implementado(
        &cod::CCLASSTRIB_NAO_IMPLEMENTADO,
        "cClassTrib",
        ["A classificação tributária '", c, "' ainda não possui tratamento implementado no cálculo do Simples Nacional na data '", ctx.data, "'. Essa funcionalidade está prevista no roadmap e será disponibilizada em versão futura."].concat(),
    );
    Ok(true)
}

// Java: ProcessadorItemSimples.resolverTipoReceitaBruta
fn resolver_tipo_receita(ctx: &Ctx, c: &Option<String>, col: &mut Coletor) -> Result<Option<(repo::Classif, Option<TipoReceita>)>, Falha> {
    let c = match c {
        Some(c) if !branco(c) => trim_java(c),
        _ => {
            col.validacao(&cod::CCLASSTRIB_AUSENTE, Some("cClassTrib"), "O código de classificação tributária (cClassTrib) é obrigatório e não foi informado.".to_string());
            return Ok(None);
        }
    };
    let cl = match repo::classificacao(ctx.d, c, ctx.data)? {
        Some(x) => x,
        None => {
            col.validacao(
                &cod::CCLASSTRIB_DESCONHECIDO,
                Some("cClassTrib"),
                ["O cClassTrib '", c, "' não existe ou não está vigente na data '", ctx.data, "': o tpRBSN não pôde ser determinado."].concat(),
            );
            return Ok(None);
        }
    };
    if repo::class_vinculos_tpdoc(ctx.d, c, ctx.tp_doc, ctx.data)? == 0 {
        col.validacao(
            &cod::CCLASSTRIB_INCOMPATIVEL_TPDOC,
            Some("cClassTrib"),
            ["O cClassTrib '", c, "' não é admissível para o tipo de documento fiscal ", &ctx.tp_doc.to_string(), "."].concat(),
        );
        return Ok(None);
    }
    let tipo = repo::tipo_receita(ctx.d, cl.tp_rbsn, ctx.vocab, ctx.data)?;
    if tipo.is_none() {
        col.validacao(
            &cod::PARAMETRIZACAO_INDISPONIVEL,
            Some("cClassTrib"),
            ["Não há parametrização de efeito vigente para o tipo de receita bruta tpRBSN=", &cl.tp_rbsn.to_string(), " na data '", ctx.data, "'."].concat(),
        );
    }
    Ok(Some((cl, tipo)))
}

// Java: ProcessadorItemSimples.validarCAtivSN
fn validar_c_ativ(ctx: &Ctx, c: &Option<String>, tipo: Option<&TipoReceita>, col: &mut Coletor) -> Result<Ativ, Falha> {
    let codigo = match normalizar_c_ativ(c, ctx.normalizar_c_ativ) {
        Some(c) => c,
        None => return Ok(Ativ { c_ativ: None, atividade: None, admissivel: false }),
    };
    let a = match repo::atividade(ctx.d, &codigo, ctx.data)? {
        Some(a) => a,
        None => return Ok(Ativ { c_ativ: Some(codigo), atividade: None, admissivel: false }),
    };
    if repo::atividade_vinculos_tpdoc(ctx.d, a.id, ctx.tp_doc, ctx.data)? == 0 {
        return Ok(Ativ { c_ativ: Some(codigo), atividade: Some(a), admissivel: false });
    }
    if a.nao_tributavel == Some(true) && tipo.is_some_and(|t| t.vedado_nao_tributavel == Some(true)) {
        let tp = tipo.map_or(0, |t| t.codigo);
        col.validacao(
            &cod::CATIVSN_INCOMPATIVEL_CCLASSTRIB,
            Some("cAtivSN"),
            ["O código de atividade '", &codigo, "' (Operações não Tributáveis) é incompatível com cClassTrib de tpRBSN=", &tp.to_string(), "."].concat(),
        );
    }
    Ok(Ativ { c_ativ: Some(codigo), atividade: Some(a), admissivel: true })
}

/// `ProcessadorItemSimples.motivoNaoCalculo`.
fn motivo_nao_calculo(a: &Ativ, al: &Aliquotas, ctx: &Ctx) -> Option<Motivo> {
    let c = match &a.c_ativ {
        None => return Some(calculo::motivo_cativsn_ausente()),
        Some(c) => c,
    };
    if a.atividade.is_none() {
        return Some(calculo::motivo_cativsn_desconhecido(c));
    }
    if !a.admissivel {
        let doc = ctx.sigla.as_deref().unwrap_or("informado");
        return Some(calculo::motivo_inadmissivel(c, doc, ctx.tp_doc));
    }
    if al.nao_calcular {
        let anexo = al.resolucao.as_ref().and_then(|r| r.anexo.as_deref()).unwrap_or("aplicado");
        return Some(calculo::motivo_sem_aliquota(anexo));
    }
    None
}

fn sem_par(item: &ItemIn, c_ativ: Option<String>, motivo: &'static str) -> Aliquotas {
    Aliquotas {
        p_ibs: None,
        p_cbs: None,
        nao_calcular: false,
        resolucao: Some(ResolItem { numero: item.numero, c_ativ, anexo: None, tipo: None, regra: None, p_ibs: None, p_cbs: None, motivo, avisos: Vec::new() }),
    }
}

// Java: CalculoSimplesUnificadoService.resolvedor(...).resolver
fn resolver_na(ctx: &Ctx, item: &ItemIn, na: &NaCtx, a: &Ativ, cbs_exigida: bool, ibs_exigida: bool, col: &mut Coletor) -> Aliquotas {
    let c_ativ = a.c_ativ.clone();
    let atividade = match &a.atividade {
        Some(x) => x,
        None => return sem_par(item, c_ativ, "ATIVIDADE_DESCONHECIDA"),
    };
    let mut avisos: Vec<String> = Vec::new();
    let mut fatos = na.fatos_op.clone();
    if a.admissivel {
        let av = escolha::avaliar_campos_iss(na.nfse, atividade, &CamposIss { trib: &item.trib_iss, ret: &item.tp_ret_iss, bm: &item.tp_bm });
        for e in &av.erros {
            col.validacao(e.cod, Some(e.campo), e.detail.clone());
        }
        avisos.extend(av.avisos);
        escolha::colocar(&mut fatos, escolha::CAMPO_TRIBISSQN, av.trib);
        escolha::colocar(&mut fatos, escolha::CAMPO_TPRETISSQN, av.ret);
        escolha::colocar(&mut fatos, escolha::CAMPO_TPBM, av.bm);
    }
    let esc = escolha::escolher(atividade, a.admissivel, na.linha, &fatos, na.situacoes);
    let ponteiro_linha = |caminho: &str| ["#/aliquotasEfetivas/", caminho].concat();
    if esc.motivo == "FATOR_R_AUSENTE" {
        col.no_ponteiro(
            &cod::FATOR_R_AUSENTE,
            ponteiro_linha("fatorR"),
            ["O fatorR é exigido: a atividade ", c_ativ.as_deref().unwrap_or("null"), " é sujeita ao fator \"r\" (Anexo III ou V)."].concat(),
        );
    }
    if esc.sem_ausente {
        avisos.push(escolha::aviso_par_sem_ausente(esc.anexo.as_deref().unwrap_or("null")));
    }
    let p_cbs = esc.par.as_ref().and_then(|p| p.p_cbs.clone());
    let p_ibs = esc.par.as_ref().and_then(|p| p.p_ibs.clone());
    let nao_calcular = false;
    if let Some(caminho) = &esc.caminho {
        let anexo = esc.anexo.as_deref().unwrap_or("null");
        let regra = esc.regra.unwrap_or("null");
        let par = if esc.tipo == Some("SEM_REDISTRIBUICAO") && !esc.sem_ausente { "sem" } else { "com" };
        for (exigida, valor, cod, campo) in [(cbs_exigida, &p_cbs, &cod::ALIQUOTA_CBS_AUSENTE, "pCBSSN"), (ibs_exigida, &p_ibs, &cod::ALIQUOTA_IBS_AUSENTE, "pIBSSN")] {
            if !exigida || valor.is_some() {
                continue;
            }
            let detalhe = if esc.tipo == Some("PAR_UNICO") {
                ["A alíquota ", campo, " do anexo ", anexo, " é exigida para o cálculo do item e não está na linha de alíquotas."].concat()
            } else {
                ["A alíquota ", campo, " do anexo ", anexo, " (par ", par, " redistribuição do ISS, regra ", regra, ") é exigida para o cálculo do item e não está na linha de alíquotas."].concat()
            };
            col.no_ponteiro(cod, ponteiro_linha(&[caminho, "/", campo].concat()), detalhe);
        }
    }
    let _ = ctx;
    Aliquotas {
        p_ibs: p_ibs.clone(),
        p_cbs: p_cbs.clone(),
        nao_calcular,
        resolucao: Some(ResolItem { numero: item.numero, c_ativ, anexo: esc.anexo.clone(), tipo: esc.tipo, regra: esc.regra, p_ibs, p_cbs, motivo: esc.motivo, avisos }),
    }
}

fn nao_avaliado(r: &Resolv, ctx: &Ctx) -> Option<ResolItem> {
    match r {
        Resolv::Na(item, _) => {
            let c = normalizar_c_ativ(&item.c_ativ, true);
            let _ = ctx;
            sem_par(item, c, "ITEM_NAO_IMPLEMENTADO").resolucao
        }
        _ => None,
    }
}

// Java: ProcessadorItemSimples.processarItem
pub fn processar_item(ctx: &Ctx, item: &ItemIn, index: usize, resolv: &Resolv) -> Result<ItemProc, Falha> {
    let mut col = Coletor::novo(index);
    if item.numero.is_none() {
        col.validacao(&cod::NUMERO_AUSENTE, Some("numero"), "O número do item é obrigatório.".to_string());
    }
    let nobj_erro = item.numero.unwrap_or(index as i64 + 1);
    if class_nao_implementada(ctx, &item.c_class, &mut col)? {
        return Ok(ItemProc { nobj: nobj_erro, estado: col.estado, motivo: None, trib: None, erros: col.erros, resolucao: nao_avaliado(resolv, ctx) });
    }
    let ncm: Option<String> = if ctx.permite_ncm_zero && matches!(item.ncm.as_deref(), Some("00" | "00000000")) { None } else { item.ncm.clone() };
    let base = validar_decimal(&item.base, &mut col, "baseCalculo", &cod::BASE_AUSENTE, &cod::BASE_INVALIDA);
    let estrutura_ok = validar_estrutural(ctx.d, &ncm, &item.nbs, ctx.data, &mut col)?;
    let valor_is = if ctx.admite_is {
        validar_decimal(&item.valor_is, &mut col, "valorImpostoSeletivo", &cod::IS_INVALIDO, &cod::IS_INVALIDO)
    } else {
        is_nao_admitido(&item.valor_is, &mut col);
        None
    };
    let resolucao_class = resolver_tipo_receita(ctx, &item.c_class, &mut col)?;
    let (classif, tipo) = match resolucao_class {
        Some((c, t)) => (Some(c), t),
        None => (None, None),
    };
    validar_por_classificacao(ctx, &ncm, &item.nbs, classif.as_ref(), estrutura_ok, &mut col);
    let calcula = ctx.regime.calcula != Some(false);
    let mut ativ = Ativ { c_ativ: None, atividade: None, admissivel: false };
    let mut aliq = Aliquotas { p_ibs: None, p_cbs: None, nao_calcular: false, resolucao: None };
    if calcula {
        ativ = validar_c_ativ(ctx, &item.c_ativ, tipo.as_ref(), &mut col)?;
        let exigidas = ativ.atividade.is_some() && ativ.admissivel && tipo.as_ref().is_some_and(|t| t.exige_aliquota == Some(true));
        let ibs_exigida = exigidas && ctx.regime.gera_ibs == Some(true);
        aliq = match resolv {
            Resolv::Nenhum => Aliquotas { p_ibs: None, p_cbs: None, nao_calcular: false, resolucao: None },
            Resolv::Classico(it) => {
                let p_cbs = validar_aliquota(&it.p_cbs, exigidas, &mut col, "pCBSSN", &cod::ALIQUOTA_CBS_AUSENTE, &cod::ALIQUOTA_CBS_INVALIDA);
                let p_ibs = validar_aliquota(&it.p_ibs, ibs_exigida, &mut col, "pIBSSN", &cod::ALIQUOTA_IBS_AUSENTE, &cod::ALIQUOTA_IBS_INVALIDA);
                Aliquotas { p_ibs, p_cbs, nao_calcular: false, resolucao: None }
            }
            Resolv::Na(it, na) => resolver_na(ctx, it, na, &ativ, exigidas, ibs_exigida, &mut col),
        };
    }
    if col.tem_erros() {
        return Ok(ItemProc { nobj: nobj_erro, estado: col.estado, motivo: None, trib: None, erros: col.erros, resolucao: aliq.resolucao });
    }
    let motivo = if calcula { motivo_nao_calculo(&ativ, &aliq, ctx) } else { None };
    let tipo = match tipo {
        Some(t) => t,
        // Java: `tipoReceita` nulo sem erro registrado é impossível (a ausência vira VSN-026).
        None => return Err(Falha::sistema("tipo de receita bruta ausente")),
    };
    let insumo = Insumo {
        regime: ctx.regime,
        tipo: &tipo,
        motivo,
        base,
        valor_is,
        p_ibs: aliq.p_ibs.clone(),
        p_cbs: aliq.p_cbs.clone(),
        tp_ente_gov: ctx.tp_ente,
        fator_transicao: ctx.fator.clone(),
        casas: ctx.casas,
    };
    match calculo::calcular_item(&insumo) {
        Ok(r) => Ok(ItemProc { nobj: item.numero.unwrap_or(0), estado: r.estado, motivo: r.motivo, trib: Some(r.trib), erros: Vec::new(), resolucao: aliq.resolucao }),
        Err(msg) => {
            col.falha_tecnica(Some(msg));
            Ok(ItemProc { nobj: nobj_erro, estado: col.estado, motivo: None, trib: None, erros: col.erros, resolucao: aliq.resolucao })
        }
    }
}

#[allow(dead_code)]
fn _usa(_: &dyn Fn(&Option<String>) -> bool) {
    let _ = informado;
}
