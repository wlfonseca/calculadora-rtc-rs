//! Consultas do Simples (somente leitura). Cada função é uma consulta do Java (`*SimplesRepository`), com o mesmo
//! critério de vigência (`:data BETWEEN inicio AND COALESCE(fim, :data)`) e a mesma ordenação.

use super::super::db::{int, txt, Linha};
use super::super::erro::Falha;
use super::super::real::de_texto_sqlite;
use super::super::Dados;
use crate::decimal::Decimal;
use rusqlite::ToSql;

type R<T> = Result<T, Falha>;

fn flag(l: &Linha, i: usize) -> Option<bool> {
    int(l, i).map(|v| v != 0)
}

fn texto(l: &Linha, i: usize) -> Option<String> {
    txt(l, i).map(|s| s.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Destino {
    Devido,
    PendenteSuspenso,
    Zero,
}

fn destino(s: Option<&str>) -> Option<Destino> {
    match s {
        Some("DEVIDO") => Some(Destino::Devido),
        Some("PENDENTE_SUSPENSO") => Some(Destino::PendenteSuspenso),
        Some("ZERO") => Some(Destino::Zero),
        _ => None,
    }
}

pub struct Regime {
    pub codigo: String,
    pub calcula: Option<bool>,
    pub gera_ibs: Option<bool>,
    pub devido: Option<Destino>,
    pub pendente: Option<Destino>,
}

pub struct TipoDfeCalc {
    pub tpdf_id: i64,
    pub vocabulario: Option<String>,
    pub casas: Option<i64>,
    pub max_itens: Option<i64>,
    pub admite_is: Option<bool>,
}

pub struct TipoReceita {
    pub codigo: i64,
    pub descricao: String,
    pub compoe_receita: Option<bool>,
    pub is_compoe_receita: Option<bool>,
    pub fator: Decimal,
    pub pendente_suspenso: Option<bool>,
    pub exige_aliquota: Option<bool>,
    pub vedado_nao_tributavel: Option<bool>,
}

pub struct Atividade {
    pub id: i64,
    pub c_ativ: String,
    pub anexo_sem_fator_r: Option<String>,
    pub anexo_com_fator_r: Option<String>,
    pub nao_tributavel: Option<bool>,
    pub iss_no_simples: Option<bool>,
    pub admite_beneficio: Option<bool>,
}

pub struct Situacao {
    pub campo: String,
    pub valor: i64,
    pub regra: String,
    pub tipo: String,
}

pub struct Classif {
    pub id: i64,
    pub codigo: String,
    pub tp_rbsn: i64,
}

fn contar(d: &Dados, sql: &str, p: &[(&str, &dyn ToSql)]) -> R<i64> {
    let l = d.db.linhas(sql, p)?;
    Ok(l.first().and_then(|r| int(r, 0)).unwrap_or(0))
}

// Java: TipoDfeCalculoSimplesRepository.contarSemTratamentoCalculadoraVigentes
pub fn tp_doc_sem_tratamento(d: &Dados, tp: i64, data: &str) -> R<bool> {
    Ok(contar(
        d,
        "SELECT COUNT(1) FROM TIPO_DFE td WHERE td.TPDF_TIPO = :tpDoc AND td.TPDF_B_POSSUI_TRATAMENTO_CALCULADORA = 0 \
         AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data)",
        &[(":tpDoc", &tp as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )? > 0)
}

// Java: TipoDfeCalculoSimplesRepository.contarVinculosVigentes
pub fn tp_doc_suportado(d: &Dados, tp: i64, data: &str) -> R<bool> {
    Ok(contar(
        d,
        "SELECT COUNT(1) FROM TIPO_DFE_CALCULO_SIMPLES_NACIONAL t JOIN TIPO_DFE td ON td.TPDF_ID = t.TDCS_TPDF_ID \
         WHERE td.TPDF_TIPO = :tpDoc AND :data BETWEEN t.TDCS_INICIO_VIGENCIA AND COALESCE(t.TDCS_FIM_VIGENCIA, :data) \
         AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data)",
        &[(":tpDoc", &tp as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )? > 0)
}

// Java: TipoDfeCalculoSimplesRepository.buscarVigentes (primeiro)
pub fn tipo_dfe_calculo(d: &Dados, tp: i64, data: &str) -> R<Option<TipoDfeCalc>> {
    let l = d.db.linhas(
        "SELECT t.TDCS_TPDF_ID, t.TDCS_VOCABULARIO_REGIME, t.TDCS_CASAS_ALIQUOTA_CALCULO, t.TDCS_MAXIMO_ITENS, t.TDCS_IN_ADMITE_IS \
         FROM TIPO_DFE_CALCULO_SIMPLES_NACIONAL t JOIN TIPO_DFE td ON td.TPDF_ID = t.TDCS_TPDF_ID \
         WHERE td.TPDF_TIPO = :tpDoc AND :data BETWEEN t.TDCS_INICIO_VIGENCIA AND COALESCE(t.TDCS_FIM_VIGENCIA, :data) \
         AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data) ORDER BY t.TDCS_INICIO_VIGENCIA DESC",
        &[(":tpDoc", &tp as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().map(|r| TipoDfeCalc {
        tpdf_id: int(r, 0).unwrap_or(0),
        vocabulario: texto(r, 1),
        casas: int(r, 2),
        max_itens: int(r, 3),
        admite_is: flag(r, 4),
    }))
}

// Java: TipoDfeCalculoSimplesRepository.buscarSiglaVigentePorId
pub fn sigla_vigente(d: &Dados, id: i64, data: &str) -> R<Option<String>> {
    let l = d.db.linhas(
        "SELECT td.TPDF_SIGLA FROM TIPO_DFE td WHERE td.TPDF_ID = :id \
         AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data)",
        &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().and_then(|r| texto(r, 0)))
}

// Java: TipoDfeCalculoSimplesRepository.permiteNcmZeroVigentePorId
pub fn permite_ncm_zero(d: &Dados, id: i64, data: &str) -> R<bool> {
    let l = d.db.linhas(
        "SELECT td.TPDF_B_PERMITE_NCM_ZERO FROM TIPO_DFE td WHERE td.TPDF_ID = :id \
         AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data)",
        &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().and_then(|r| flag(r, 0)).unwrap_or(false))
}

// Java: EnquadramentoRegimeSimplesRepository.buscarEnquadramentosVigentes (primeiro)
pub fn regime(d: &Dados, vocab: &str, crt: Option<i64>, tp: Option<i64>, op: Option<i64>, reg: Option<i64>, data: &str) -> R<Option<Regime>> {
    let l = d.db.linhas(
        "SELECT r.RASN_CD, r.RASN_IN_CALCULA_TRIBUTOS, r.RASN_IN_GERA_IBS, r.RASN_DESTINO_DEVIDO, r.RASN_DESTINO_PENDENTE_SUSPENSO \
         FROM ENQUADRAMENTO_REGIME_SIMPLES_NACIONAL e JOIN REGIME_APURACAO_SIMPLES_NACIONAL r ON r.RASN_ID = e.ERSN_RASN_ID \
         WHERE e.ERSN_VOCABULARIO_REGIME = :vocab \
         AND ((:crt IS NULL AND e.ERSN_CRT IS NULL) OR e.ERSN_CRT = :crt) \
         AND ((:tp IS NULL AND e.ERSN_TPREGIMEIBSCBS IS NULL) OR e.ERSN_TPREGIMEIBSCBS = :tp) \
         AND ((:op IS NULL AND e.ERSN_OPSIMPNAC IS NULL) OR e.ERSN_OPSIMPNAC = :op) \
         AND ((:reg IS NULL AND e.ERSN_REGAPIBSCBSSN IS NULL) OR e.ERSN_REGAPIBSCBSSN = :reg) \
         AND :data BETWEEN e.ERSN_INICIO_VIGENCIA AND COALESCE(e.ERSN_FIM_VIGENCIA, :data) \
         AND :data BETWEEN r.RASN_INICIO_VIGENCIA AND COALESCE(r.RASN_FIM_VIGENCIA, :data) \
         ORDER BY e.ERSN_INICIO_VIGENCIA DESC, r.RASN_INICIO_VIGENCIA DESC",
        &[(":vocab", &vocab as &dyn ToSql), (":crt", &crt as &dyn ToSql), (":tp", &tp as &dyn ToSql), (":op", &op as &dyn ToSql), (":reg", &reg as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().map(|r| Regime {
        codigo: texto(r, 0).unwrap_or_default(),
        calcula: flag(r, 1),
        gera_ibs: flag(r, 2),
        devido: destino(txt(r, 3)),
        pendente: destino(txt(r, 4)),
    }))
}

// Java: TransicaoAliquotaCompraGovSimplesRepository.buscarVigentes (primeiro)
pub fn fator_transicao(d: &Dados, data: &str) -> R<Option<Decimal>> {
    let l = d.db.linhas(
        "SELECT CAST(t.TACG_FATOR AS TEXT) FROM TRANSICAO_ALIQUOTA_COMPRA_GOV_SIMPLES_NACIONAL t \
         WHERE :data BETWEEN t.TACG_INICIO_VIGENCIA AND COALESCE(t.TACG_FIM_VIGENCIA, :data) ORDER BY t.TACG_INICIO_VIGENCIA DESC",
        &[(":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().and_then(|r| txt(r, 0)).and_then(de_texto_sqlite))
}

// Java: SituacaoIssParAliquotaSimplesRepository.buscarVigentes
pub fn situacoes(d: &Dados, data: &str) -> R<Vec<Situacao>> {
    let l = d.db.linhas(
        "SELECT s.SIPA_CAMPO, s.SIPA_VALOR, s.SIPA_REGRA, s.SIPA_TIPO_ALIQUOTA FROM SITUACAO_ISS_PAR_ALIQUOTA_SIMPLES_NACIONAL s \
         WHERE :data BETWEEN s.SIPA_INICIO_VIGENCIA AND COALESCE(s.SIPA_FIM_VIGENCIA, :data) ORDER BY s.SIPA_ORDEM ASC, s.SIPA_ID ASC",
        &[(":data", &data as &dyn ToSql)],
    )?;
    Ok(l.iter()
        .map(|r| Situacao { campo: texto(r, 0).unwrap_or_default(), valor: int(r, 1).unwrap_or(0), regra: texto(r, 2).unwrap_or_default(), tipo: texto(r, 3).unwrap_or_default() })
        .collect())
}

const CLASS_TRIBUTO: &str = "ct.CLTR_SITR_ID IN (SELECT tst.TRST_SITR_ID FROM TRIBUTO_SITUACAO_TRIBUTARIA tst WHERE tst.TRST_TBTO_ID = 2)";

// Java: ClassificacaoTributariaSimplesRepository.contarTratamentosNaoImplementados
pub fn tratamentos_nao_implementados(d: &Dados, codigo: &str, data: &str) -> R<i64> {
    contar(
        d,
        &["SELECT COUNT(1) FROM TRATAMENTO_CLASSIFICACAO tc JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID \
           JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = tc.TRCL_CLTR_ID WHERE ct.CLTR_CD = :codigo AND tt.TRTR_IN_POSSUI_AJUSTE = 1 AND ",
          CLASS_TRIBUTO,
          " AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
           AND :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data) \
           AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data)"]
        .concat(),
        &[(":codigo", &codigo as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )
}

// Java: ClassificacaoTributariaSimplesRepository.buscarVigentes (primeiro)
pub fn classificacao(d: &Dados, codigo: &str, data: &str) -> R<Option<Classif>> {
    let l = d.db.linhas(
        &["SELECT ct.CLTR_ID, ct.CLTR_CD, ct.CLTR_TPRBSN FROM CLASSIFICACAO_TRIBUTARIA ct WHERE ct.CLTR_CD = :codigo \
           AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) AND ", CLASS_TRIBUTO, " ORDER BY ct.CLTR_INICIO_VIGENCIA DESC"].concat(),
        &[(":codigo", &codigo as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().map(|r| Classif { id: int(r, 0).unwrap_or(0), codigo: texto(r, 1).unwrap_or_default(), tp_rbsn: int(r, 2).unwrap_or(0) }))
}

// Java: ClassificacaoTributariaSimplesRepository.contarVinculosComTpDoc
pub fn class_vinculos_tpdoc(d: &Dados, codigo: &str, tp: i64, data: &str) -> R<i64> {
    contar(
        d,
        &["SELECT COUNT(1) FROM TIPO_DFE_CLASSIFICACAO tdcl JOIN TIPO_DFE td ON td.TPDF_ID = tdcl.TDCL_TPDF_ID \
           JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = tdcl.TDCL_CLTR_ID WHERE ct.CLTR_CD = :codigo AND td.TPDF_TIPO = :tpDoc AND ",
          CLASS_TRIBUTO,
          " AND :data BETWEEN tdcl.TDCL_INICIO_VIGENCIA AND COALESCE(tdcl.TDCL_FIM_VIGENCIA, :data) \
           AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data)"]
        .concat(),
        &[(":codigo", &codigo as &dyn ToSql), (":tpDoc", &tp as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )
}

// Java: TipoReceitaBrutaSimplesRepository.buscarVigentesPorCodigo / ...EVocabulario (primeiro)
pub fn tipo_receita(d: &Dados, tp_rbsn: i64, vocab: Option<&str>, data: &str) -> R<Option<TipoReceita>> {
    let cols = "SELECT t.TRBS_CD, t.TRBS_DESCRICAO, t.TRBS_IN_COMPOE_RECEITA, t.TRBS_IN_IS_COMPOE_RECEITA, CAST(t.TRBS_FATOR_RECEITA AS TEXT), \
                t.TRBS_IN_PENDENTE_SUSPENSO, t.TRBS_IN_EXIGE_ALIQUOTA, t.TRBS_IN_VEDADO_NAO_TRIBUTAVEL FROM TIPO_RECEITA_BRUTA_SIMPLES_NACIONAL t \
                WHERE t.TRBS_CD = :codigo AND ";
    let vig = " AND :data BETWEEN t.TRBS_INICIO_VIGENCIA AND COALESCE(t.TRBS_FIM_VIGENCIA, :data)";
    let l = match vocab {
        None => d.db.linhas(
            &[cols, "t.TRBS_VOCABULARIO_REGIME IS NULL", vig, " ORDER BY t.TRBS_INICIO_VIGENCIA DESC"].concat(),
            &[(":codigo", &tp_rbsn as &dyn ToSql), (":data", &data as &dyn ToSql)],
        )?,
        Some(v) => d.db.linhas(
            &[cols, "(t.TRBS_VOCABULARIO_REGIME = :vocab OR t.TRBS_VOCABULARIO_REGIME IS NULL)", vig,
              " ORDER BY CASE WHEN t.TRBS_VOCABULARIO_REGIME IS NULL THEN 1 ELSE 0 END, t.TRBS_INICIO_VIGENCIA DESC"].concat(),
            &[(":codigo", &tp_rbsn as &dyn ToSql), (":vocab", &v as &dyn ToSql), (":data", &data as &dyn ToSql)],
        )?,
    };
    Ok(l.first().map(|r| TipoReceita {
        codigo: int(r, 0).unwrap_or(0),
        descricao: texto(r, 1).unwrap_or_default(),
        compoe_receita: flag(r, 2),
        is_compoe_receita: flag(r, 3),
        fator: txt(r, 4).and_then(de_texto_sqlite).unwrap_or_else(Decimal::zero),
        pendente_suspenso: flag(r, 5),
        exige_aliquota: flag(r, 6),
        vedado_nao_tributavel: flag(r, 7),
    }))
}

// Java: AtividadeSimplesCalculoRepository.buscarVigentesPorCAtivSN (primeiro)
pub fn atividade(d: &Dados, c_ativ: &str, data: &str) -> R<Option<Atividade>> {
    let l = d.db.linhas(
        "SELECT a.ATSN_ID, a.ATSN_CATIVSN, a.ATSN_ANEXO_SEM_FATOR_R, a.ATSN_ANEXO_COM_FATOR_R, a.ATSN_IN_NAO_TRIBUTAVEL, \
         a.ATSN_IN_ISS_NO_SIMPLES, a.ATSN_IN_ADMITE_BENEFICIO_MUNICIPAL FROM ATIVIDADE_SIMPLES_NACIONAL a WHERE a.ATSN_CATIVSN = :c \
         AND :data BETWEEN a.ATSN_INICIO_VIGENCIA AND COALESCE(a.ATSN_FIM_VIGENCIA, :data) ORDER BY a.ATSN_INICIO_VIGENCIA DESC",
        &[(":c", &c_ativ as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().map(|r| Atividade {
        id: int(r, 0).unwrap_or(0),
        c_ativ: texto(r, 1).unwrap_or_default(),
        anexo_sem_fator_r: texto(r, 2),
        anexo_com_fator_r: texto(r, 3),
        nao_tributavel: flag(r, 4),
        iss_no_simples: flag(r, 5),
        admite_beneficio: flag(r, 6),
    }))
}

// Java: AtividadeSimplesCalculoRepository.contarVinculosComTpDoc
pub fn atividade_vinculos_tpdoc(d: &Dados, id: i64, tp: i64, data: &str) -> R<i64> {
    contar(
        d,
        "SELECT COUNT(1) FROM TIPO_DFE_ATIVIDADE_SIMPLES_NACIONAL t JOIN TIPO_DFE td ON td.TPDF_ID = t.TDAS_TPDF_ID \
         WHERE t.TDAS_ATSN_ID = :id AND td.TPDF_TIPO = :tpDoc AND :data BETWEEN t.TDAS_INICIO_VIGENCIA AND COALESCE(t.TDAS_FIM_VIGENCIA, :data) \
         AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data)",
        &[(":id", &id as &dyn ToSql), (":tpDoc", &tp as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )
}
