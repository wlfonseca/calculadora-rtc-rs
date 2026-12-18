//! Situações e classificações tributárias (rotas 3 a 15) e fundamentações legais (rota 23).

use super::cadastros::{jd, jn, js};
use super::db::{bool_int, como_texto, int, txt, Linha};
use super::erro::Falha;
use super::param;
use super::saida::{Cache, Saida};
use super::{Dados, Res};
use crate::http::Request;
use crate::json::Json;
use rusqlite::types::Value;
use rusqlite::ToSql;

const SQL_POR_SITUACAO: &str = "SELECT ct.CLTR_CD, ct.CLTR_DESCRICAO, ct.CLTR_TIPO_ALIQUOTA, ct.CLTR_NOMENCLATURA, \
    tt.TRTR_DESCRICAO, tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO, tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO, st.SITR_IND_GRED, \
    ct.CLTR_ID, ct.CLTR_DATA_ATUALIZACAO \
    FROM TRATAMENTO_CLASSIFICACAO tc \
    JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID \
    JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID \
    JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID \
    WHERE ct.CLTR_SITR_ID = :idSituacaoTributaria \
    AND :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data) \
    AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data) \
    ORDER BY ct.CLTR_CD";

const SQL_POR_CST_PREFIXO: &str = "SELECT ct.CLTR_CD, ct.CLTR_DESCRICAO, ct.CLTR_TIPO_ALIQUOTA, ct.CLTR_NOMENCLATURA, \
    tt.TRTR_DESCRICAO, tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO, tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO, st.SITR_IND_GRED, \
    ct.CLTR_ID, ct.CLTR_DATA_ATUALIZACAO \
    FROM TRATAMENTO_CLASSIFICACAO tc \
    JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID \
    JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID \
    JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID \
    WHERE st.SITR_CD = :cst \
    AND EXISTS (SELECT 1 FROM TRIBUTO_SITUACAO_TRIBUTARIA tst2 JOIN TRIBUTO tb2 ON tst2.TRST_TBTO_ID = tb2.TBTO_ID \
    WHERE tst2.TRST_SITR_ID = st.SITR_ID AND tb2.TBTO_SIGLA IN (";

const SQL_POR_CST_SUFIXO: &str = ") \
    AND :data BETWEEN tst2.TRST_INICIO_VIGENCIA AND COALESCE(tst2.TRST_FIM_VIGENCIA, :data) \
    AND :data BETWEEN tb2.TBTO_INICIO_VIGENCIA AND COALESCE(tb2.TBTO_FIM_VIGENCIA, :data)) \
    AND :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data) \
    AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data) \
    ORDER BY ct.CLTR_CD";

