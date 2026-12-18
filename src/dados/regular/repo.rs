//! Consultas do cálculo ao banco de referência (somente leitura, sem cache). O SQL é o dos repositórios Java.

use super::super::db::{bool_int, int, txt, Linha};
use super::super::nomenc::{self, Nom};
use super::super::real::de_texto_sqlite;
use super::super::Dados;
use super::cod::*;
use super::entrada::R;
use crate::decimal::{Decimal, RoundingMode};
use rusqlite::ToSql;

type P<'a> = &'a [(&'a str, &'a dyn ToSql)];

fn consulta(d: &Dados, sql: &str, p: P) -> R<Vec<Linha>> {
    Ok(d.db.linhas(sql, p)?)
}

fn real(l: &Linha, i: usize) -> Option<Decimal> {
    txt(l, i).and_then(de_texto_sqlite)
}

/// `ArredondamentoUtils.dividirPorCem`.
pub fn dividir_por_cem(v: &Decimal) -> Decimal {
    match v.divide_scale(&Decimal::from_i64(100), 8, RoundingMode::HalfEven) {
        Ok(d) => d,
        Err(_) => Decimal::zero(),
    }
}

/// Resultado de uma consulta que não pode devolver mais de uma linha (`IncorrectResultSizeDataAccessException`).
fn unica(l: Vec<Linha>) -> R<Option<Linha>> {
    if l.len() > 1 {
        return Err(Erro::sistema("query did not return a unique result"));
    }
    Ok(l.into_iter().next())
}

// ---------------------------------------------------------------- UF, município, tipo de DF-e

pub fn uf_codigo(d: &Dados, sigla: &str) -> R<i64> {
    let l = consulta(d, "SELECT UF_CD FROM UF WHERE UF_SIGLA = UPPER(:sigla)", &[(":sigla", &sigla as &dyn ToSql)])?;
    match l.first().and_then(|r| int(r, 0)) {
        Some(c) => Ok(c),
        None => Err(Erro::novo(&REG020, ["UF de sigla ", sigla, " não encontrada"].concat())),
    }
}

pub fn validar_uf(d: &Dados, sigla: &str) -> R<()> {
    uf_codigo(d, sigla).map(|_| ())
}

/// `buscarUfPorMunicipio` (`findById`): sigla da UF do município.
pub fn uf_do_municipio(d: &Dados, cod: i64) -> R<String> {
    let l = consulta(
        d,
        "SELECT u.UF_SIGLA FROM MUNICIPIO m JOIN UF u ON u.UF_CD = m.MUNI_UF_CD WHERE m.MUNI_CD = :c",
        &[(":c", &cod as &dyn ToSql)],
    )?;
    match l.first().and_then(|r| txt(r, 0)) {
        Some(s) => Ok(s.to_string()),
        None => Err(Erro::novo(&REG019, ["Município de código ", &cod.to_string(), " não encontrado"].concat())),
    }
}

pub fn validar_municipio(d: &Dados, cod: i64, uf: &str) -> R<()> {
    let l = consulta(
        d,
        "SELECT CASE WHEN COUNT(*) = 0 THEN 1 WHEN COUNT(*) > 0 AND LOWER(u.UF_SIGLA) != LOWER(:uf) THEN 2 ELSE 0 END \
         FROM MUNICIPIO m JOIN UF u ON u.UF_CD = m.MUNI_UF_CD WHERE m.MUNI_CD = :c",
        &[(":c", &cod as &dyn ToSql), (":uf", &uf as &dyn ToSql)],
    )?;
    match l.first().and_then(|r| int(r, 0)) {
        Some(1) => Err(Erro::novo(&REG019, ["Município de código ", &cod.to_string(), " não encontrado"].concat())),
        Some(2) => Err(Erro::novo(&REG018, ["Município de código ", &cod.to_string(), " não pertence à UF de sigla ", uf].concat())),
        _ => Ok(()),
    }
}

/// Nome do item de `SiglasDFeEnum` (sigla gravada sem espaço, hífen e sublinhado, em maiúsculas).
pub struct TipoDfe {
    pub id: i64,
    pub tipo: i64,
    pub nome: String,
}

