//! Escolha do par de alíquotas (`EscolhaParAliquotasService`) e leitura dos campos de ISS do item (NFS-e).

use super::cod::{self, Cod};
use super::repo::{Atividade, Situacao};
use super::util::{informado, inteiro};
use crate::decimal::Decimal;

pub const CAMPO_CRT: &str = "CRT";
pub const CAMPO_REGAPIBSCBSSN: &str = "regApIBSCBSSN";
pub const CAMPO_REGAPTRIBSN: &str = "regApTribSN";
pub const CAMPO_TRIBISSQN: &str = "tribISSQN";
pub const CAMPO_TPRETISSQN: &str = "tpRetISSQN";
pub const CAMPO_TPBM: &str = "tpBM";

/// `ParAliquotasSimples`.
#[derive(Clone)]
pub struct Par {
    pub p_cbs: Option<Decimal>,
    pub p_ibs: Option<Decimal>,
}

impl Par {
    pub fn zero() -> Par {
        Par { p_cbs: Some(Decimal::zero()), p_ibs: Some(Decimal::zero()) }
    }
}

pub struct AnexoAliq {
    pub par: Par,
    pub sem: Option<Par>,
}

/// `LinhaAliquotasSimples` (origem sempre a requisição: o modo assistido não faz parte deste serviço).
pub struct Linha {
    pub fator_r: Option<bool>,
    pub impedimento: bool,
    pub anexos: [Option<AnexoAliq>; 5],
}

impl Linha {
    fn anexo(&self, a: &str) -> Option<&AnexoAliq> {
        let i = match a {
            "I" => 0,
            "II" => 1,
            "III" => 2,
            "IV" => 3,
            _ => 4,
        };
        self.anexos[i].as_ref()
    }
}

fn anexo_com_iss(a: &str) -> bool {
    matches!(a, "III" | "IV" | "V")
}

pub struct Escolha {
    pub anexo: Option<String>,
    pub tipo: Option<&'static str>,
    pub regra: Option<&'static str>,
    pub par: Option<Par>,
    pub sem_ausente: bool,
    pub caminho: Option<String>,
    pub motivo: &'static str,
}

pub type Fatos = Vec<(&'static str, i64)>;

pub fn colocar(f: &mut Fatos, campo: &'static str, v: Option<i64>) {
    if let Some(v) = v {
        match f.iter_mut().find(|x| x.0 == campo) {
            Some(x) => x.1 = v,
            None => f.push((campo, v)),
        }
    }
}

fn nome_regra(s: &str) -> Option<&'static str> {
    ["DOCUMENTO", "ATIVIDADE_NAO_TRIBUTADA", "ANEXO_SEM_ISS", "ISS_FORA_DO_SIMPLES", "ATIVIDADE_SEM_ISS", "ISS_NAO_INCIDE", "ISENCAO_MUNICIPAL", "ISS_RETIDO", "PADRAO"]
        .into_iter()
        .find(|x| *x == s)
}

fn nome_tipo(s: &str) -> Option<&'static str> {
    ["SEM_ALIQUOTA", "PAR_UNICO", "SEM_REDISTRIBUICAO", "COM_REDISTRIBUICAO"].into_iter().find(|x| *x == s)
}

fn situacao<'a>(regra: &str, fatos: &Fatos, situacoes: &'a [Situacao]) -> Option<&'a Situacao> {
    situacoes.iter().find(|s| s.regra == regra && fatos.iter().any(|f| f.0 == s.campo && f.1 == s.valor))
}

fn escolhido(anexo: &str, tipo: &'static str, regra: &'static str, par: Option<Par>, sem_ausente: bool, caminho: String) -> Escolha {
    let motivo = match &par {
        Some(p) if p.p_cbs.is_some() => "RESOLVIDA",
        _ => "ANEXO_SEM_ALIQUOTA",
    };
    Escolha { anexo: Some(anexo.to_string()), tipo: Some(tipo), regra: Some(regra), par, sem_ausente, caminho: Some(caminho), motivo }
}