const SQL_CBS_IBS: &str = "SELECT ct.CLTR_ID, ct.CLTR_CD, ct.CLTR_DESCRICAO, ct.CLTR_TIPO_ALIQUOTA, ct.CLTR_NOMENCLATURA, \
    tt.TRTR_DESCRICAO, tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO, tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO, st.SITR_IND_GRED, \
    ct.CLTR_IN_APROPRIACAO_CREDITOS_ADQUIRENTES_CBS, ct.CLTR_IN_APROPRIACAO_CREDITOS_ADQUIRENTES_IBS, \
    ct.CLTR_IN_CREDITO_PRESUMIDO_FORNECEDOR, ct.CLTR_IN_CREDITO_PRESUMIDO_ADQUIRENTE, ct.CLTR_CREDITO_OPERACAO_ANTECEDENTE, \
    CAST(pr_cbs.PERE_VALOR AS TEXT) AS PERCENTUAL_REDUCAO_CBS, \
    CAST(pr_ibsuf.PERE_VALOR AS TEXT) AS PERCENTUAL_REDUCAO_IBSUF, \
    CAST(pr_ibsmun.PERE_VALOR AS TEXT) AS PERCENTUAL_REDUCAO_IBSMUN, \
    st.SITR_IND_GDIF, ct.CLTR_DATA_ATUALIZACAO, ct.CLTR_TPRBSN \
    FROM TRATAMENTO_CLASSIFICACAO tc \
    JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID \
    JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID \
    JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID \
    JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = ct.CLTR_SITR_ID \
    LEFT JOIN PERCENTUAL_REDUCAO pr_cbs ON pr_cbs.PERE_CLTR_ID = ct.CLTR_ID AND pr_cbs.PERE_TBTO_ID = 2 \
    AND :data BETWEEN pr_cbs.PERE_INICIO_VIGENCIA AND COALESCE(pr_cbs.PERE_FIM_VIGENCIA, :data) \
    LEFT JOIN PERCENTUAL_REDUCAO pr_ibsuf ON pr_ibsuf.PERE_CLTR_ID = ct.CLTR_ID AND pr_ibsuf.PERE_TBTO_ID = 3 \
    AND :data BETWEEN pr_ibsuf.PERE_INICIO_VIGENCIA AND COALESCE(pr_ibsuf.PERE_FIM_VIGENCIA, :data) \
    LEFT JOIN PERCENTUAL_REDUCAO pr_ibsmun ON pr_ibsmun.PERE_CLTR_ID = ct.CLTR_ID AND pr_ibsmun.PERE_TBTO_ID = 4 \
    AND :data BETWEEN pr_ibsmun.PERE_INICIO_VIGENCIA AND COALESCE(pr_ibsmun.PERE_FIM_VIGENCIA, :data) \
    WHERE :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data) \
    AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
    AND tst.TRST_TBTO_ID == 2 \
    AND (:codigo IS NULL OR ct.CLTR_CD = :codigo) \
    ORDER BY ct.CLTR_CD";

const SQL_IS: &str = "SELECT ct.CLTR_ID, ct.CLTR_CD, ct.CLTR_DESCRICAO, ct.CLTR_TIPO_ALIQUOTA, ct.CLTR_NOMENCLATURA, \
    tt.TRTR_DESCRICAO, tt.TRTR_IN_INCOMPATIVEL_COM_SUSPENSAO, tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO, st.SITR_IND_GRED, \
    tt.TRTR_IN_POSSUI_PERCENTUAL_REDUCAO, st.SITR_IND_GDIF, ct.CLTR_DATA_ATUALIZACAO \
    FROM TRATAMENTO_CLASSIFICACAO tc \
    JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID \
    JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID \
    JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID \
    JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = ct.CLTR_SITR_ID \
    WHERE :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data) \
    AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data) \
    AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
    AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data) \
    AND tst.TRST_TBTO_ID == 1 \
    AND (:codigo IS NULL OR ct.CLTR_CD = :codigo) \
    ORDER BY ct.CLTR_CD";

/// `ClassificacaoTributariaDadosAbertosOutput`: campos na ordem de declaração; os `boolean` sempre aparecem.
#[derive(Default)]
struct Clas {
    codigo: Option<Json>,
    descricao: Option<Json>,
    tipo_aliquota: Option<Json>,
    nomenclatura: Option<Json>,
    desc_tratamento: Option<Json>,
    incompativel: bool,
    exige_desoneracao: bool,
    possui_reducao: bool,
    ind_cbs: bool,
    ind_ibs: bool,
    cp_fornecedor: bool,
    cp_adquirente: bool,
    cred_antecedente: Option<Json>,
    red_cbs: Option<Json>,
    red_ibs_uf: Option<Json>,
    red_ibs_mun: Option<Json>,
    tprbsn: Option<Json>,
    tipos: Vec<Json>,
    data_atualizacao: Option<Json>,
}