/// `SiglasDFeEnum.getSigla()` (texto de exibição das mensagens).
pub fn sigla_exibe(nome: &str) -> &'static str {
    match nome {
        "NFEABI" => "NFe ABI",
        "NFE" => "NFe",
        "NFCE" => "NFCe",
        "CTE" => "CTe",
        "CTEOS" => "CTe OS",
        "CTESIMPLIFICADO" => "CT-e Simplificado",
        "BPE" => "BPe",
        "BPETA" => "BPe TA",
        "BPETM" => "BPe TM",
        "NF3E" => "NF3e",
        "NFSE" => "NFSe",
        "NFSEVIA" => "NFSe Via",
        "NFCOM" => "NFCom",
        "DERE" => "DERE",
        "DIR" => "DIR",
        "DUIMP" => "Duimp",
        "NFAG" => "NFAg",
        _ => "NFGas",
    }
}

/// `TipoDfeService.buscarPorTipo`.
pub fn tipo_dfe(d: &Dados, tp: Option<i64>, data: &str) -> R<Option<TipoDfe>> {
    let tp = match tp {
        Some(t) => t,
        None => return Ok(None),
    };
    let l = consulta(
        d,
        "SELECT TPDF_ID, TPDF_SIGLA FROM TIPO_DFE WHERE TPDF_TIPO = :t \
         AND :data BETWEEN TPDF_INICIO_VIGENCIA AND COALESCE(TPDF_FIM_VIGENCIA, :data)",
        &[(":t", &tp as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    let r = match unica(l)? {
        Some(r) => r,
        None => {
            let m = ["Tipo de documento fiscal (tpDoc) de código ", &tp.to_string(), " não encontrado ou fora de vigência na data ", data].concat();
            return Err(Erro::novo(&REG028, m));
        }
    };
    let nome = super::super::param::normalizar_sigla(txt(&r, 1).unwrap_or(""));
    let t = TipoDfe { id: int(&r, 0).unwrap_or(0), tipo: tp, nome };
    if t.nome == "NFEABI" || t.nome == "DERE" {
        let m = ["Tipo de documento fiscal (tpDoc) de código ", &tp.to_string(), " (", sigla_exibe(&t.nome), ") não possui tratamento implementado na Calculadora"].concat();
        return Err(Erro::novo(&CAL007, m));
    }
    Ok(Some(t))
}

/// `TipoDfeClassificacaoService.validarVinculo`.
pub fn validar_vinculo_tipo(d: &Dados, t: &TipoDfe, id_class: i64, cod: &str, data: &str) -> R<()> {
    let ok = d.db.existe(
        "SELECT EXISTS (SELECT 1 FROM TIPO_DFE_CLASSIFICACAO t WHERE t.TDCL_CLTR_ID = :id AND t.TDCL_TPDF_ID = :tp \
         AND t.TDCL_INICIO_VIGENCIA <= :data AND (t.TDCL_FIM_VIGENCIA IS NULL OR t.TDCL_FIM_VIGENCIA >= :data))",
        &[(":id", &id_class as &dyn ToSql), (":tp", &t.id as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    if ok {
        return Ok(());
    }
    let m = ["Classificação Tributária de código ", cod, " não vinculada ao tipo de documento fiscal (tpDoc) ", &t.tipo.to_string(), " (CBS e IBS)"].concat();
    Err(Erro::novo(&REG029, m))
}

// ---------------------------------------------------------------- classificação e tratamento

pub struct Clas {
    pub id: i64,
    pub codigo: String,
    pub cst: String,
}

/// `buscarClassificacaoTributaria(codigo, tributo, data)`; `tributo` 2 = CBS e IBS, 1 = Imposto Seletivo.
pub fn classificacao(d: &Dados, cod: &str, tributo: i64, data: &str) -> R<Clas> {
    let l = consulta(
        d,
        "SELECT ct.CLTR_ID, ct.CLTR_CD, st.SITR_CD FROM CLASSIFICACAO_TRIBUTARIA ct \
         JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID \
         JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID \
         JOIN TRIBUTO tb ON tst.TRST_TBTO_ID = tb.TBTO_ID \
         WHERE ct.CLTR_CD = :codigo AND tb.TBTO_ID = :idTributo \
         AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
         AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data) \
         AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
         AND :data BETWEEN tb.TBTO_INICIO_VIGENCIA AND COALESCE(tb.TBTO_FIM_VIGENCIA, :data)",
        &[(":codigo", &cod as &dyn ToSql), (":idTributo", &tributo as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    match unica(l)? {
        Some(r) => Ok(Clas {
            id: int(&r, 0).unwrap_or(0),
            codigo: txt(&r, 1).unwrap_or("").to_string(),
            cst: txt(&r, 2).unwrap_or("").to_string(),
        }),
        None => {
            let rot = if tributo == 1 { "Imposto Seletivo" } else { "CBS e IBS" };
            Err(Erro::novo(&REG005, ["Classificação tributária não encontrada para código ", cod, " e data ", data, " (", rot, ")"].concat()))
        }
    }
}

/// `TratamentoClassificacaoDTO`.
#[derive(Clone)]
pub struct Trat {
    pub id_trat: i64,
    pub id_class: i64,
    pub incompat_suspensao: bool,
    pub exige_desoneracao: bool,
}

pub fn tratamento_classificacao(d: &Dados, id_class: i64, data: &str) -> R<Trat> {
    let l = consulta(
        d,
        "SELECT t.TRCL_TRTR_ID, t.TRCL_CLTR_ID, tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO, tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO \
         FROM TRATAMENTO_CLASSIFICACAO t JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = t.TRCL_TRTR_ID \
         WHERE t.TRCL_CLTR_ID = :id AND (t.TRCL_INICIO_VIGENCIA <= :data AND (t.TRCL_FIM_VIGENCIA IS NULL OR t.TRCL_FIM_VIGENCIA >= :data))",
        &[(":id", &id_class as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    match unica(l)? {
        Some(r) => Ok(Trat {
            id_trat: int(&r, 0).unwrap_or(0),
            id_class: int(&r, 1).unwrap_or(0),
            incompat_suspensao: bool_int(&r, 2),
            exige_desoneracao: bool_int(&r, 3),
        }),
        None => Err(Erro::novo(
            &REG008,
            ["Tratamento tributário não encontrado para classificação tributária com id ", &id_class.to_string(), " e data ", data].concat(),
        )),
    }
}

/// `TratamentoTributario`: descrição, 7 expressões e flags.
pub struct Tt {
    pub descricao: String,
    pub aliquota: Option<String>,
    pub efetiva: Option<String>,
    pub base: Option<String>,
    pub calculado: Option<String>,
    pub devido: Option<String>,
    pub perc_dif: Option<String>,
    pub val_dif: Option<String>,
    pub possui_reducao: bool,
    pub possui_ajuste: bool,
    pub possui_monofasia: bool,
}

pub fn tratamento_tributario(d: &Dados, id: i64) -> R<Tt> {
    let l = consulta(
        d,
        "SELECT TRTR_DESCRICAO, TRTR_EXPRESSAO_ALIQUOTA, TRTR_EXPRESSAO_ALIQUOTA_EFETIVA, TRTR_EXPRESSAO_BASE_CALCULO, \
         TRTR_EXPRESSAO_TRIBUTO_CALCULADO, TRTR_EXPRESSAO_TRIBUTO_DEVIDO, TRTR_EXPRESSAO_PERCENTUAL_DIFERIMENTO, \
         TRTR_EXPRESSAO_VALOR_DIFERIMENTO, TRTR_IN_POSSUI_PERCENTUAL_REDUCAO, TRTR_IN_POSSUI_AJUSTE, TRTR_IN_POSSUI_MONOFASIA \
         FROM TRATAMENTO_TRIBUTARIO WHERE TRTR_ID = :id",
        &[(":id", &id as &dyn ToSql)],
    )?;
    let r = match l.first() {
        Some(r) => r,
        None => return Err(Erro::novo(&CAL009, ["Tratamento tributário com id ", &id.to_string(), " não encontrado"].concat())),
    };
    let s = |i: usize| txt(r, i).map(|x| x.to_string());
    Ok(Tt {
        descricao: txt(r, 0).unwrap_or("").to_string(),
        aliquota: s(1),
        efetiva: s(2),
        base: s(3),
        calculado: s(4),
        devido: s(5),
        perc_dif: s(6),
        val_dif: s(7),
        possui_reducao: bool_int(r, 8),
        possui_ajuste: bool_int(r, 9),
        possui_monofasia: bool_int(r, 10),
    })
}

/// `ClassificacaoTributariaCalculoDTO`: id, código, tipo de alíquota e `inGrupoReducao` da situação.
pub struct ClasCalc {
    pub id: i64,
    pub codigo: String,
    pub tipo_aliquota: String,
    pub grupo_reducao: bool,
}

pub fn classificacao_calculo(d: &Dados, id: i64) -> R<ClasCalc> {
    let l = consulta(
        d,
        "SELECT ct.CLTR_ID, ct.CLTR_CD, ct.CLTR_TIPO_ALIQUOTA, st.SITR_IND_GRED FROM CLASSIFICACAO_TRIBUTARIA ct \
         JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID WHERE ct.CLTR_ID = :id",
        &[(":id", &id as &dyn ToSql)],
    )?;
    match l.first() {
        Some(r) => Ok(ClasCalc {
            id,
            codigo: txt(r, 1).unwrap_or("").to_string(),
            tipo_aliquota: txt(r, 2).unwrap_or("").to_string(),
            grupo_reducao: bool_int(r, 3),
        }),
        None => Err(Erro::novo(&REG005, ["Classificação tributária não encontrada para id ", &id.to_string()].concat())),
    }
}

/// `validarCst`.
pub fn validar_cst(d: &Dados, cst: &str, tributo: i64, data: &str) -> R<()> {
    let ok = d.db.existe(
        "SELECT EXISTS (SELECT 1 FROM TRIBUTO_SITUACAO_TRIBUTARIA t JOIN SITUACAO_TRIBUTARIA s ON s.SITR_ID = t.TRST_SITR_ID \
         WHERE t.TRST_TBTO_ID = :t AND s.SITR_CD = :cst \
         AND :data BETWEEN t.TRST_INICIO_VIGENCIA AND COALESCE(t.TRST_FIM_VIGENCIA, :data) \
         AND :data BETWEEN s.SITR_INICIO_VIGENCIA AND COALESCE(s.SITR_FIM_VIGENCIA, :data))",
        &[(":t", &tributo as &dyn ToSql), (":cst", &cst as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    if ok {
        return Ok(());
    }
    let rot = if tributo == 1 { "Imposto Seletivo" } else { "CBS e IBS" };
    Err(Erro::novo(&REG004, ["Situação tributária (CST) não encontrada para código ", cst, " e data ", data, " (", rot, ")"].concat()))
}

/// `consultarSituacaoTributariaPorCodigo`: `Some(inGrupoIbsCbs)` ou `None` se não há vínculo vigente.
pub fn situacao_grupo_ibscbs(d: &Dados, cst: &str, tributo: i64, data: &str) -> R<Option<bool>> {
    let l = consulta(
        d,
        "SELECT s.SITR_IND_GIBSCBS FROM SITUACAO_TRIBUTARIA s \
         JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = s.SITR_ID JOIN TRIBUTO t ON t.TBTO_ID = tst.TRST_TBTO_ID \
         WHERE COALESCE(s.SITR_CD, '') = COALESCE(:cst, '') AND COALESCE(t.TBTO_ID, 0) = COALESCE(:t, 0) \
         AND COALESCE(:data, '') BETWEEN COALESCE(tst.TRST_INICIO_VIGENCIA, '') AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
         AND COALESCE(:data, '') BETWEEN COALESCE(s.SITR_INICIO_VIGENCIA, '') AND COALESCE(s.SITR_FIM_VIGENCIA, :data) \
         AND COALESCE(:data, '') BETWEEN COALESCE(t.TBTO_INICIO_VIGENCIA, '') AND COALESCE(t.TBTO_FIM_VIGENCIA, :data) LIMIT 1",
        &[(":cst", &cst as &dyn ToSql), (":t", &tributo as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().map(|r| bool_int(r, 0)))
}

/// `PercentualReducaoService.buscar` (CAL-010 se faltar).
pub fn percentual_reducao(d: &Dados, id_class: i64, tributo: i64, data: &str) -> R<Decimal> {
    let l = consulta(
        d,
        "SELECT CAST(PERE_VALOR AS TEXT) FROM PERCENTUAL_REDUCAO WHERE PERE_CLTR_ID = :id AND PERE_TBTO_ID = :t \
         AND (PERE_INICIO_VIGENCIA <= :data AND (PERE_FIM_VIGENCIA IS NULL OR PERE_FIM_VIGENCIA >= :data))",
        &[(":id", &id_class as &dyn ToSql), (":t", &tributo as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    match unica(l)?.and_then(|r| real(&r, 0)) {
        Some(v) => Ok(v),
        None => Err(Erro::novo(
            &CAL010,
            ["Percentual de redução não encontrado para classificação tributária com id ", &id_class.to_string(), " e data ", data].concat(),
        )),
    }
}

/// `FundamentacaoClassificacaoService.buscar`: (texto curto da norma, modelo da memória de cálculo).
pub fn fundamentacao(d: &Dados, id_class: i64, data: &str) -> R<(Option<String>, Option<String>)> {
    let l = consulta(
        d,
        "SELECT fl.FDLG_TEXTO_CURTO, ct.CLTR_MEMORIA_CALCULO FROM FUNDAMENTACAO_CLASSIFICACAO fc \
         JOIN FUNDAMENTACAO_LEGAL fl ON fl.FDLG_ID = fc.FDCL_FDLG_ID JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = fc.FDCL_CLTR_ID \
         WHERE fc.FDCL_CLTR_ID = :id AND :data BETWEEN fc.FDCL_INICIO_VIGENCIA AND COALESCE(fc.FDCL_FIM_VIGENCIA, :data)",
        &[(":id", &id_class as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    match unica(l)? {
        Some(r) => Ok((txt(&r, 0).map(|s| s.to_string()), txt(&r, 1).map(|s| s.to_string()))),
        None => Err(Erro::novo(
            &CAL011,
            ["Fundamentação legal não encontrada para classificação tributária de id ", &id_class.to_string(), " e data ", data].concat(),
        )),
    }
}

// ---------------------------------------------------------------- parâmetros por data

/// Valor vigente de uma tabela de vigência (`REDUTOR_COMPRA_GOVERNAMENTAL`, `TRANSFERENCIA_CBS_ENTE_GOV`).
fn vigente(d: &Dados, sql: &str, data: &str) -> R<Option<Decimal>> {
    let l = consulta(d, sql, &[(":data", &data as &dyn ToSql)])?;
    Ok(unica(l)?.and_then(|r| real(&r, 0)))
}

/// `RedutorCompraGovernamentalService.buscarValorRedutor`.
pub fn redutor(d: &Dados, tp_ente: Option<i64>, data: &str) -> R<Decimal> {
    if tp_ente.is_none() {
        return Ok(Decimal::zero());
    }
    let v = vigente(
        d,
        "SELECT CAST(RCGO_VALOR AS TEXT) FROM REDUTOR_COMPRA_GOVERNAMENTAL \
         WHERE RCGO_INICIO_VIGENCIA <= :data AND (RCGO_FIM_VIGENCIA IS NULL OR RCGO_FIM_VIGENCIA >= :data)",
        data,
    )?;
    v.ok_or_else(|| Erro::sistema("Redutor de compra governamental não encontrada."))
}

/// `TransferenciaCBSService.getPercentualTransferencia`.
pub fn transferencia_cbs(d: &Dados, data: &str) -> R<Decimal> {
    let v = vigente(
        d,
        "SELECT CAST(TCEG_VALOR AS TEXT) FROM TRANSFERENCIA_CBS_ENTE_GOV \
         WHERE TCEG_INICIO_VIGENCIA <= :data AND (TCEG_FIM_VIGENCIA IS NULL OR TCEG_FIM_VIGENCIA >= :data)",
        data,
    )?;
    v.ok_or_else(|| Erro::sistema("Percentual de transferência de CBS para ente federativo não encontrada."))
}

/// `AliquotaReferenciaService.buscar`: alíquota de referência (pontos percentuais).
pub fn aliquota_referencia(d: &Dados, tributo: i64, data: &str) -> R<Decimal> {
    Ok(super::super::aliquota::resolver(d, tributo, None, None, data)?.0)
}

/// `AliquotaPadraoService.buscarAliquota(...).valorAplicavel()`: alíquota própria resolvida ou, sem ela, a de referência.
pub fn aliquota_padrao(d: &Dados, tributo: i64, uf: Option<i64>, mun: Option<i64>, data: &str) -> R<Decimal> {
    let (referencia, propria, _) = super::super::aliquota::resolver(d, tributo, uf, mun, data)?;
    Ok(propria.unwrap_or(referencia))
}

/// `buscarAliquotaAdValoremPorClassificacaoTributaria`.
pub fn adval_por_classificacao(d: &Dados, tributo: i64, id_class: i64, data: &str) -> R<Option<Decimal>> {
    let l = consulta(
        d,
        "SELECT CAST(aadv.AADV_VALOR AS TEXT) FROM ALIQUOTA_AD_VALOREM aadv WHERE aadv.AADV_TBTO_ID = :t \
         AND aadv.AADV_CLTR_ID = :c AND :data BETWEEN aadv.AADV_INICIO_VIGENCIA AND COALESCE(aadv.AADV_FIM_VIGENCIA, :data)",
        &[(":t", &tributo as &dyn ToSql), (":c", &id_class as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(unica(l)?.and_then(|r| real(&r, 0)))
}

/// `buscarAliquotaAdValorem(nbs, tributo, classificação, data)` do serviço (alíquota por NBS).
pub fn adval_servico(d: &Dados, nbs: Option<&str>, tributo: i64, id_class: Option<i64>, data: &str) -> R<Option<Decimal>> {
    let nbs_v = nbs.map(|s| s.to_string());
    let cls = id_class;
    let l = consulta(
        d,
        "SELECT CAST(aadv.AADV_VALOR AS TEXT) FROM ALIQUOTA_AD_VALOREM_SERVICO a \
         JOIN ALIQUOTA_AD_VALOREM aadv ON aadv.AADV_ID = a.AAVS_AADV_ID \
         WHERE EXISTS (SELECT 1 FROM NBS n WHERE n.NBS_CD = :nbs) \
         AND a.AAVS_NBS_CD = SUBSTR(:nbs, 1, LENGTH(a.AAVS_NBS_CD)) AND aadv.AADV_TBTO_ID = :idTributo \
         AND (:idClassificacaoTributaria IS NULL OR aadv.AADV_CLTR_ID = :idClassificacaoTributaria) \
         AND :data BETWEEN a.AAVS_INICIO_VIGENCIA AND COALESCE(a.AAVS_FIM_VIGENCIA, :data) \
         AND NOT EXISTS (SELECT 1 FROM EXCECAO_AD_VALOREM_SERVICO e WHERE e.EAVS_NBS_CD = SUBSTR(:nbs, 1, LENGTH(e.EAVS_NBS_CD)) \
         AND e.EAVS_AAVS_ID = a.AAVS_ID AND :data BETWEEN e.EAVS_INICIO_VIGENCIA AND COALESCE(e.EAVS_FIM_VIGENCIA, :data)) \
         AND NOT EXISTS (SELECT 1 FROM EXCECAO_AD_VALOREM_SERVICO e WHERE e.EAVS_NBS_CD = SUBSTR(a.AAVS_NBS_CD, 1, LENGTH(e.EAVS_NBS_CD)) \
         AND e.EAVS_AAVS_ID = a.AAVS_ID AND :data BETWEEN e.EAVS_INICIO_VIGENCIA AND COALESCE(e.EAVS_FIM_VIGENCIA, :data)) \
         ORDER BY LENGTH(a.AAVS_NBS_CD) DESC",
        &[(":nbs", &nbs_v as &dyn ToSql), (":idTributo", &tributo as &dyn ToSql), (":idClassificacaoTributaria", &cls as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    if l.len() > 1 {
        return Err(Erro::novo(&REG023, "Consulta retornou múltiplos valores quando apenas um era esperado.".to_string()));
    }
    Ok(l.first().and_then(|r| real(r, 0)))
}

// ---------------------------------------------------------------- NCM, NBS e Imposto Seletivo

pub fn existe_ncm(d: &Dados, ncm: &str, data: &str) -> R<bool> {
    Ok(nomenc::existe_ncm(d, ncm, data)?)
}

pub fn existe_nbs(d: &Dados, nbs: &str, data: &str) -> R<bool> {
    Ok(nomenc::existe_nbs(d, nbs, data)?)
}

/// NCM/NBS consta do anexo da classificação e não é excepcionado (`criticar` do Java, sem o teste de "tem anexo").
pub fn vinculada(d: &Dados, nom: Nom, id: i64, valor: &str, data: &str) -> R<bool> {
    let p: [(&str, &dyn ToSql); 3] = [(":cod", &valor as &dyn ToSql), (":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)];
    if !d.db.existe(&nomenc::sql_aplicavel(nom), &p)? {
        return Ok(false);
    }
    Ok(!(d.db.existe(&nomenc::sql_excecao(nom), &p)? && !d.db.existe(&nomenc::sql_sem_excecao(nom), &p)?))
}

/// Só "a classificação tem anexo de NCM/NBS".
pub fn tem_anexo(d: &Dados, nom: Nom, id: i64, data: &str) -> R<bool> {
    Ok(d.db.existe(&nomenc::sql_tem(nom), &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)])?)
}

/// Tipos de DF-e vigentes da classificação (nomes normalizados).
pub fn tipos_da_classificacao(d: &Dados, id: i64, data: &str) -> R<Vec<String>> {
    let l = consulta(
        d,
        "SELECT td.TPDF_SIGLA FROM TIPO_DFE_CLASSIFICACAO t JOIN TIPO_DFE td ON td.TPDF_ID = t.TDCL_TPDF_ID \
         WHERE t.TDCL_CLTR_ID = :id AND t.TDCL_INICIO_VIGENCIA <= :data \
         AND (t.TDCL_FIM_VIGENCIA IS NULL OR t.TDCL_FIM_VIGENCIA >= :data)",
        &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.iter().map(|r| super::super::param::normalizar_sigla(txt(r, 0).unwrap_or(""))).collect())
}

pub fn decidir(sigla: &str, cod: &str, ncm: bool, nbs: bool) -> &'static str {
    nomenc::decidir(sigla, cod, ncm, nbs)
}

/// Alíquotas de IS do banco por NCM: (ad valorem existe, valor) e (ad rem, unidade).
pub fn is_produto(d: &Dados, ncm: &str, data: &str) -> R<(Option<Option<Decimal>>, Option<(Option<Decimal>, Option<String>)>)> {
    let adv = nomenc::ad_valorem_produto(d, ncm, data)?.map(|o| o.and_then(|j| j.as_decimal()));
    let adr = nomenc::ad_rem_produto(d, ncm, data)?.map(|(v, u)| (v.and_then(|j| j.as_decimal()), u.and_then(|j| j.as_str().map(|s| s.to_string()))));
    Ok((adv, adr))
}

/// Alíquota ad valorem do IS por NBS (`Some(None)`: linha com valor nulo).
pub fn is_servico(d: &Dados, nbs: &str, data: &str) -> R<Option<Option<Decimal>>> {
    Ok(nomenc::ad_valorem_servico(d, nbs, data)?.map(|o| o.and_then(|j| j.as_decimal())))
}

/// Versão do banco (`X-CALC-DB-VERSION`): linha de maior `VRBD_ID`.
pub fn versao_db(d: &Dados) -> R<String> {
    let l = consulta(d, "SELECT VRBD_VERSAO_BASE_DADO FROM VERSAO_BASE_DADO ORDER BY VRBD_ID DESC LIMIT 1", &[])?;
    match l.first().and_then(|r| txt(r, 0)) {
        Some(v) => Ok(v.to_string()),
        None => Err(Erro::sistema("Nenhuma versão de base de dados encontrada")),
    }
}