// Java: EscolhaParAliquotasService.escolher
pub fn escolher(atividade: &Atividade, admissivel: bool, linha: &Linha, fatos: &Fatos, situacoes: &[Situacao]) -> Escolha {
    if !admissivel {
        return Escolha { anexo: None, tipo: None, regra: Some("DOCUMENTO"), par: None, sem_ausente: false, caminho: None, motivo: "ATIVIDADE_INADMISSIVEL_NO_DOCUMENTO" };
    }
    let com = atividade.anexo_com_fator_r.as_deref();
    let sem = atividade.anexo_sem_fator_r.as_deref();
    if com.is_none() && sem.is_none() {
        return Escolha {
            anexo: None,
            tipo: Some("SEM_ALIQUOTA"),
            regra: Some("ATIVIDADE_NAO_TRIBUTADA"),
            par: Some(Par::zero()),
            sem_ausente: false,
            caminho: None,
            motivo: "ATIVIDADE_SEM_ANEXO",
        };
    }
    let mut anexo = sem;
    if let Some(c) = com {
        match linha.fator_r {
            None => return Escolha { anexo: None, tipo: None, regra: None, par: None, sem_ausente: false, caminho: None, motivo: "FATOR_R_AUSENTE" },
            Some(f) => anexo = if f { Some(c) } else { sem },
        }
    }
    // Java: `"anexo" + anexo` e `linha.anexo(null)` lançaria NPE; o banco sempre traz o anexo da escolha.
    let anexo = anexo.unwrap_or("");
    let aliq = linha.anexo(anexo);
    let par_do_anexo = aliq.map(|a| a.par.clone());
    let caminho_anexo = ["anexo", anexo].concat();
    if !anexo_com_iss(anexo) {
        return escolhido(anexo, "PAR_UNICO", "ANEXO_SEM_ISS", par_do_anexo, false, caminho_anexo);
    }
    let mut regra: &'static str = "PADRAO";
    let mut tipo: &'static str = "COM_REDISTRIBUICAO";
    let iss_no_simples = atividade.iss_no_simples == Some(true);
    if linha.impedimento {
        regra = "ISS_FORA_DO_SIMPLES";
        tipo = "SEM_REDISTRIBUICAO";
    } else if let Some(s) = situacao("ISS_FORA_DO_SIMPLES", fatos, situacoes) {
        regra = nome_regra(&s.regra).unwrap_or("PADRAO");
        tipo = nome_tipo(&s.tipo).unwrap_or("COM_REDISTRIBUICAO");
    } else if !iss_no_simples {
        regra = "ATIVIDADE_SEM_ISS";
        tipo = "SEM_REDISTRIBUICAO";
    } else {
        for cand in ["ISS_NAO_INCIDE", "ISENCAO_MUNICIPAL", "ISS_RETIDO"] {
            if let Some(s) = situacao(cand, fatos, situacoes) {
                regra = nome_regra(&s.regra).unwrap_or("PADRAO");
                tipo = nome_tipo(&s.tipo).unwrap_or("COM_REDISTRIBUICAO");
                break;
            }
        }
    }
    if tipo != "SEM_REDISTRIBUICAO" {
        return escolhido(anexo, tipo, regra, par_do_anexo, false, caminho_anexo);
    }
    match aliq.and_then(|a| a.sem.clone()) {
        None => escolhido(anexo, tipo, regra, par_do_anexo, true, caminho_anexo),
        Some(s) => escolhido(anexo, tipo, regra, Some(s), false, [&caminho_anexo, "/semRedistribuicaoISS"].concat()),
    }
}

pub fn aviso_par_sem_ausente(anexo: &str) -> String {
    ["Par sem redistribuição do ISS ausente no anexo ", anexo, "; aplicado o par com redistribuição, igual quando o ISS não passa do teto."].concat()
}

pub struct CamposIss<'a> {
    pub trib: &'a Option<String>,
    pub ret: &'a Option<String>,
    pub bm: &'a Option<String>,
}

pub struct ErroCampo {
    pub cod: &'static Cod,
    pub campo: &'static str,
    pub detail: String,
}

pub struct AvaliacaoIss {
    pub trib: Option<i64>,
    pub ret: Option<i64>,
    pub bm: Option<i64>,
    pub avisos: Vec<String>,
    pub erros: Vec<ErroCampo>,
}

fn s(o: &Option<String>) -> &str {
    o.as_deref().unwrap_or("null")
}