impl Clas {
    fn json(self) -> Json {
        Json::obj()
            .opt("codigo", self.codigo)
            .opt("descricao", self.descricao)
            .opt("tipoAliquota", self.tipo_aliquota)
            .opt("nomenclatura", self.nomenclatura)
            .opt("descricaoTratamentoTributario", self.desc_tratamento)
            .put("incompativelComSuspensao", Json::Bool(self.incompativel))
            .put("exigeGrupoDesoneracao", Json::Bool(self.exige_desoneracao))
            .put("possuiPercentualReducao", Json::Bool(self.possui_reducao))
            .put("indicaApropriacaoCreditoAdquirenteCbs", Json::Bool(self.ind_cbs))
            .put("indicaApropriacaoCreditoAdquirenteIbs", Json::Bool(self.ind_ibs))
            .put("indicaCreditoPresumidoFornecedor", Json::Bool(self.cp_fornecedor))
            .put("indicaCreditoPresumidoAdquirente", Json::Bool(self.cp_adquirente))
            .opt("creditoOperacaoAntecedente", self.cred_antecedente)
            .opt("percentualReducaoCbs", self.red_cbs)
            .opt("percentualReducaoIbsUf", self.red_ibs_uf)
            .opt("percentualReducaoIbsMun", self.red_ibs_mun)
            .opt("tipoReceitaBrutaSimplesNacional", self.tprbsn)
            .put("tiposDfeClassificacao", Json::Arr(self.tipos))
            .opt("dataAtualizacao", self.data_atualizacao)
            .build()
    }
}

/// `parseToLocalDate`: o valor vira texto e só entra se for uma data ISO; qualquer outra coisa vira nulo.
fn data_atualizacao(l: &Linha, i: usize) -> Option<Json> {
    match como_texto(l, i) {
        Some(s) if param::data_valida(&s) => Some(Json::Str(s)),
        _ => None,
    }
}

/// Tipos de DF-e vigentes de uma classificação (sem `ORDER BY`: a ordem sai do plano do SQLite).
fn tipos_dfe(d: &Dados, id: i64, data: &str) -> Result<Vec<Json>, Falha> {
    let l = d.db.linhas(
        "SELECT td.TPDF_TIPO, td.TPDF_SIGLA, td.TPDF_DESCRICAO FROM TIPO_DFE_CLASSIFICACAO t \
         JOIN TIPO_DFE td ON td.TPDF_ID = t.TDCL_TPDF_ID \
         WHERE t.TDCL_CLTR_ID = :id AND t.TDCL_INICIO_VIGENCIA <= :data \
         AND (t.TDCL_FIM_VIGENCIA IS NULL OR t.TDCL_FIM_VIGENCIA >= :data)",
        &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l
        .iter()
        .map(|r| Json::obj().opt("tipo", jn(r, 0)).opt("sigla", js(r, 1)).opt("descricao", js(r, 2)).build())
        .collect())
}

/// Linha das consultas "por situação" e "por CST" (colunas 0 a 9).
fn clas_simples(d: &Dados, l: &Linha, data: &str) -> Result<Json, Falha> {
    let id = int(l, 8).unwrap_or(0);
    let c = Clas {
        codigo: js(l, 0),
        descricao: js(l, 1),
        tipo_aliquota: js(l, 2),
        nomenclatura: js(l, 3),
        desc_tratamento: js(l, 4),
        incompativel: bool_int(l, 5),
        exige_desoneracao: bool_int(l, 6),
        possui_reducao: bool_int(l, 7),
        tipos: tipos_dfe(d, id, data)?,
        data_atualizacao: data_atualizacao(l, 9),
        ..Clas::default()
    };
    Ok(c.json())
}

/// Linha da consulta CBS/IBS (colunas 0 a 19); `com_tprbsn` só na rota por código.
fn clas_cbs_ibs(d: &Dados, l: &Linha, data: &str, com_tprbsn: bool) -> Result<Json, Falha> {
    let id = int(l, 0).unwrap_or(0);
    let c = Clas {
        codigo: js(l, 1),
        descricao: js(l, 2),
        tipo_aliquota: js(l, 3),
        nomenclatura: js(l, 4),
        desc_tratamento: js(l, 5),
        incompativel: bool_int(l, 6),
        exige_desoneracao: bool_int(l, 7),
        possui_reducao: bool_int(l, 8),
        ind_cbs: bool_int(l, 9),
        ind_ibs: bool_int(l, 10),
        cp_fornecedor: bool_int(l, 11),
        cp_adquirente: bool_int(l, 12),
        cred_antecedente: js(l, 13),
        red_cbs: jd(l, 14),
        red_ibs_uf: jd(l, 15),
        red_ibs_mun: jd(l, 16),
        tprbsn: if com_tprbsn { jn(l, 19) } else { None },
        tipos: tipos_dfe(d, id, data)?,
        data_atualizacao: data_atualizacao(l, 18),
    };
    Ok(c.json())
}

