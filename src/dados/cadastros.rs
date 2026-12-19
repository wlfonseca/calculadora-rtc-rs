//! Rotas de cadastros e tabelas pequenas: UF, municípios, versão, grupos de DF-e e de atores,
//! redutores, transferências e catálogo de erros.

use super::catalogo::ERROS;
use super::db::{int, txt, Linha};
use super::erro::{hoje, Falha};
use super::param;
use super::real::de_texto_sqlite;
use super::saida::{Cache, Saida};
use super::{Dados, Res};
use crate::http::Request;
use crate::json::Json;
use rusqlite::types::Value;
use rusqlite::ToSql;

pub(super) fn js(l: &Linha, i: usize) -> Option<Json> {
    txt(l, i).map(Json::str)
}

pub(super) fn jn(l: &Linha, i: usize) -> Option<Json> {
    int(l, i).map(Json::int)
}

/// Coluna `REAL` lida como texto (`CAST(... AS TEXT)`) e escrita como o `BigDecimal` do Java.
pub(super) fn jd(l: &Linha, i: usize) -> Option<Json> {
    txt(l, i).and_then(de_texto_sqlite).map(|d| Json::dec(&d))
}

pub fn ufs(d: &Dados, _r: &Request) -> Res {
    let l = d.db.linhas("SELECT UF_CD, UF_NOME, UF_SIGLA FROM UF", &[])?;
    let v = l
        .iter()
        .map(|r| Json::obj().opt("sigla", js(r, 2)).opt("nome", js(r, 1)).opt("codigo", jn(r, 0)).build())
        .collect();
    Ok(Saida::novo(Json::Arr(v), Cache::UmaHora))
}

pub fn municipios(d: &Dados, r: &Request) -> Res {
    let sigla = param::texto(r, "siglaUf")?;
    let l = d.db.linhas(
        "SELECT m.MUNI_CD, m.MUNI_NOME, m.MUNI_UF_CD FROM MUNICIPIO m JOIN UF u ON u.UF_CD = m.MUNI_UF_CD \
         WHERE LOWER(u.UF_SIGLA) = LOWER(:uf)",
        &[(":uf", &sigla as &dyn ToSql)],
    )?;
    let v = l.iter().map(|r| Json::obj().opt("codigo", jn(r, 0)).opt("nome", js(r, 1)).build()).collect();
    Ok(Saida::novo(Json::Arr(v), Cache::UmaHora))
}

pub fn versao(d: &Dados, _r: &Request) -> Res {
    let l = d.db.linhas(
        "SELECT VRBD_VERSAO_BASE_DADO, VRBD_DESCRICAO, VRBD_DATA FROM VERSAO_BASE_DADO ORDER BY VRBD_ID DESC LIMIT 1",
        &[],
    )?;
    let r = match l.first() {
        Some(r) => r,
        None => return Err(Falha::sistema("Nenhuma versão de base de dados encontrada")),
    };
    // `VRBD_DATA` pode vir com hora (`AAAA-MM-DD 00:00:00`); o Java guarda só o `LocalDate`.
    let data = txt(r, 2).map(|s| s.chars().take(10).collect::<String>());
    let j = Json::obj()
        .put("versaoApp", Json::str(&d.versao_app))
        .put("descricaoVersaoApp", Json::str(&d.versao_app))
        .opt("versaoDb", js(r, 0))
        .opt("descricaoVersaoDb", js(r, 1))
        .opt("dataVersaoDb", data.map(|s| Json::Str(s)))
        .put("ambiente", Json::str(&d.ambiente))
        .build();
    Ok(Saida::novo(j, Cache::Padrao))
}

pub fn dfe_grupos(d: &Dados, r: &Request) -> Res {
    let data = match param::data_opc(r, "data")? {
        Some(v) => v,
        None => hoje(),
    };
    let l = d.db.linhas(
        "SELECT g.GRDF_ID AS grupo_id, g.GRDF_DESCRICAO AS grupo_titulo, t.TPDF_SIGLA AS tipo_sigla, \
         t.TPDF_DESCRICAO AS tipo_titulo, t.TPDF_TIPO AS tipo_modelo \
         FROM TIPO_DFE t JOIN GRUPO_DFE g ON t.TPDF_GRDF_ID = g.GRDF_ID \
         WHERE :data BETWEEN t.TPDF_INICIO_VIGENCIA AND COALESCE(t.TPDF_FIM_VIGENCIA, :data) \
         AND :data BETWEEN g.GRDF_INICIO_VIGENCIA AND COALESCE(g.GRDF_FIM_VIGENCIA, :data) \
         ORDER BY g.GRDF_ID ASC, t.TPDF_ID ASC",
        &[(":data", &data as &dyn ToSql)],
    )?;
    // (id do grupo, título, tipos)
    let mut grupos: Vec<(i64, Option<Json>, Vec<Json>)> = Vec::new();
    for row in &l {
        let id = int(row, 0).unwrap_or(0);
        if !grupos.iter().any(|g| g.0 == id) {
            grupos.push((id, js(row, 1), Vec::new()));
        }
        let g = grupos.iter_mut().find(|g| g.0 == id).map(|g| &mut g.2);
        if let Some(tipos) = g {
            let modelo = int(row, 4).map(|v| Json::Str(v.to_string()));
            let ordem = tipos.len() as i64 + 1;
            tipos.push(
                Json::obj()
                    .put("codigo", Json::Str(param::normalizar_sigla(txt(row, 2).unwrap_or(""))))
                    .opt("titulo", js(row, 3))
                    .opt("modelo", modelo)
                    .put("ordem", Json::int(ordem))
                    .build(),
            );
        }
    }
    let mut v = Vec::new();
    for (i, g) in grupos.into_iter().enumerate() {
        v.push(
            Json::obj()
                .put("id", Json::Str(g.0.to_string()))
                .opt("titulo", g.1)
                .put("ordem", Json::int(i as i64 + 1))
                .put("tipos", Json::Arr(g.2))
                .build(),
        );
    }
    Ok(Saida::novo(Json::Arr(v), Cache::UmaHora))
}

