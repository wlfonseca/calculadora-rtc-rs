//! `GET /api/calculadora/simples-nacional/atividades` e `.../atividades/{codigo}` (`AtividadeSimplesService`).

use super::repo;
use super::super::db::{int, txt};
use super::super::erro::Falha;
use super::super::param::data_valida;
use super::super::Dados;
use super::util::{branco, trim_java};
use crate::json::{Json, NullMode};
use rusqlite::ToSql;
use std::collections::BTreeMap;

const ANEXOS_VALIDOS: [&str; 5] = ["I", "II", "III", "IV", "V"];

fn bad(detail: String) -> Falha {
    Falha::Spring { status: 400, title: "Bad Request", detail }
}

/// `converterAnexos`: `None` = parâmetro ausente (todos os anexos valem).
pub fn converter_anexos(valores: &[&str]) -> Result<Option<Vec<String>>, Falha> {
    if valores.is_empty() {
        return Ok(None);
    }
    let mut out: Vec<String> = Vec::new();
    for v in valores {
        // Spring: String -> List<String> separa por vírgula e apara cada elemento; "" vira lista vazia.
        let partes: Vec<&str> = if v.is_empty() { Vec::new() } else { v.split(',').collect() };
        for p in partes {
            let a = trim_java(p);
            for anexo in a.split(',') {
                if anexo.is_empty() {
                    continue;
                }
                if !ANEXOS_VALIDOS.contains(&anexo) {
                    return Err(bad(["Anexo inválido: '", anexo, "'. Valores aceitos: ", &ANEXOS_VALIDOS.join(", "), "."].concat()));
                }
                if !out.iter().any(|x| x == anexo) {
                    out.push(anexo.to_string());
                }
            }
        }
    }
    Ok(Some(out))
}

// Java: AtividadeSimplesService.validarTpDoc
fn validar_tp_doc(d: &Dados, tp: &Option<String>) -> Result<Option<String>, Falha> {
    let t = match tp {
        Some(t) if !branco(t) => trim_java(t),
        _ => return Ok(None),
    };
    let tipo: i64 = match t.parse::<i32>() {
        Ok(v) => v as i64,
        Err(_) => {
            return Err(bad(
                ["Tipo de documento fiscal inválido: '", t, "'. Informe o valor numérico da coluna TPDF_TIPO da TIPO_DFE (ex.: 55, 65, 91)."].concat(),
            ))
        }
    };
    let n = d.db.linhas("SELECT COUNT(1) FROM TIPO_DFE td WHERE td.TPDF_TIPO = :tpDoc", &[(":tpDoc", &tipo as &dyn ToSql)])?;
    if tipo < 0 || n.first().and_then(|r| int(r, 0)).unwrap_or(0) == 0 {
        return Err(bad(["Tipo de documento fiscal desconhecido: '", t, "'. Não há linha na TIPO_DFE com TPDF_TIPO correspondente."].concat()));
    }
    Ok(Some(tipo.to_string()))
}

// Java: AtividadeSimplesService.resolverVedadoNaoTributavel
fn vedado(d: &Dados, c: &Option<String>, data: &str) -> Result<Option<bool>, Falha> {
    let c = match c {
        Some(c) if !branco(c) => trim_java(c),
        _ => return Ok(None),
    };
    let cl = match repo::classificacao(d, c, data)? {
        Some(x) => x,
        None => {
            return Err(bad(
                ["Código de classificação tributária desconhecido ou fora de vigência: '", c, "'. Informe um cClassTrib do grupo da CBS vigente na data de referência."].concat(),
            ))
        }
    };
    match repo::tipo_receita(d, cl.tp_rbsn, None, data)?.and_then(|t| t.vedado_nao_tributavel) {
        Some(v) => Ok(Some(v)),
        None => Err(bad(
            ["Não há parametrização de efeito vigente para o tipo de receita bruta tpRBSN=", &cl.tp_rbsn.to_string(), " do cClassTrib '", c, "' na data de referência."].concat(),
        )),
    }
}

struct Linha {
    id: i64,
    ordem: i64,
    codigo: Option<String>,
    descricao: String,
    sem: Option<String>,
    com: Option<String>,
    rotulo: String,
    rotulo_curto: String,
    nao_tributavel: bool,
}

// Java: DerivacaoAnexosSimples.derivar
fn derivar(sem: &Option<String>, com: &Option<String>, configurados: &Option<Vec<String>>) -> Result<(bool, Vec<String>, &'static str), Falha> {
    if let (Some(c), None) = (com, sem) {
        return Err(Falha::sistema(
            &["Atividade inconsistente: anexoComFatorR (", c, ") preenchido sem anexoSemFatorR. Não existe atividade \"só com Fator R\"; corrija o banco."].concat(),
        ));
    }
    let tem = |a: &str| match configurados {
        None => ANEXOS_VALIDOS.contains(&a),
        Some(l) => l.iter().any(|x| x == a),
    };
    let possiveis: Vec<&str> = ANEXOS_VALIDOS.iter().copied().filter(|a| sem.as_deref() == Some(*a) || com.as_deref() == Some(*a)).collect();
    let faltantes: Vec<String> = possiveis.iter().filter(|a| !tem(a)).map(|a| a.to_string()).collect();
    let disponivel = possiveis.is_empty() || possiveis.iter().any(|a| tem(a));
    let modo = match com {
        None => "NAO_APLICAVEL",
        Some(c) => {
            if tem(c) {
                if sem.as_deref().is_some_and(|s| tem(s)) {
                    "OPCIONAL"
                } else {
                    "OBRIGATORIO"
                }
            } else {
                "INDISPONIVEL"
            }
        }
    };
    Ok((disponivel, faltantes, modo))
}