/// Linha da consulta do Imposto Seletivo; a data está no índice 10 (que é `SITR_IND_GDIF`), por isso não aparece.
fn clas_is(d: &Dados, l: &Linha, data: &str) -> Result<Json, Falha> {
    let id = int(l, 0).unwrap_or(0);
    let c = Clas {
        codigo: js(l, 1),
        descricao: js(l, 2),
        tipo_aliquota: js(l, 3),
        nomenclatura: js(l, 4),
        desc_tratamento: js(l, 5),
        incompativel: bool_int(l, 6),
        exige_desoneracao: bool_int(l, 7),
        possui_reducao: bool_int(l, 8),
        tipos: tipos_dfe(d, id, data)?,
        data_atualizacao: data_atualizacao(l, 10),
        ..Clas::default()
    };
    Ok(c.json())
}

fn lista(v: Vec<Json>, cache: Cache) -> Saida {
    Saida::novo(Json::Arr(v), cache)
}

/// Rota 3.
pub fn csts_cbs_ibs(d: &Dados, r: &Request) -> Res {
    let sigla = param::texto_opc(r, "siglaDfe");
    let data = param::data(r, "data")?;
    let linhas = match sigla.as_deref() {
        Some(s) if !s.trim().is_empty() => {
            let nome = param::sigla_dfe(s)?;
            d.db.linhas(
                "SELECT DISTINCT st.SITR_ID AS id_cst, st.SITR_CD AS codigo_cst, st.SITR_DESCRICAO AS descricao_cst, \
                 ct.CLTR_CD AS codigo_classificacao, ct.CLTR_DESCRICAO AS descricao_classificacao \
                 FROM TIPO_DFE_CLASSIFICACAO tdcl JOIN TIPO_DFE td ON tdcl.TDCL_TPDF_ID = td.TPDF_ID \
                 JOIN CLASSIFICACAO_TRIBUTARIA ct ON tdcl.TDCL_CLTR_ID = ct.CLTR_ID \
                 JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID \
                 JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID AND tst.TRST_TBTO_ID != 1 \
                 AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
                 WHERE UPPER(REPLACE(REPLACE(REPLACE(td.TPDF_SIGLA, ' ', ''), '-', ''), '_', '')) = :siglaDfe \
                 AND :data BETWEEN tdcl.TDCL_INICIO_VIGENCIA AND COALESCE(tdcl.TDCL_FIM_VIGENCIA, :data) \
                 ORDER BY st.SITR_CD ASC, ct.CLTR_CD ASC",
                &[(":siglaDfe", &nome as &dyn ToSql), (":data", &data as &dyn ToSql)],
            )?
        }
        _ => d.db.linhas(
            "SELECT DISTINCT st.SITR_ID AS id_cst, st.SITR_CD AS codigo_cst, st.SITR_DESCRICAO AS descricao_cst, \
             ct.CLTR_CD AS codigo_classificacao, ct.CLTR_DESCRICAO AS descricao_classificacao \
             FROM CLASSIFICACAO_TRIBUTARIA ct JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID \
             JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID AND tst.TRST_TBTO_ID != 1 \
             AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
             ORDER BY st.SITR_CD ASC, ct.CLTR_CD ASC",
            &[(":data", &data as &dyn ToSql)],
        )?,
    };
    Ok(lista(agrupar_csts(&linhas), Cache::UmaHora))
}

