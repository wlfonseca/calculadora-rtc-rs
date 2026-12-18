//! NCM, NBS, vínculos com classificações, validações de NCM/NBS aplicáveis e nomenclatura (rotas 14 a 22 e 29).

use super::cadastros::{jd, js};
use super::db::{int, txt, Linha};
use super::erro::Falha;
use super::param;
use super::saida::{Cache, Saida};
use super::{Dados, Res};
use crate::http::Request;
use crate::json::Json;
use rusqlite::types::Value;
use rusqlite::ToSql;

/// `buscarClassificacaoTributaria(codigo, tributo, data)`: (id, nomenclatura) ou 404.
fn classificacao_cbs_ibs(d: &Dados, cod: &str, data: &str) -> Result<(i64, Option<String>), Falha> {
    let l = d.db.linhas(
        "SELECT ct.CLTR_ID AS id, ct.CLTR_CD AS codigo, ct.CLTR_NOMENCLATURA AS nomenclatura, st.SITR_CD AS cst \
         FROM CLASSIFICACAO_TRIBUTARIA ct JOIN SITUACAO_TRIBUTARIA st ON ct.CLTR_SITR_ID = st.SITR_ID \
         JOIN TRIBUTO_SITUACAO_TRIBUTARIA tst ON tst.TRST_SITR_ID = st.SITR_ID \
         JOIN TRIBUTO tb ON tst.TRST_TBTO_ID = tb.TBTO_ID \
         WHERE ct.CLTR_CD = :codigo AND tb.TBTO_ID = :idTributo \
         AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
         AND :data BETWEEN st.SITR_INICIO_VIGENCIA AND COALESCE(st.SITR_FIM_VIGENCIA, :data) \
         AND :data BETWEEN tst.TRST_INICIO_VIGENCIA AND COALESCE(tst.TRST_FIM_VIGENCIA, :data) \
         AND :data BETWEEN tb.TBTO_INICIO_VIGENCIA AND COALESCE(tb.TBTO_FIM_VIGENCIA, :data)",
        &[(":codigo", &cod as &dyn ToSql), (":idTributo", &2i64 as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    match l.len() {
        0 => Err(Falha::classificacao_nao_encontrada(cod, "CBS e IBS", data)),
        1 => Ok((int(&l[0], 0).unwrap_or(0), txt(&l[0], 2).map(|s| s.to_string()))),
        // `IncorrectResultSizeDataAccessException` sem tratamento: 500.
        _ => Err(Falha::sistema("query did not return a unique result")),
    }
}

fn nbs_ou_ncm_digitos(nome: &str, v: &str) -> Result<(), Falha> {
    if !param::so_digitos(v) {
        let mut m = String::from("O campo ");
        m.push_str(nome);
        m.push_str(" deve conter somente dígitos.");
        return Err(Falha::sistema(&m));
    }
    Ok(())
}

pub(super) fn existe_ncm(d: &Dados, ncm: &str, data: &str) -> Result<bool, Falha> {
    d.db.existe(
        "SELECT EXISTS (SELECT 1 FROM NCM n WHERE n.NCM_CD = :codigo \
         AND :data BETWEEN n.NCM_INICIO_VIGENCIA AND COALESCE(n.NCM_FIM_VIGENCIA, :data))",
        &[(":codigo", &ncm as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )
}

pub(super) fn existe_nbs(d: &Dados, nbs: &str, data: &str) -> Result<bool, Falha> {
    d.db.existe(
        "SELECT EXISTS (SELECT 1 FROM NBS n WHERE n.NBS_CD = :codigo \
         AND :data BETWEEN n.NBS_INICIO_VIGENCIA AND COALESCE(n.NBS_FIM_VIGENCIA, :data))",
        &[(":codigo", &nbs as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )
}

fn descricao_ncm(d: &Dados, ncm: &str, limite: i64, data: &str) -> Result<Option<Json>, Falha> {
    let l = d.db.linhas(
        "SELECT LTRIM(RTRIM(n.NCM_DESCRICAO, ' '), ' -') FROM NCM n WHERE n.NCM_CD = SUBSTR(:codigo, 1, :limite) \
         AND :data BETWEEN n.NCM_INICIO_VIGENCIA AND COALESCE(n.NCM_FIM_VIGENCIA, :data)",
        &[(":codigo", &ncm as &dyn ToSql), (":limite", &limite as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().and_then(|r| js(r, 0)))
}

fn descricao_nbs(d: &Dados, nbs: &str, limite: i64, data: &str) -> Result<Option<Json>, Falha> {
    let l = d.db.linhas(
        "SELECT LTRIM(RTRIM(n.NBS_DESCRICAO, ' '), ' -') FROM NBS n WHERE n.NBS_CD = SUBSTR(:codigo, 1, :limite) \
         AND :data BETWEEN n.NBS_INICIO_VIGENCIA AND COALESCE(n.NBS_FIM_VIGENCIA, :data)",
        &[(":codigo", &nbs as &dyn ToSql), (":limite", &limite as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().and_then(|r| js(r, 0)))
}

/// Alíquota ad valorem do Imposto Seletivo para o NCM: `Some(valor)` se há linha (o valor pode ser nulo).
pub(super) fn ad_valorem_produto(d: &Dados, ncm: &str, data: &str) -> Result<Option<Option<Json>>, Falha> {
    let l = d.db.linhas(
        "SELECT CAST(aadv.AADV_VALOR AS TEXT) FROM ALIQUOTA_AD_VALOREM_PRODUTO a \
         JOIN ALIQUOTA_AD_VALOREM aadv ON aadv.AADV_ID = a.AAVP_AADV_ID \
         WHERE EXISTS (SELECT 1 FROM NCM n WHERE n.NCM_CD = :ncm) \
         AND a.AAVP_NCM_CD = SUBSTR(:ncm, 1, LENGTH(a.AAVP_NCM_CD)) AND aadv.AADV_TBTO_ID = :idTributo \
         AND :data BETWEEN a.AAVP_INICIO_VIGENCIA AND COALESCE(a.AAVP_FIM_VIGENCIA, :data) \
         AND NOT EXISTS (SELECT 1 FROM EXCECAO_AD_VALOREM_PRODUTO e WHERE e.EAVP_NCM_CD = SUBSTR(:ncm, 1, LENGTH(e.EAVP_NCM_CD)) \
         AND e.EAVP_AAVP_ID = a.AAVP_ID AND :data BETWEEN e.EAVP_INICIO_VIGENCIA AND COALESCE(e.EAVP_FIM_VIGENCIA, :data)) \
         AND NOT EXISTS (SELECT 1 FROM EXCECAO_AD_VALOREM_PRODUTO e WHERE e.EAVP_NCM_CD = SUBSTR(a.AAVP_NCM_CD, 1, LENGTH(e.EAVP_NCM_CD)) \
         AND e.EAVP_AAVP_ID = a.AAVP_ID AND :data BETWEEN e.EAVP_INICIO_VIGENCIA AND COALESCE(e.EAVP_FIM_VIGENCIA, :data)) \
         ORDER BY LENGTH(a.AAVP_NCM_CD) DESC LIMIT 1",
        &[(":ncm", &ncm as &dyn ToSql), (":idTributo", &1i64 as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().map(|r| jd(r, 0)))
}

/// Alíquota ad rem do Imposto Seletivo para o NCM: valor (pode ser nulo) e sigla da unidade.
pub(super) fn ad_rem_produto(d: &Dados, ncm: &str, data: &str) -> Result<Option<(Option<Json>, Option<Json>)>, Falha> {
    let l = d.db.linhas(
        "SELECT CAST(ar.AARE_VALOR AS TEXT), um.UNMD_SIGLA FROM ALIQUOTA_AD_REM_PRODUTO a \
         JOIN ALIQUOTA_AD_REM ar ON ar.AARE_ID = a.AARP_AARE_ID JOIN UNIDADE_MEDIDA um ON um.UNMD_ID = ar.AARE_UNMD_ID \
         WHERE EXISTS (SELECT 1 FROM NCM n WHERE n.NCM_CD = :ncm) AND ar.AARE_TBTO_ID = :idTributo \
         AND a.AARP_NCM_CD = SUBSTR(:ncm, 1, LENGTH(a.AARP_NCM_CD)) \
         AND :data BETWEEN a.AARP_INICIO_VIGENCIA AND COALESCE(a.AARP_FIM_VIGENCIA, :data) \
         AND NOT EXISTS (SELECT 1 FROM EXCECAO_AD_REM_PRODUTO e WHERE e.EARP_NCM_CD = SUBSTR(:ncm, 1, LENGTH(e.EARP_NCM_CD)) \
         AND e.EARP_AARP_ID = a.AARP_ID AND :data BETWEEN e.EARP_INICIO_VIGENCIA AND COALESCE(e.EARP_FIM_VIGENCIA, :data)) \
         AND NOT EXISTS (SELECT 1 FROM EXCECAO_AD_REM_PRODUTO e WHERE e.EARP_NCM_CD = SUBSTR(a.AARP_NCM_CD, 1, LENGTH(e.EARP_NCM_CD)) \
         AND e.EARP_AARP_ID = a.AARP_ID AND :data BETWEEN e.EARP_INICIO_VIGENCIA AND COALESCE(e.EARP_FIM_VIGENCIA, :data)) \
         ORDER BY LENGTH(a.AARP_NCM_CD) DESC LIMIT 1",
        &[(":ncm", &ncm as &dyn ToSql), (":idTributo", &1i64 as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(l.first().map(|r| (jd(r, 0), js(r, 1))))
}

/// Alíquota ad valorem do Imposto Seletivo para o NBS (sem `LIMIT`: mais de uma linha é erro).
pub(super) fn ad_valorem_servico(d: &Dados, nbs: &str, data: &str) -> Result<Option<Option<Json>>, Falha> {
    let sem_classificacao = Value::Null;
    let l = d.db.linhas(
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
        &[
            (":nbs", &nbs as &dyn ToSql),
            (":idTributo", &1i64 as &dyn ToSql),
            (":idClassificacaoTributaria", &sem_classificacao as &dyn ToSql),
            (":data", &data as &dyn ToSql),
        ],
    )?;
    if l.len() > 1 {
        return Err(Falha::generico_validacao("Consulta retornou múltiplos valores quando apenas um era esperado."));
    }
    Ok(l.first().map(|r| jd(r, 0)))
}

/// Rota 18.
pub fn ncm(d: &Dados, r: &Request) -> Res {
    let ncm = param::texto(r, "ncm")?;
    let data = param::data(r, "data")?;
    nbs_ou_ncm_digitos("NCM", &ncm)?;
    if !existe_ncm(d, &ncm, &data)? {
        return Err(Falha::ncm_nao_encontrada(&ncm, &data));
    }
    let valorem = ad_valorem_produto(d, &ncm, &data)?;
    let rem = ad_rem_produto(d, &ncm, &data)?;
    let tem_valorem = valorem.is_some();
    let tem_rem = rem.is_some();
    let (valor_valorem, valor_rem, unidade) = match (valorem, rem) {
        (v, Some((rv, un))) => (v.flatten(), rv, un),
        (v, None) => (v.flatten(), None, None),
    };
    let j = Json::obj()
        .put("tributadoPeloImpostoSeletivo", Json::Bool(tem_valorem || tem_rem))
        .put("temAliquotaAdValorem", Json::Bool(tem_valorem))
        .put("temAliquotaAdRem", Json::Bool(tem_rem))
        .opt("aliquotaAdValorem", valor_valorem)
        .opt("aliquotaAdRem", valor_rem)
        .opt("capitulo", descricao_ncm(d, &ncm, 2, &data)?)
        .opt("posicao", descricao_ncm(d, &ncm, 4, &data)?)
        .opt("subposicao", descricao_ncm(d, &ncm, 6, &data)?)
        .opt("item", descricao_ncm(d, &ncm, 7, &data)?)
        .opt("subitem", descricao_ncm(d, &ncm, 8, &data)?)
        .opt("unidade", unidade)
        .build();
    Ok(Saida::novo(j, Cache::Padrao).com_aviso((tem_valorem || tem_rem) && param::dados_simulados(&data)))
}

/// Rota 19.
pub fn ncm_vigentes(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    let l = d.db.linhas(
        "SELECT DISTINCT n.NCM_CD, n.NCM_DESCRICAO FROM NCM n \
         WHERE :data BETWEEN n.NCM_INICIO_VIGENCIA AND COALESCE(n.NCM_FIM_VIGENCIA, :data) AND LENGTH(n.NCM_CD) = 8 \
         ORDER BY n.NCM_CD",
        &[(":data", &data as &dyn ToSql)],
    )?;
    let v = l.iter().map(|r| Json::obj().opt("ncm", js(r, 0)).opt("descricao", js(r, 1)).build()).collect();
    Ok(Saida::novo(Json::Arr(v), Cache::UmaHora))
}

/// Rota 20.
pub fn nbs(d: &Dados, r: &Request) -> Res {
    let nbs = param::texto(r, "nbs")?;
    let data = param::data(r, "data")?;
    nbs_ou_ncm_digitos("NBS", &nbs)?;
    if !existe_nbs(d, &nbs, &data)? {
        return Err(Falha::nbs_nao_encontrada(&nbs, &data));
    }
    let valorem = ad_valorem_servico(d, &nbs, &data)?;
    let tem = valorem.is_some();
    let j = Json::obj()
        .put("tributadoPeloImpostoSeletivo", Json::Bool(tem))
        .put("temAliquotaAdValorem", Json::Bool(tem))
        .opt("aliquotaAdValorem", valorem.flatten())
        .opt("capitulo", descricao_nbs(d, &nbs, 5, &data)?)
        .opt("posicao", descricao_nbs(d, &nbs, 6, &data)?)
        .opt("subposicao1", descricao_nbs(d, &nbs, 7, &data)?)
        .opt("subposicao2", descricao_nbs(d, &nbs, 8, &data)?)
        .opt("item", descricao_nbs(d, &nbs, 9, &data)?)
        .build();
    Ok(Saida::novo(j, Cache::Padrao).com_aviso(tem && param::dados_simulados(&data)))
}

fn nbs_lista_json(l: &[Linha]) -> Json {
    Json::Arr(l.iter().map(|r| Json::obj().opt("codigo", js(r, 0)).opt("descricao", js(r, 1)).build()).collect())
}

fn lista_nbs(d: &Dados, data: &str) -> Result<Vec<Linha>, Falha> {
    d.db.linhas(
        "SELECT n.NBS_CD, n.NBS_DESCRICAO FROM NBS n \
         WHERE :data BETWEEN n.NBS_INICIO_VIGENCIA AND COALESCE(n.NBS_FIM_VIGENCIA, :data) AND LENGTH(n.NBS_CD) = 9 \
         ORDER BY n.NBS_CD",
        &[(":data", &data as &dyn ToSql)],
    )
}

/// Rota 21.
pub fn nbs_lista(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    Ok(Saida::novo(nbs_lista_json(&lista_nbs(d, &data)?), Cache::Padrao))
}

/// Rota 22.
pub fn nbs_aplicaveis(d: &Dados, r: &Request) -> Res {
    let cod = param::texto(r, "cClassTrib")?;
    let data = param::data(r, "data")?;
    if !param::so_digitos_de(&cod, 6) {
        return Err(Falha::validacao());
    }
    let (id, nomenclatura) = classificacao_cbs_ibs(d, &cod, &data)?;
    let tem_nbs = match nomenclatura {
        Some(n) => n.contains("NBS"),
        None => return Err(Falha::sistema("A nomenclatura da classificação é nula")),
    };
    if !tem_nbs {
        return Ok(Saida::novo(Json::Arr(Vec::new()), Cache::Padrao));
    }
    let tem_vinculo = d.db.existe(
        "SELECT CASE WHEN COUNT(*) > 0 THEN 1 ELSE 0 END FROM NBS_APLICAVEL n \
         JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = n.NBSA_CLTR_ID WHERE ct.CLTR_ID = :classificacaoId",
        &[(":classificacaoId", &id as &dyn ToSql)],
    )?;
    if !tem_vinculo {
        return Ok(Saida::novo(nbs_lista_json(&lista_nbs(d, &data)?), Cache::Padrao));
    }
    let l = d.db.linhas(
        "SELECT DISTINCT nbs.NBS_CD, nbs.NBS_DESCRICAO FROM NBS_APLICAVEL n JOIN NBS nbs ON nbs.NBS_CD = n.NBSA_NBS_CD \
         LEFT JOIN EXCECAO_NBS_APLICAVEL e ON e.ENBS_NBSA_ID = n.NBSA_ID \
         AND :data BETWEEN e.ENBS_INICIO_VIGENCIA AND COALESCE(e.ENBS_FIM_VIGENCIA, :data) \
         JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = n.NBSA_CLTR_ID \
         WHERE ct.CLTR_ID = :classificacaoId AND :data BETWEEN n.NBSA_INICIO_VIGENCIA AND COALESCE(n.NBSA_FIM_VIGENCIA, :data) \
         AND :data BETWEEN nbs.NBS_INICIO_VIGENCIA AND COALESCE(nbs.NBS_FIM_VIGENCIA, :data) \
         AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
         AND e.ENBS_ID IS NULL AND LENGTH(nbs.NBS_CD) = 9 ORDER BY nbs.NBS_CD",
        &[(":classificacaoId", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    Ok(Saida::novo(nbs_lista_json(&l), Cache::Padrao))
}

/// Rota 14.
pub fn classificacoes_por_nbs(d: &Dados, r: &Request) -> Res {
    let nbs = param::texto(r, "nbs")?;
    let data = param::data(r, "data")?;
    if !param::so_digitos_de(&nbs, 9) {
        return Err(Falha::validacao());
    }
    if !existe_nbs(d, &nbs, &data)? {
        return Err(Falha::nbs_nao_encontrada(&nbs, &data));
    }
    let vinculadas = d.db.linhas(
        "SELECT ct.CLTR_CD FROM NBS_APLICAVEL n JOIN CLASSIFICACAO_TRIBUTARIA ct ON ct.CLTR_ID = n.NBSA_CLTR_ID \
         LEFT JOIN EXCECAO_NBS_APLICAVEL e ON e.ENBS_NBSA_ID = n.NBSA_ID \
         AND :data BETWEEN e.ENBS_INICIO_VIGENCIA AND COALESCE(e.ENBS_FIM_VIGENCIA, :data) \
         WHERE n.NBSA_NBS_CD = :nbs AND :data BETWEEN n.NBSA_INICIO_VIGENCIA AND COALESCE(n.NBSA_FIM_VIGENCIA, :data) \
         AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) AND e.ENBS_ID IS NULL",
        &[(":nbs", &nbs as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    let sem_vinculo = d.db.linhas(
        "SELECT ct.CLTR_CD FROM CLASSIFICACAO_TRIBUTARIA ct WHERE (ct.CLTR_NOMENCLATURA LIKE '%NBS%') \
         AND :data BETWEEN ct.CLTR_INICIO_VIGENCIA AND COALESCE(ct.CLTR_FIM_VIGENCIA, :data) \
         AND ct.CLTR_ID NOT IN (SELECT n.NBSA_CLTR_ID FROM NBS_APLICAVEL n \
         WHERE :data BETWEEN n.NBSA_INICIO_VIGENCIA AND COALESCE(n.NBSA_FIM_VIGENCIA, :data))",
        &[(":data", &data as &dyn ToSql)],
    )?;
    let v = vinculadas.iter().chain(sem_vinculo.iter()).filter_map(|r| js(r, 0)).collect();
    Ok(Saida::novo(Json::Arr(v), Cache::Padrao))
}

/// Qual dos dois (NCM ou NBS) a validação trata.
#[derive(Clone, Copy)]
pub(super) enum Nom {
    Ncm,
    Nbs,
}

impl Nom {
    fn rotulo(self) -> &'static str {
        match self {
            Nom::Ncm => "NCM",
            Nom::Nbs => "NBS",
        }
    }

    /// (tabela de aplicáveis, prefixo da tabela de aplicáveis, tabela de exceções, prefixo das exceções)
    fn tabelas(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Nom::Ncm => ("NCM_APLICAVEL", "NCMA", "EXCECAO_NCM_APLICAVEL", "ENCM"),
            Nom::Nbs => ("NBS_APLICAVEL", "NBSA", "EXCECAO_NBS_APLICAVEL", "ENBS"),
        }
    }
}

pub(super) fn sql_tem(n: Nom) -> String {
    let (ta, pa, _, _) = n.tabelas();
    let mut s = String::from("SELECT EXISTS (SELECT 1 FROM ");
    s.push_str(ta);
    s.push_str(" n WHERE n.");
    s.push_str(pa);
    s.push_str("_CLTR_ID = :id AND :data BETWEEN n.");
    s.push_str(pa);
    s.push_str("_INICIO_VIGENCIA AND COALESCE(n.");
    s.push_str(pa);
    s.push_str("_FIM_VIGENCIA, :data))");
    s
}

pub(super) fn sql_aplicavel(n: Nom) -> String {
    let (ta, pa, _, _) = n.tabelas();
    let mut s = String::from("SELECT EXISTS (SELECT 1 FROM ");
    s.push_str(ta);
    s.push_str(" n WHERE n.");
    s.push_str(pa);
    s.push_str("_");
    s.push_str(n.rotulo());
    s.push_str("_CD = SUBSTR(:cod, 1, LENGTH(n.");
    s.push_str(pa);
    s.push_str("_");
    s.push_str(n.rotulo());
    s.push_str("_CD)) AND n.");
    s.push_str(pa);
    s.push_str("_CLTR_ID = :id AND :data BETWEEN n.");
    s.push_str(pa);
    s.push_str("_INICIO_VIGENCIA AND COALESCE(n.");
    s.push_str(pa);
    s.push_str("_FIM_VIGENCIA, :data))");
    s
}

pub(super) fn sql_excecao(n: Nom) -> String {
    let (ta, pa, te, pe) = n.tabelas();
    let r = n.rotulo();
    let mut s = String::from("SELECT EXISTS (SELECT 1 FROM ");
    s.push_str(te);
    s.push_str(" e JOIN ");
    s.push_str(ta);
    s.push_str(" n ON n.");
    s.push_str(pa);
    s.push_str("_ID = e.");
    s.push_str(pe);
    s.push_str("_");
    s.push_str(pa);
    s.push_str("_ID WHERE n.");
    s.push_str(pa);
    s.push_str("_");
    s.push_str(r);
    s.push_str("_CD = SUBSTR(:cod, 1, LENGTH(n.");
    s.push_str(pa);
    s.push_str("_");
    s.push_str(r);
    s.push_str("_CD)) AND e.");
    s.push_str(pe);
    s.push_str("_");
    s.push_str(r);
    s.push_str("_CD = SUBSTR(:cod, 1, LENGTH(e.");
    s.push_str(pe);
    s.push_str("_");
    s.push_str(r);
    s.push_str("_CD)) AND n.");
    s.push_str(pa);
    s.push_str("_CLTR_ID = :id AND :data BETWEEN e.");
    s.push_str(pe);
    s.push_str("_INICIO_VIGENCIA AND COALESCE(e.");
    s.push_str(pe);
    s.push_str("_FIM_VIGENCIA, :data))");
    s
}

pub(super) fn sql_sem_excecao(n: Nom) -> String {
    let (ta, pa, te, pe) = n.tabelas();
    let r = n.rotulo();
    let mut s = String::from("SELECT EXISTS (SELECT 1 FROM ");
    s.push_str(ta);
    s.push_str(" n LEFT JOIN ");
    s.push_str(te);
    s.push_str(" e ON e.");
    s.push_str(pe);
    s.push_str("_");
    s.push_str(pa);
    s.push_str("_ID = n.");
    s.push_str(pa);
    s.push_str("_ID WHERE n.");
    s.push_str(pa);
    s.push_str("_");
    s.push_str(r);
    s.push_str("_CD = SUBSTR(:cod, 1, LENGTH(n.");
    s.push_str(pa);
    s.push_str("_");
    s.push_str(r);
    s.push_str("_CD)) AND n.");
    s.push_str(pa);
    s.push_str("_CLTR_ID = :id AND :data BETWEEN n.");
    s.push_str(pa);
    s.push_str("_INICIO_VIGENCIA AND COALESCE(n.");
    s.push_str(pa);
    s.push_str("_FIM_VIGENCIA, :data) AND (e.");
    s.push_str(pe);
    s.push_str("_ID IS NULL OR :data NOT BETWEEN e.");
    s.push_str(pe);
    s.push_str("_INICIO_VIGENCIA AND COALESCE(e.");
    s.push_str(pe);
    s.push_str("_FIM_VIGENCIA, :data)))");
    s
}

/// `validarNcmAplicavel`/`validarNbsAplicavel`: valor e tamanho do código, classificação (404) e `criticar`.
fn validar(d: &Dados, r: &Request, n: Nom) -> Res {
    let cod_class = param::texto(r, "cClassTrib")?;
    let (nome_param, tamanho, chave) = match n {
        Nom::Ncm => ("ncm", 8usize, "ncm"),
        Nom::Nbs => ("nbs", 9usize, "nbs"),
    };
    let codigo = param::texto(r, nome_param)?;
    let data = param::data(r, "dataOcorrenciaFatoGerador")?;
    nbs_ou_ncm_digitos(n.rotulo(), &codigo)?;
    if codigo.len() != tamanho {
        let mut m = String::from("O campo ");
        m.push_str(n.rotulo());
        m.push_str(" deve ter exatamente ");
        m.push_str(&tamanho.to_string());
        m.push_str(" dígitos.");
        return Err(Falha::sistema(&m));
    }
    let (id, _) = classificacao_cbs_ibs(d, &cod_class, &data)?;
    let tem = d.db.existe(&sql_tem(n), &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)])?;
    let mut valido = true;
    if tem {
        let p: [(&str, &dyn ToSql); 3] = [(":cod", &codigo as &dyn ToSql), (":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)];
        if !d.db.existe(&sql_aplicavel(n), &p)? {
            valido = false;
        } else if d.db.existe(&sql_excecao(n), &p)? && !d.db.existe(&sql_sem_excecao(n), &p)? {
            valido = false;
        }
    }
    let j = Json::obj()
        .put("cClassTrib", Json::Str(cod_class))
        .put(chave, Json::Str(codigo))
        .put("dataOcorrenciaFatoGerador", Json::Str(data))
        .put("valido", Json::Bool(valido))
        .build();
    Ok(Saida::novo(j, Cache::UmaHoraManual))
}

/// Rota 16.
pub fn nbs_aplicavel(d: &Dados, r: &Request) -> Res {
    validar(d, r, Nom::Nbs)
}

/// Rota 17.
pub fn ncm_aplicavel(d: &Dados, r: &Request) -> Res {
    validar(d, r, Nom::Ncm)
}

/// Rota 29.
pub fn nomenclatura(d: &Dados, r: &Request) -> Res {
    let sigla = param::caminho(r, "siglaDfe");
    let cod = param::caminho(r, "cClassTrib");
    let data = param::data(r, "data")?;
    let (id, _) = classificacao_cbs_ibs(d, &cod, &data)?;
    // tipos de DF-e vigentes, só a sigla gravada
    let tipos = d.db.linhas(
        "SELECT td.TPDF_SIGLA FROM TIPO_DFE_CLASSIFICACAO t JOIN TIPO_DFE td ON td.TPDF_ID = t.TDCL_TPDF_ID \
         WHERE t.TDCL_CLTR_ID = :id AND t.TDCL_INICIO_VIGENCIA <= :data \
         AND (t.TDCL_FIM_VIGENCIA IS NULL OR t.TDCL_FIM_VIGENCIA >= :data)",
        &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
    )?;
    let nome = param::sigla_dfe(&sigla)?;
    let compativel = tipos.iter().any(|t| txt(t, 0).map(param::normalizar_sigla).as_deref() == Some(nome.as_str()));
    let resultado = if !compativel {
        "SEM"
    } else {
        let ncm_ap = d.db.existe(
            "SELECT EXISTS (SELECT 1 FROM NCM_APLICAVEL n WHERE n.NCMA_CLTR_ID = :id \
             AND :data BETWEEN n.NCMA_INICIO_VIGENCIA AND COALESCE(n.NCMA_FIM_VIGENCIA, :data))",
            &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
        )?;
        let nbs_ap = d.db.existe(
            "SELECT EXISTS (SELECT 1 FROM NBS_APLICAVEL n WHERE n.NBSA_CLTR_ID = :id \
             AND :data BETWEEN n.NBSA_INICIO_VIGENCIA AND COALESCE(n.NBSA_FIM_VIGENCIA, :data))",
            &[(":id", &id as &dyn ToSql), (":data", &data as &dyn ToSql)],
        )?;
        decidir(&nome, &cod, ncm_ap, nbs_ap)
    };
    let sem = resultado == "SEM";
    let j = Json::obj()
        .put("siglaDfe", Json::Str(sigla))
        .put("cClassTrib", Json::Str(cod))
        .put("data", Json::Str(data))
        .put("nomenclatura", Json::str(resultado))
        .put("obrigatorio", Json::Bool(!sem))
        .put("ncmOpcional", Json::Bool(sem && (nome == "NFE" || nome == "NFCE")))
        .put("nbsOpcional", Json::Bool(sem && nome == "NFSE"))
        .build();
    Ok(Saida::novo(j, Cache::UmaHora))
}

/// `NomenclaturaService.determinarResultado`.
pub(super) fn decidir(sigla: &str, cod: &str, ncm: bool, nbs: bool) -> &'static str {
    let ncm_aplicavel = matches!(sigla, "NFSE" | "NFE" | "NFCE");
    let nbs_aplicavel = sigla == "NFSE";
    if cod == "200038" {
        return match sigla {
            "NFE" | "NFCE" => "EXCECAO_NCM",
            "NFSE" => "EXCECAO_NBS",
            _ => "SEM",
        };
    }
    if ncm_aplicavel && !nbs_aplicavel {
        return if ncm { "NCM" } else { "SEM" };
    }
    if nbs_aplicavel {
        return match (ncm, nbs) {
            (true, true) => "MISTO",
            (true, false) => "NCM",
            (false, true) => "NBS",
            (false, false) => "SEM",
        };
    }
    "SEM"
}