fn listar(d: &Dados, data: &str, anexos: &Option<Vec<String>>, tp_doc: &Option<String>, c_class: &Option<String>) -> Result<Vec<(String, Json)>, Falha> {
    let tp = validar_tp_doc(d, tp_doc)?;
    let vedado = vedado(d, c_class, data)?;
    let vinc = d.db.linhas(
        "SELECT t.TDAS_ATSN_ID AS atividadeId, td.TPDF_TIPO AS tpDoc FROM TIPO_DFE_ATIVIDADE_SIMPLES_NACIONAL t \
         JOIN TIPO_DFE td ON td.TPDF_ID = t.TDAS_TPDF_ID AND :data BETWEEN td.TPDF_INICIO_VIGENCIA AND COALESCE(td.TPDF_FIM_VIGENCIA, :data) \
         WHERE :data BETWEEN t.TDAS_INICIO_VIGENCIA AND COALESCE(t.TDAS_FIM_VIGENCIA, :data)",
        &[(":data", &data as &dyn ToSql)],
    )?;
    let mut por_ativ: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for l in &vinc {
        por_ativ.entry(int(l, 0).unwrap_or(0)).or_default().push(int(l, 1).unwrap_or(0));
    }
    for v in por_ativ.values_mut() {
        v.sort();
    }
    let linhas = d.db.linhas(
        "SELECT a.ATSN_ID, a.ATSN_ORDEM, a.ATSN_CATIVSN, a.ATSN_DESCRICAO, a.ATSN_ANEXO_SEM_FATOR_R, a.ATSN_ANEXO_COM_FATOR_R, a.ATSN_ROTULO, \
         a.ATSN_ROTULO_CURTO, a.ATSN_IN_NAO_TRIBUTAVEL FROM ATIVIDADE_SIMPLES_NACIONAL a \
         WHERE :data BETWEEN a.ATSN_INICIO_VIGENCIA AND COALESCE(a.ATSN_FIM_VIGENCIA, :data) ORDER BY a.ATSN_ORDEM ASC",
        &[(":data", &data as &dyn ToSql)],
    )?;
    let mut out = Vec::with_capacity(linhas.len());
    for l in &linhas {
        let a = Linha {
            id: int(l, 0).unwrap_or(0),
            ordem: int(l, 1).unwrap_or(0),
            codigo: txt(l, 2).map(|s| s.to_string()),
            descricao: txt(l, 3).unwrap_or("").to_string(),
            sem: txt(l, 4).map(|s| s.to_string()),
            com: txt(l, 5).map(|s| s.to_string()),
            rotulo: txt(l, 6).unwrap_or("").to_string(),
            rotulo_curto: txt(l, 7).unwrap_or("").to_string(),
            nao_tributavel: int(l, 8).unwrap_or(0) != 0,
        };
        let (disp, faltantes, modo) = derivar(&a.sem, &a.com, anexos)?;
        let tpdocs: Vec<String> = por_ativ.get(&a.id).map(|v| v.iter().map(|x| x.to_string()).collect()).unwrap_or_default();
        let admissivel = tp.as_ref().map(|t| tpdocs.contains(t));
        let compativel = vedado.map(|v| !(v && a.nao_tributavel));
        let disponivel = disp && admissivel != Some(false) && compativel != Some(false);
        let s = |o: &Option<String>| o.as_deref().map_or(Json::Null, Json::str);
        let lista = |v: &[String]| Json::Arr(v.iter().map(|x| Json::str(x)).collect());
        let mut b = Json::obj_with(NullMode::Write)
            .put("codigo", s(&a.codigo))
            .put("ordem", Json::int(a.ordem))
            .put("descricao", Json::str(&a.descricao))
            .put("anexoSemFatorR", s(&a.sem))
            .put("anexoComFatorR", s(&a.com))
            .put("sujeitaFatorR", Json::Bool(a.com.is_some()))
            .put("rotuloAnexo", Json::str(&a.rotulo))
            .put("rotuloCurtoAnexo", Json::str(&a.rotulo_curto))
            .put("disponivel", Json::Bool(disponivel))
            .put("anexosFaltantes", lista(&faltantes))
            .put("modoFatorR", Json::str(modo))
            .put("tpDocsAdmissiveis", lista(&tpdocs));
        // `@JsonInclude(NON_NULL)` só nestes dois campos
        if let Some(v) = admissivel {
            b = b.put("admissivelNoDocumento", Json::Bool(v));
        }
        if let Some(v) = compativel {
            b = b.put("compativelComClassTrib", Json::Bool(v));
        }
        let j = b.build();
        out.push((a.codigo.unwrap_or_default(), j));
    }
    Ok(out)
}

/// Lista completa (ordem do banco).
pub fn lista(d: &Dados, data: &str, anexos: &Option<Vec<String>>, tp_doc: &Option<String>, c_class: &Option<String>) -> Result<Json, Falha> {
    Ok(Json::Arr(listar(d, data, anexos, tp_doc, c_class)?.into_iter().map(|x| x.1).collect()))
}

/// Uma atividade pelo código (sem filtro de anexos); `None` = 404.
pub fn por_codigo(d: &Dados, codigo: &str, data: &str, tp_doc: &Option<String>, c_class: &Option<String>) -> Result<Option<Json>, Falha> {
    Ok(listar(d, data, &None, tp_doc, c_class)?.into_iter().find(|x| x.0 == codigo).map(|x| x.1))
}

pub fn data_ok(s: &str) -> bool {
    data_valida(s)
}