/// Rota 4.
pub fn csts_is(d: &Dados, r: &Request) -> Res {
    let sigla = param::texto_opc(r, "siglaDfe");
    let data = param::data(r, "data")?;
    if let Some(s) = sigla.as_deref() {
        if !s.trim().is_empty() {
            let nome = param::sigla_dfe(s)?;
            if nome != "NFE" && nome != "NFCE" {
                return Ok(lista(Vec::new(), Cache::UmaHora));
            }
        }
    }
    let linhas = d.db.linhas(
        "SELECT DISTINCT st.SITR_ID AS id_cst, st.SITR_CD AS codigo_cst, st.SITR_DESCRICAO AS descricao_cst, \
         ct.CLTR_CD AS codigo_classificacao, ct.CLTR_DESCRICAO AS descricao_classificacao \
         FROM CLASSIFICACAO_TRIBUTARIA ct JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID \
         JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID AND tst.TRST_TBTO_ID = 1 \
         AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
         ORDER BY st.SITR_CD ASC, ct.CLTR_CD ASC",
        &[(":data", &data as &dyn ToSql)],
    )?;
    Ok(lista(agrupar_csts(&linhas), Cache::UmaHora))
}

/// Agrupa por código de CST preservando a ordem da primeira aparição.
fn agrupar_csts(linhas: &[Linha]) -> Vec<Json> {
    // (código, id, descrição, classificações)
    let mut g: Vec<(String, Option<Json>, Option<Json>, Vec<Json>)> = Vec::new();
    for l in linhas {
        let cod = txt(l, 1).unwrap_or("").to_string();
        if !g.iter().any(|x| x.0 == cod) {
            g.push((cod.clone(), jn(l, 0), js(l, 2), Vec::new()));
        }
        if let Some(x) = g.iter_mut().find(|x| x.0 == cod) {
            x.3.push(Json::obj().opt("codigo", js(l, 3)).opt("descricao", js(l, 4)).build());
        }
    }
    g.into_iter()
        .map(|x| {
            Json::obj()
                .opt("id", x.1)
                .put("codigo", Json::Str(x.0))
                .opt("descricao", x.2)
                .put("classificacoesTributarias", Json::Arr(x.3))
                .build()
        })
        .collect()
}

