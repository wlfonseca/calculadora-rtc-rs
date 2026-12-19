//! Camada de dados abertos (regime regular): as 33 rotas de `/api/calculadora/dados-abertos` e
//! `/api/calculadora/observabilidade/erros`. Especificação: `docs/camada-de-dados.md`.
//!
//! Sem cache de resultados: cada requisição consulta o banco (somente leitura).

mod aliquota;
mod cadastros;
mod catalogo;
mod classif;
mod db;
mod erro;
mod nomenc;
mod param;
mod real;
mod saida;
mod regular;
mod simples;

pub use db::Db;
pub use regular::expressao_reconhecida;

use crate::http::{Method, Request, Response, Router};
use saida::Saida;

/// Resultado de uma rota.
type Res = Result<Saida, erro::Falha>;

/// Estado compartilhado pelos handlers.
pub struct Dados {
    pub db: Db,
    /// `info.app.version` do Java (`versaoApp` e `descricaoVersaoApp`).
    pub versao_app: String,
    /// Perfil ativo (`ambiente`); `offline` no serviço de referência.
    pub ambiente: String,
}

impl Dados {
    pub fn novo(db: Db) -> Dados {
        Dados { db, versao_app: "1.6.1".to_string(), ambiente: "offline".to_string() }
    }
}

impl Dados {
    /// Estado do serviço do Simples (`info.app.version` 1.0.2).
    pub fn simples(db: Db) -> Dados {
        Dados { db, versao_app: "1.0.2".to_string(), ambiente: "offline".to_string() }
    }
}

/// Rotas do modo Simples (`RTC_MODO=simples`).
pub fn router_simples() -> Router<Dados> {
    simples::router()
}

const DA: &str = "/api/calculadora/dados-abertos";

fn fim(r: &Request, x: Res) -> Response {
    match x {
        Ok(s) => s.render(),
        Err(f) => f.render(r),
    }
}

macro_rules! rota {
    ($nome:ident, $f:path) => {
        fn $nome(d: &Dados, r: &Request) -> Response {
            fim(r, $f(d, r))
        }
    };
}

rota!(h_ufs, cadastros::ufs);
rota!(h_municipios, cadastros::municipios);
rota!(h_csts_cbs_ibs, classif::csts_cbs_ibs);
rota!(h_csts_is, classif::csts_is);
rota!(h_situacoes_is, classif::situacoes_is);
rota!(h_por_situacao, classif::por_situacao);
rota!(h_por_cst_is, classif::por_cst_is);
rota!(h_por_cst_cbs_ibs, classif::por_cst_cbs_ibs);
rota!(h_por_codigo_cbs_ibs, classif::por_codigo_cbs_ibs);
rota!(h_por_codigo_is, classif::por_codigo_is);
rota!(h_lista_cbs_ibs, classif::lista_classificacoes_cbs_ibs);
rota!(h_por_atores, classif::por_atores);
rota!(h_classificacoes_is, classif::classificacoes_is);
rota!(h_por_nbs, nomenc::classificacoes_por_nbs);
rota!(h_validade_dfe, classif::validade_dfe);
rota!(h_nbs_aplicavel, nomenc::nbs_aplicavel);
rota!(h_ncm_aplicavel, nomenc::ncm_aplicavel);
rota!(h_ncm, nomenc::ncm);
rota!(h_ncm_vigentes, nomenc::ncm_vigentes);
rota!(h_nbs, nomenc::nbs);
rota!(h_nbs_lista, nomenc::nbs_lista);
rota!(h_nbs_aplicaveis, nomenc::nbs_aplicaveis);
rota!(h_fundamentacoes, classif::fundamentacoes);
rota!(h_uniao, aliquota::uniao);
rota!(h_uf, aliquota::uf);
rota!(h_municipio, aliquota::municipio);
rota!(h_dfe_grupos, cadastros::dfe_grupos);
rota!(h_ator_grupos, cadastros::ator_grupos);
rota!(h_nomenclatura, nomenc::nomenclatura);
rota!(h_redutores, cadastros::redutores);
rota!(h_transf_cbs, cadastros::transferencias_cbs);
rota!(h_transf_ibs, cadastros::transferencias_ibs);
rota!(h_versao, cadastros::versao);
rota!(h_erros, cadastros::erros);

fn nao_encontrada(_: &Dados, r: &Request) -> Response {
    erro::rota_inexistente(r)
}

fn metodo_errado(_: &Dados, r: &Request) -> Response {
    erro::metodo_nao_permitido(r)
}

fn caminho(sufixo: &str) -> String {
    let mut s = String::from(DA);
    s.push_str(sufixo);
    s
}

/// Tabela de rotas, na ordem da seção 4 do documento.
pub fn router() -> Router<Dados> {
    let g = Method::Get;
    let mut r: Router<Dados> = Router::new();
    let tabela: [(&str, crate::http::Handler<Dados>); 32] = [
        ("/ufs", h_ufs),
        ("/ufs/municipios", h_municipios),
        ("/situacoes-tributarias/cbs-ibs", h_csts_cbs_ibs),
        ("/situacoes-tributarias/is", h_csts_is),
        ("/situacoes-tributarias/imposto-seletivo", h_situacoes_is),
        ("/classificacoes-tributarias/{idSituacaoTributaria}", h_por_situacao),
        ("/classificacoes-tributarias/imposto-seletivo/{cst}", h_por_cst_is),
        ("/classificacoes-tributarias/cbs-ibs/{cst}", h_por_cst_cbs_ibs),
        ("/classificacoes-tributarias/cbs-ibs/class-trib/{cClassTrib}", h_por_codigo_cbs_ibs),
        ("/classificacoes-tributarias/is/class-trib/{cClassTrib}", h_por_codigo_is),
        ("/classificacoes-tributarias/cbs-ibs", h_lista_cbs_ibs),
        ("/classificacoes-tributarias/cbs-ibs/por-atores", h_por_atores),
        ("/classificacoes-tributarias/imposto-seletivo", h_classificacoes_is),
        ("/classificacoes-tributarias/nbs", h_por_nbs),
        ("/classificacoes-tributarias/cbs-ibs/{siglaDfe}/{cClassTrib}", h_validade_dfe),
        ("/classificacoes-tributarias/nbs-aplicavel", h_nbs_aplicavel),
        ("/classificacoes-tributarias/ncm-aplicavel", h_ncm_aplicavel),
        ("/ncm", h_ncm),
        ("/ncm/vigentes", h_ncm_vigentes),
        ("/nbs", h_nbs),
        ("/nbs/lista", h_nbs_lista),
        ("/nbs-aplicaveis", h_nbs_aplicaveis),
        ("/fundamentacoes-legais", h_fundamentacoes),
        ("/aliquota-uniao", h_uniao),
        ("/aliquota-uf", h_uf),
        ("/aliquota-municipio", h_municipio),
        ("/dfe/grupos", h_dfe_grupos),
        ("/ator/grupos", h_ator_grupos),
        ("/nomenclatura/{siglaDfe}/{cClassTrib}", h_nomenclatura),
        ("/redutores-compra-governamental", h_redutores),
        ("/transferencias-cbs", h_transf_cbs),
        ("/transferencias-ibs", h_transf_ibs),
    ];
    for (p, h) in tabela {
        r = r.route(g, &caminho(p), h);
    }
    r = r.route(g, &caminho("/versao"), h_versao);
    r = r.route(g, "/api/calculadora/observabilidade/erros", h_erros);
    r = regular::rotas(r);
    r.on_not_found(nao_encontrada).on_method_not_allowed(metodo_errado)
}