pub fn ator_grupos(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    let papel: Value = match r.query_param("papel") {
        None | Some("") => Value::Null,
        Some("FORNECEDOR") => Value::Text("Fornecedor".to_string()),
        Some("ADQUIRENTE") => Value::Text("Adquirente".to_string()),
        Some(v) => return Err(Falha::tipo("papel", v)),
    };
    let l = d.db.linhas(
        "SELECT g.GRAT_ID AS grupo_id, g.GRAT_DESCRICAO AS grupo_descricao, g.GRAT_ORDEM AS grupo_ordem, \
         a.ATOR_ID AS ator_id, a.ATOR_DESCRICAO AS ator_descricao, a.ATOR_ORDEM AS ator_ordem \
         FROM ATOR a JOIN GRUPO_ATOR g ON a.ATOR_GRAT_ID = g.GRAT_ID \
         WHERE a.ATOR_INICIO_VIGENCIA <= :data AND (a.ATOR_FIM_VIGENCIA IS NULL OR a.ATOR_FIM_VIGENCIA >= :data) \
         AND g.GRAT_INICIO_VIGENCIA <= :data AND (g.GRAT_FIM_VIGENCIA IS NULL OR g.GRAT_FIM_VIGENCIA >= :data) \
         AND (:papel IS NULL OR EXISTS (SELECT 1 FROM ATOR_CLASSIFICACAO ac WHERE ac.ATCL_ATOR_ID = a.ATOR_ID \
         AND ac.ATCL_IN_PAPEL = :papel AND ac.ATCL_INICIO_VIGENCIA <= :data \
         AND (ac.ATCL_FIM_VIGENCIA IS NULL OR ac.ATCL_FIM_VIGENCIA >= :data))) \
         ORDER BY g.GRAT_ORDEM ASC, a.ATOR_ORDEM ASC",
        &[(":data", &data as &dyn ToSql), (":papel", &papel as &dyn ToSql)],
    )?;
    // (id, descrição, ordem, atores)
    let mut grupos: Vec<(i64, Option<Json>, Option<Json>, Vec<Json>)> = Vec::new();
    for row in &l {
        let id = int(row, 0).unwrap_or(0);
        if !grupos.iter().any(|g| g.0 == id) {
            grupos.push((id, js(row, 1), jn(row, 2), Vec::new()));
        }
        if let Some(g) = grupos.iter_mut().find(|g| g.0 == id) {
            g.3.push(Json::obj().opt("id", jn(row, 3)).opt("descricao", js(row, 4)).opt("ordem", jn(row, 5)).build());
        }
    }
    let v = grupos
        .into_iter()
        .map(|g| {
            Json::obj()
                .put("id", Json::int(g.0))
                .opt("descricao", g.1)
                .opt("ordem", g.2)
                .put("atores", Json::Arr(g.3))
                .build()
        })
        .collect();
    Ok(Saida::novo(Json::Arr(v), Cache::UmaHora))
}

fn vigencias(d: &Dados, sql: &str) -> Res {
    let l = d.db.linhas(sql, &[])?;
    let v = l
        .iter()
        .map(|r| Json::obj().opt("valor", jd(r, 0)).opt("inicioVigencia", js(r, 1)).opt("fimVigencia", js(r, 2)).build())
        .collect();
    Ok(Saida::novo(Json::Arr(v), Cache::UmaHora))
}

pub fn redutores(d: &Dados, _r: &Request) -> Res {
    vigencias(
        d,
        "SELECT CAST(RCGO_VALOR AS TEXT), RCGO_INICIO_VIGENCIA, RCGO_FIM_VIGENCIA FROM REDUTOR_COMPRA_GOVERNAMENTAL \
         ORDER BY RCGO_INICIO_VIGENCIA ASC",
    )
}

pub fn transferencias_cbs(d: &Dados, _r: &Request) -> Res {
    vigencias(
        d,
        "SELECT CAST(TCEG_VALOR AS TEXT), TCEG_INICIO_VIGENCIA, TCEG_FIM_VIGENCIA FROM TRANSFERENCIA_CBS_ENTE_GOV \
         ORDER BY TCEG_INICIO_VIGENCIA ASC",
    )
}

/// Lista fixa em código no Java (`BigDecimal.ZERO` e `BigDecimal.valueOf(100)`: sem casa decimal).
pub fn transferencias_ibs(_d: &Dados, _r: &Request) -> Res {
    let a = Json::obj()
        .put("valor", Json::Num("0".to_string()))
        .put("inicioVigencia", Json::str("2026-01-01"))
        .put("fimVigencia", Json::str("2026-12-31"))
        .build();
    let b = Json::obj().put("valor", Json::Num("100".to_string())).put("inicioVigencia", Json::str("2027-01-01")).build();
    Ok(Saida::novo(Json::Arr(vec![a, b]), Cache::UmaHora))
}

/// `GET /api/calculadora/observabilidade/erros?codigo=`: constantes do código, não do banco.
pub fn erros(_d: &Dados, r: &Request) -> Res {
    let codigo = param::texto(r, "codigo")?;
    for (c, titulo, descricao) in ERROS {
        if *c == codigo {
            let j = Json::obj()
                .put("codigo", Json::str(c))
                .put("titulo", Json::str(titulo))
                .put("descricao", Json::str(descricao))
                .build();
            return Ok(Saida::novo(j, Cache::Padrao));
        }
    }
    Err(Falha::SemCorpo)
}