/// Rota 5.
pub fn situacoes_is(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    let l = d.db.linhas(
        "SELECT s.SITR_ID, s.SITR_CD, s.SITR_DESCRICAO FROM TRIBUTO_SITUACAO_TRIBUTARIA t \
         JOIN SITUACAO_TRIBUTARIA s ON s.SITR_ID = t.TRST_SITR_ID \
         WHERE t.TRST_TBTO_ID = :idTributo AND t.TRST_INICIO_VIGENCIA <= :data \
         AND (t.TRST_FIM_VIGENCIA IS NULL OR t.TRST_FIM_VIGENCIA >= :data)",
        &[(":idTributo", &1i64 as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    let v = l.iter().map(|r| Json::obj().opt("id", jn(r, 0)).opt("codigo", js(r, 1)).opt("descricao", js(r, 2)).build()).collect();
    Ok(lista(v, Cache::Padrao))
}

/// Rota 6 (obsoleta).
pub fn por_situacao(d: &Dados, r: &Request) -> Res {
    let id = param::longo_caminho(r, "idSituacaoTributaria")?;
    let data = param::data(r, "data")?;
    let l = d.db.linhas(SQL_POR_SITUACAO, &[(":idSituacaoTributaria", &id as &dyn ToSql), (":data", &data as &dyn ToSql)])?;
    let mut v = Vec::new();
    for row in &l {
        v.push(clas_simples(d, row, &data)?);
    }
    Ok(lista(v, Cache::Padrao))
}

fn por_cst(d: &Dados, r: &Request, siglas: &[&str]) -> Res {
    let cst = param::caminho(r, "cst");
    let data = param::data(r, "data")?;
    const NOMES: [&str; 3] = [":s0", ":s1", ":s2"];
    let mut sql = String::from(SQL_POR_CST_PREFIXO);
    for i in 0..siglas.len() {
        if i > 0 {
            sql.push_str(", ");
        }
        sql.push_str(NOMES[i]);
    }
    sql.push_str(SQL_POR_CST_SUFIXO);
    let valores: Vec<String> = siglas.iter().map(|s| s.to_string()).collect();
    let mut params: Vec<(&str, &dyn ToSql)> = vec![(":cst", &cst as &dyn ToSql), (":data", &data as &dyn ToSql)];
    for (i, v) in valores.iter().enumerate() {
        params.push((NOMES[i], v as &dyn ToSql));
    }
    let l = d.db.linhas(&sql, &params)?;
    let mut v = Vec::new();
    for row in &l {
        v.push(clas_simples(d, row, &data)?);
    }
    Ok(lista(v, Cache::Padrao))
}

/// Rota 7.
pub fn por_cst_is(d: &Dados, r: &Request) -> Res {
    por_cst(d, r, &["IS"])
}

/// Rota 8.
pub fn por_cst_cbs_ibs(d: &Dados, r: &Request) -> Res {
    por_cst(d, r, &["CBS", "IBSUF", "IBSMun"])
}

fn consulta_cbs_ibs(d: &Dados, codigo: Option<&str>, data: &str) -> Result<Vec<Linha>, Falha> {
    let cod: Value = match codigo {
        Some(c) => Value::Text(c.to_string()),
        None => Value::Null,
    };
    d.db.linhas(SQL_CBS_IBS, &[(":data", &data as &dyn ToSql), (":codigo", &cod as &dyn ToSql)])
}

fn consulta_is(d: &Dados, codigo: Option<&str>, data: &str) -> Result<Vec<Linha>, Falha> {
    let cod: Value = match codigo {
        Some(c) => Value::Text(c.to_string()),
        None => Value::Null,
    };
    d.db.linhas(SQL_IS, &[(":data", &data as &dyn ToSql), (":codigo", &cod as &dyn ToSql)])
}

/// Rota 9.
pub fn por_codigo_cbs_ibs(d: &Dados, r: &Request) -> Res {
    let cod = param::caminho(r, "cClassTrib");
    let data = param::data(r, "data")?;
    let l = consulta_cbs_ibs(d, Some(&cod), &data)?;
    match l.first() {
        None => Err(Falha::classificacao_nao_encontrada(&cod, "CBS e IBS", &data)),
        Some(row) => Ok(Saida::novo(clas_cbs_ibs(d, row, &data, true)?, Cache::Padrao)),
    }
}

/// Rota 10.
pub fn por_codigo_is(d: &Dados, r: &Request) -> Res {
    let cod = param::caminho(r, "cClassTrib");
    let data = param::data(r, "data")?;
    let l = consulta_is(d, Some(&cod), &data)?;
    match l.first() {
        None => Err(Falha::classificacao_nao_encontrada(&cod, "IS", &data)),
        Some(row) => Ok(Saida::novo(clas_is(d, row, &data)?, Cache::Padrao)),
    }
}

fn lista_cbs_ibs(d: &Dados, data: &str) -> Result<Vec<Json>, Falha> {
    let l = consulta_cbs_ibs(d, None, data)?;
    let mut v = Vec::new();
    for row in &l {
        v.push(clas_cbs_ibs(d, row, data, false)?);
    }
    Ok(v)
}

/// Rota 11.
pub fn lista_classificacoes_cbs_ibs(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    Ok(lista(lista_cbs_ibs(d, &data)?, Cache::Padrao))
}

/// Rota 12.
pub fn por_atores(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    let fornecedor = param::longo_opc(r, "fornecedor")?;
    let adquirente = param::longo_opc(r, "adquirente")?;
    let sigla = param::texto_opc(r, "siglaDfe");
    let todas = lista_cbs_ibs(d, &data)?;
    if fornecedor.is_none() && adquirente.is_none() && sigla.is_none() {
        return Ok(lista(todas, Cache::UmaHora));
    }
    let nome: Value = match &sigla {
        Some(s) => Value::Text(param::normalizar_sigla(s)),
        None => Value::Null,
    };
    let forn: Value = fornecedor.map(Value::Integer).unwrap_or(Value::Null);
    let adq: Value = adquirente.map(Value::Integer).unwrap_or(Value::Null);
    let l = d.db.linhas(
        "SELECT ct.CLTR_CD FROM CLASSIFICACAO_TRIBUTARIA ct \
         WHERE :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
         AND ( :fornecedor IS NULL OR NOT EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID \
         AND ac.ATCL_IN_PAPEL = 'Fornecedor' AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data)) \
         OR EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID \
         AND ac.ATCL_IN_PAPEL = 'Fornecedor' AND ac.ATCL_ATOR_ID = :fornecedor \
         AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data)) ) \
         AND ( :adquirente IS NULL OR NOT EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID \
         AND ac.ATCL_IN_PAPEL = 'Adquirente' AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data)) \
         OR EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac WHERE ac.ATCL_CLTR_ID = ct.CLTR_ID \
         AND ac.ATCL_IN_PAPEL = 'Adquirente' AND ac.ATCL_ATOR_ID = :adquirente \
         AND :data BETWEEN ac.ATCL_INICIO_VIGENCIA AND COALESCE(ac.ATCL_FIM_VIGENCIA, :data)) ) \
         AND ( :siglaDfe IS NULL OR EXISTS (SELECT 1 FROM TIPO_DFE_CLASSIFICACAO tdcl JOIN TIPO_DFE td ON tdcl.TDCL_TPDF_ID = td.TPDF_ID \
         WHERE tdcl.TDCL_CLTR_ID = ct.CLTR_ID \
         AND UPPER(REPLACE(REPLACE(REPLACE(td.TPDF_SIGLA, ' ', ''), '-', ''), '_', '')) = :siglaDfe \
         AND :data BETWEEN tdcl.TDCL_INICIO_VIGENCIA AND COALESCE(tdcl.TDCL_FIM_VIGENCIA, :data)) )",
        &[
            (":data", &data as &dyn ToSql),
            (":fornecedor", &forn as &dyn ToSql),
            (":adquirente", &adq as &dyn ToSql),
            (":siglaDfe", &nome as &dyn ToSql),
        ],
    )?;
    let admitidos: Vec<&str> = l.iter().filter_map(|r| txt(r, 0)).collect();
    let v = todas
        .into_iter()
        .filter(|j| match j.get("codigo").and_then(|c| c.as_str()) {
            Some(c) => admitidos.contains(&c),
            None => false,
        })
        .collect();
    Ok(lista(v, Cache::UmaHora))
}