// Java: EscolhaParAliquotasService.avaliarCamposIss
pub fn avaliar_campos_iss(nfse: bool, atividade: &Atividade, c: &CamposIss) -> AvaliacaoIss {
    let mut av = AvaliacaoIss { trib: None, ret: None, bm: None, avisos: Vec::new(), erros: Vec::new() };
    let (ti, ri, bi) = (informado(c.trib), informado(c.ret), informado(c.bm));
    if !nfse {
        let mut d: Vec<&str> = Vec::new();
        if ti {
            d.push(CAMPO_TRIBISSQN);
        }
        if ri {
            d.push(CAMPO_TPRETISSQN);
        }
        if bi {
            d.push(CAMPO_TPBM);
        }
        if !d.is_empty() {
            av.avisos.push([&d.join(", "), " desconsiderado(s): os campos do ISS só valem na NFS-e."].concat());
        }
        return av;
    }
    let iss = atividade.iss_no_simples == Some(true);
    let c_ativ = &atividade.c_ativ;
    let mut trib = inteiro(c.trib);
    if ti && !matches!(trib, Some(1..=4)) {
        av.erros.push(ErroCampo {
            cod: &cod::TRIBISSQN_INVALIDO,
            campo: CAMPO_TRIBISSQN,
            detail: ["A tributação do ISSQN (tribISSQN) deve ser 1, 2, 3 ou 4, recebido: '", s(c.trib), "'."].concat(),
        });
        trib = None;
    } else if !ti && iss {
        av.erros.push(ErroCampo {
            cod: &cod::TRIBISSQN_INVALIDO,
            campo: CAMPO_TRIBISSQN,
            detail: ["A tributação do ISSQN (tribISSQN) é obrigatória para a atividade ", c_ativ, ", que tem ISS no Simples Nacional."].concat(),
        });
    }
    let mut ret: Option<i64> = None;
    if ri && trib.is_some_and(|t| t != 1) {
        av.avisos.push(["tpRetISSQN desconsiderado: não há retenção do ISS com tribISSQN ", &trib.unwrap_or(0).to_string(), " (a NFS-e recusaria a combinação: regra E0580)."].concat());
    } else if ri {
        ret = inteiro(c.ret);
        if !matches!(ret, Some(1..=3)) {
            av.erros.push(ErroCampo {
                cod: &cod::TPRETISSQN_INVALIDO,
                campo: CAMPO_TPRETISSQN,
                detail: ["O tipo de retenção do ISSQN (tpRetISSQN) deve ser 1, 2 ou 3, recebido: '", s(c.ret), "'."].concat(),
            });
            ret = None;
        }
    } else if iss && trib == Some(1) {
        av.erros.push(ErroCampo {
            cod: &cod::TPRETISSQN_INVALIDO,
            campo: CAMPO_TPRETISSQN,
            detail: ["O tipo de retenção do ISSQN (tpRetISSQN) é obrigatório com tribISSQN = 1 na atividade ", c_ativ, ", que tem ISS no Simples Nacional."].concat(),
        });
    }
    let mut bm: Option<i64> = None;
    if bi && atividade.admite_beneficio != Some(true) {
        av.avisos.push(["tpBM desconsiderado: a atividade ", c_ativ, " não admite benefício municipal do ISS (regra E0536 da NFS-e: só os subitens 7.02 e 7.05, atividades 12 e 13)."].concat());
    } else if bi {
        bm = inteiro(c.bm);
        if !matches!(bm, Some(1..=4)) {
            av.erros.push(ErroCampo {
                cod: &cod::TPBM_INVALIDO,
                campo: CAMPO_TPBM,
                detail: ["O tipo de benefício municipal (tpBM) deve ser 1, 2, 3 ou 4, recebido: '", s(c.bm), "'."].concat(),
            });
            bm = None;
        }
    }
    if bm == Some(1) && matches!(ret, Some(2 | 3)) {
        av.avisos.push(["tpBM 1 (isenção) com tpRetISSQN ", &ret.unwrap_or(0).to_string(), ": combinação recusada pela NFS-e (regra E0594); vale a isenção municipal (par sem redistribuição)."].concat());
    }
    av.trib = trib;
    av.ret = ret;
    av.bm = bm;
    av
}
