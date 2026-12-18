//! Alíquotas de referência e própria (rotas 24 a 26): `AliquotaResultadoDTO` com a forma de aplicação já resolvida.

use super::db::txt;
use super::erro::Falha;
use super::param;
use super::real::de_texto_sqlite;
use super::saida::{Cache, Saida};
use super::{Dados, Res};
use crate::decimal::Decimal;
use crate::http::Request;
use crate::json::Json;
use rusqlite::types::Value;
use rusqlite::ToSql;

/// `AliquotaPadraoService.buscarAliquota`: (referência, alíquota própria já resolvida, forma de aplicação).
pub(super) fn resolver(
    d: &Dados,
    tributo: i64,
    uf: Option<i64>,
    municipio: Option<i64>,
    data: &str,
) -> Result<(Decimal, Option<Decimal>, Option<String>), Falha> {
    let vuf = uf.map(Value::Integer).unwrap_or(Value::Null);
    let vmun = municipio.map(Value::Integer).unwrap_or(Value::Null);
    let l = d.db.linhas(
        "SELECT CAST(r.ALRE_VALOR AS TEXT), CAST(p.ALPA_VALOR AS TEXT), p.ALPA_FORMA_APLICACAO \
         FROM ALIQUOTA_REFERENCIA r LEFT JOIN ALIQUOTA_PADRAO p ON p.ALPA_ALRE_ID = r.ALRE_ID \
         AND ((:municipio IS NULL AND p.ALPA_MUNI_CD IS NULL) OR (:municipio IS NOT NULL AND p.ALPA_MUNI_CD = :municipio)) \
         AND ((:codigoUf IS NULL AND p.ALPA_UF_CD IS NULL) OR (:codigoUf IS NOT NULL AND p.ALPA_UF_CD = :codigoUf)) \
         AND p.ALPA_INICIO_VIGENCIA <= :data AND (p.ALPA_FIM_VIGENCIA IS NULL OR p.ALPA_FIM_VIGENCIA >= :data) \
         WHERE r.ALRE_TBTO_ID = :idTributo AND r.ALRE_INICIO_VIGENCIA <= :data \
         AND (r.ALRE_FIM_VIGENCIA IS NULL OR r.ALRE_FIM_VIGENCIA >= :data)",
        &[
            (":municipio", &vmun as &dyn ToSql),
            (":codigoUf", &vuf as &dyn ToSql),
            (":data", &data as &dyn ToSql),
            (":idTributo", &tributo as &dyn ToSql),
        ],
    )?;
    let row = match l.len() {
        0 => return Err(Falha::aliquota_nao_encontrada(tributo, uf, municipio, data)),
        1 => &l[0],
        _ => return Err(Falha::sistema("query did not return a unique result")),
    };
    let referencia = txt(row, 0).and_then(de_texto_sqlite);
    let padrao = txt(row, 1).and_then(de_texto_sqlite);
    let forma = txt(row, 2);
    // Construtor compacto de `AliquotaResultadoDTO`.
    let referencia = match referencia {
        Some(v) => v,
        None => return Err(Falha::sistema("Alíquota de referência não encontrada")),
    };
    if referencia.signum() < 0 {
        return Err(Falha::negativa("Alíquota de referência não pode ter valor negativo"));
    }
    let mut propria: Option<Decimal> = padrao;
    if let Some(p) = &propria {
        if p.signum() < 0 {
            return Err(Falha::negativa("Alíquota padrão não pode ter valor negativo"));
        }
        let resolvida = match forma {
            None => return Err(Falha::sistema("Forma de aplicação da alíquota própria não definida")),
            Some("ACRESCIMO") => referencia.add(p),
            Some("DECRESCIMO") => referencia.subtract(p),
            Some(_) => p.clone(),
        };
        if resolvida.signum() < 0 {
            return Err(Falha::negativa("Alíquota aplicável resultante não pode ter valor negativo"));
        }
        propria = Some(resolvida);
    } else if forma.is_some() {
        return Err(Falha::sistema("Alíquota padrão não encontrada"));
    }
    Ok((referencia, propria, forma.map(|f| f.to_string())))
}

fn consultar(d: &Dados, tributo: i64, uf: Option<i64>, municipio: Option<i64>, data: &str) -> Res {
    let (referencia, propria, forma) = resolver(d, tributo, uf, municipio, data)?;
    let forma = forma.as_deref();
    let j = Json::obj()
        .put("aliquotaReferencia", Json::dec(&referencia))
        .opt("aliquotaPropria", propria.as_ref().map(Json::dec))
        .opt("formaAplicacao", forma.map(Json::str))
        .build();
    Ok(Saida::novo(j, Cache::Padrao).com_aviso(param::dados_simulados(data)))
}

/// Rota 24.
pub fn uniao(d: &Dados, r: &Request) -> Res {
    let data = param::data(r, "data")?;
    consultar(d, 2, None, None, &data)
}

/// Rota 25.
pub fn uf(d: &Dados, r: &Request) -> Res {
    let uf = param::longo(r, "codigoUf")?;
    let data = param::data(r, "data")?;
    consultar(d, 3, Some(uf), None, &data)
}

/// Rota 26.
pub fn municipio(d: &Dados, r: &Request) -> Res {
    let mun = param::longo(r, "codigoMunicipio")?;
    let data = param::data(r, "data")?;
    consultar(d, 4, None, Some(mun), &data)
}