/// Rota 13.
pub fn classificacoes_is(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    let l = consulta_is(d, None, &data)?;
    let mut v = Vec::new();
    for row in &l {
        v.push(clas_is(d, row, &data)?);
    }
    Ok(lista(v, Cache::Padrao).com_aviso(param::dados_simulados(&data)))
}

/// Rota 15.
pub fn validade_dfe(d: &Dados, r: &Request) -> Res {
    let sigla = param::caminho(r, "siglaDfe");
    let cod = param::caminho(r, "cClassTrib");
    let data = param::data(r, "data")?;
    let l = d.db.linhas(
        "SELECT ct.CLTR_ID, ct.CLTR_NOMENCLATURA, tt.TRTR_IN_EXIGE_GRUPO_DESONERACAO, st.SITR_IND_GDIF, \
         ct.CLTR_IND_GCREDPRESOPER, st.SITR_IND_GIBSCBS \
         FROM TRATAMENTO_CLASSIFICACAO tc \
         INNER JOIN CLASSIFICACAO_TRIBUTARIA ct ON tc.TRCL_CLTR_ID = ct.CLTR_ID \
         AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
         INNER JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID \
         AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data) \
         INNER JOIN TRATAMENTO_TRIBUTARIO tt ON tt.TRTR_ID = tc.TRCL_TRTR_ID \
         AND :data BETWEEN tt.TRTR_INICIO_VIGENCIA AND COALESCE(tt.TRTR_FIM_VIGENCIA, :data) \
         INNER JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID AND tst.TRST_TBTO_ID = 2 \
         AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
         WHERE ct.CLTR_CD = :codigoClassificacaoTributaria \
         AND :data BETWEEN tc.TRCL_INICIO_VIGENCIA AND COALESCE(tc.TRCL_FIM_VIGENCIA, :data) \
         LIMIT 1",
        &[(":codigoClassificacaoTributaria", &cod as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    let row = match l.first() {
        Some(r) => r,
        None => return Err(Falha::classificacao_nao_encontrada(&cod, &sigla, &data)),
    };
    let id = int(row, 0).unwrap_or(0);
    let tipos = tipos_dfe(d, id, &data)?;
    let nome = param::sigla_dfe(&sigla)?;
    let valido = tipos.iter().any(|t| match t.get("sigla").and_then(|s| s.as_str()) {
        Some(s) => param::normalizar_sigla(s) == nome,
        None => false,
    });
    let j = Json::obj()
        .put("siglaDfeInformado", Json::Str(sigla))
        .put("validoParaSiglaDfeInformado", Json::Bool(valido))
        .opt("nomenclatura", js(row, 1))
        .put("exigeGrupoTributacaoRegular", Json::Bool(bool_int(row, 2)))
        .put("permiteDiferimento", Json::Bool(bool_int(row, 3)))
        .put("possibilidadeCreditoPresumido", Json::Bool(int(row, 4) == Some(1)))
        .put("exigeGrupoIbsCbs", Json::Bool(int(row, 5) == Some(1)))
        .build();
    Ok(Saida::novo(j, Cache::Padrao))
}

/// Rota 23.
pub fn fundamentacoes(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    let l = d.db.linhas(
        "SELECT ct.CLTR_CD, ct.CLTR_DESCRICAO, st.SITR_CD, st.SITR_DESCRICAO, fl.FDLG_TEXTO, fl.FDLG_TEXTO_CURTO, \
         fl.FDLG_REFERENCIA_NORMATIVA, st.SITR_ID \
         FROM FUNDAMENTACAO_CLASSIFICACAO fc \
         JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = fc.FDCL_CLTR_ID \
         JOIN SITUACAO_TRIBUTARIA st ON st.SITR_ID = ct.CLTR_SITR_ID \
         JOIN FUNDAMENTACAO_LEGAL fl ON fl.FDLG_ID = fc.FDCL_FDLG_ID \
         WHERE :data BETWEEN fc.FDCL_INICIO_VIGENCIA AND COALESCE(fc.FDCL_FIM_VIGENCIA, :data) \
         ORDER BY ct.CLTR_CD",
        &[(":data", &data as &dyn ToSql)],
    )?;
    let mut v = Vec::new();
    for row in &l {
        let sit = int(row, 7).unwrap_or(0);
        let t = d.db.linhas(
            "SELECT t.TRST_TBTO_ID FROM TRIBUTO_SITUACAO_TRIBUTARIA t JOIN SITUACAO_TRIBUTARIA s ON t.TRST_SITR_ID = s.SITR_ID \
             WHERE t.TRST_SITR_ID = :idSituacaoTributaria \
             AND :data BETWEEN t.TRST_INICIO_VIGENCIA AND COALESCE(t.TRST_FIM_VIGENCIA, :data) LIMIT 1",
            &[(":idSituacaoTributaria", &sit as &dyn ToSql), (":data", &data as &dyn ToSql)],
        )?;
        let tributo = match t.first().and_then(|x| int(x, 0)) {
            Some(x) => x,
            // `String.format` com `s%` no texto-base lança `IllegalFormatException`: o Java responde 500.
            None => return Err(Falha::sistema("Erro ao montar a mensagem de tributo não encontrado")),
        };
        if tributo == 1 {
            continue;
        }
        v.push(
            Json::obj()
                .opt("codigoClassificacaoTributaria", js(row, 0))
                .opt("descricaoClassificacaoTributaria", js(row, 1))
                .opt("codigoSituacaoTributaria", js(row, 2))
                .opt("descricaoSituacaoTributaria", js(row, 3))
                .put("conjuntoTributo", Json::str("CBS e IBS"))
                .opt("texto", js(row, 4))
                .opt("textoCurto", js(row, 5))
                .opt("referenciaNormativa", js(row, 6))
                .build(),
        );
    }
    Ok(lista(v, Cache::Padrao))
}
