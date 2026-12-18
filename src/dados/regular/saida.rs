//! Saída do cálculo: modelos do ROC e serialização (campos na ordem do `@JsonPropertyOrder`, `NON_NULL`,
//! números como texto pelos formatadores `TDec*`).

use crate::decimal::{Decimal, RoundingMode};
use crate::json::Json;

// ---------------------------------------------------------------- formatadores (ArredondamentoUtils)

/// `formatarMoeda`: escala 2, HALF_EVEN.
pub fn moeda(d: &Decimal) -> Json {
    Json::Str(d.set_scale(2, RoundingMode::HalfEven).to_plain_string())
}

/// `formatarAliquota`: escala 4, sem zeros finais, no mínimo 2 casas.
pub fn aliquota(d: &Decimal) -> Json {
    let s = d.set_scale(4, RoundingMode::HalfEven).strip_trailing_zeros();
    let s = if s.scale() < 2 { s.set_scale(2, RoundingMode::HalfEven) } else { s };
    Json::Str(s.to_plain_string())
}

/// `formatarQuantidade`: inteiro se não tem fração, senão 4 casas.
pub fn quantidade(d: &Decimal) -> Json {
    if d.strip_trailing_zeros().scale() <= 0 {
        return Json::Str(d.set_scale(0, RoundingMode::Down).to_plain_string());
    }
    Json::Str(d.set_scale(4, RoundingMode::HalfEven).to_plain_string())
}

// ---------------------------------------------------------------- modelos

#[derive(Clone)]
pub struct Red {
    pub p_red: Decimal,
    pub p_efet: Decimal,
}

#[derive(Clone)]
pub struct Dif {
    pub p: Decimal,
    pub v: Decimal,
}

#[derive(Clone)]
pub struct TribReg {
    pub cst: String,
    pub c_class: String,
    pub base: Decimal,
    pub aliq_efet: Decimal,
    pub devido: Decimal,
}

/// `TributacaoCompraGovernamentalDomain`: os seis campos (padrão ZERO).
#[derive(Clone)]
pub struct CompraGov {
    pub p_uf: Decimal,
    pub v_uf: Decimal,
    pub p_mun: Decimal,
    pub v_mun: Decimal,
    pub p_cbs: Decimal,
    pub v_cbs: Decimal,
}

impl CompraGov {
    pub fn zero() -> CompraGov {
        let z = Decimal::zero();
        CompraGov { p_uf: z.clone(), v_uf: z.clone(), p_mun: z.clone(), v_mun: z.clone(), p_cbs: z.clone(), v_cbs: z }
    }
}

/// `CbsIbsOutput`: resultado do cálculo de um tributo (CBS, IBS UF ou IBS Município).
pub struct CbsIbs {
    pub red: Option<Red>,
    pub compra_gov: Option<CompraGov>,
    pub trib_regular: Option<TribReg>,
    pub dif: Option<Dif>,
    pub calculado: Decimal,
    pub devido: Option<Decimal>,
    pub aliquota: Option<Decimal>,
    pub base: Decimal,
    pub memoria: Option<String>,
}

/// Bloco `gIBSUF`, `gIBSMun` ou `gCBS`.
pub struct Trib {
    pub p: Decimal,
    pub dif: Option<Dif>,
    pub red: Option<Red>,
    pub v: Option<Decimal>,
    pub memoria: Option<String>,
}

pub struct TribRegAgr {
    pub cst: String,
    pub c_class: String,
    pub uf: Option<(Decimal, Decimal)>,
    pub mun: Option<(Decimal, Decimal)>,
    pub cbs: Option<(Decimal, Decimal)>,
}

pub struct Grupo {
    pub vbc: Option<Decimal>,
    pub uf: Option<Trib>,
    pub mun: Option<Trib>,
    pub v_ibs: Decimal,
    pub cbs: Option<Trib>,
    pub reg: Option<TribRegAgr>,
    pub compra_gov: Option<CompraGov>,
}

pub struct Is {
    pub cst: String,
    pub c_class: String,
    pub vbc: Decimal,
    pub p_is: Option<Decimal>,
    pub p_espec: Option<Decimal>,
    pub u_trib: Option<String>,
    pub q_trib: Option<Decimal>,
    pub v_is: Option<Decimal>,
    pub memoria: Option<String>,
}

pub struct Tributos {
    pub is: Option<Is>,
    pub cst: String,
    pub c_class: String,
    pub grupo: Option<Grupo>,
}

// ---------------------------------------------------------------- JSON

fn red_json(r: &Red) -> Json {
    Json::obj().put("pRedAliq", aliquota(&r.p_red)).put("pAliqEfet", aliquota(&r.p_efet)).build()
}

fn dif_json(d: &Dif) -> Json {
    Json::obj().put("pDif", aliquota(&d.p)).put("vDif", moeda(&d.v)).build()
}

fn trib_json(t: &Trib, p: &str, v: &str) -> Json {
    Json::obj()
        .put(p, aliquota(&t.p))
        .opt("gDif", t.dif.as_ref().map(dif_json))
        .opt("gRed", t.red.as_ref().map(red_json))
        .opt(v, t.v.as_ref().map(moeda))
        .opt("memoriaCalculo", t.memoria.as_ref().map(|m| Json::str(m)))
        .build()
}

pub fn compra_gov_json(c: &CompraGov) -> Json {
    Json::obj()
        .put("pAliqIBSUF", aliquota(&c.p_uf))
        .put("vTribIBSUF", moeda(&c.v_uf))
        .put("pAliqIBSMun", aliquota(&c.p_mun))
        .put("vTribIBSMun", moeda(&c.v_mun))
        .put("pAliqCBS", aliquota(&c.p_cbs))
        .put("vTribCBS", moeda(&c.v_cbs))
        .build()
}

fn grupo_json(g: &Grupo) -> Json {
    let reg = g.reg.as_ref().map(|r| {
        let (uf, mun, cbs) = (r.uf.as_ref(), r.mun.as_ref(), r.cbs.as_ref());
        Json::obj()
            .put("CSTReg", Json::str(&r.cst))
            .put("cClassTribReg", Json::str(&r.c_class))
            .opt("pAliqEfetRegIBSUF", uf.map(|x| aliquota(&x.0)))
            .opt("vTribRegIBSUF", uf.map(|x| moeda(&x.1)))
            .opt("pAliqEfetRegIBSMun", mun.map(|x| aliquota(&x.0)))
            .opt("vTribRegIBSMun", mun.map(|x| moeda(&x.1)))
            .opt("pAliqEfetRegCBS", cbs.map(|x| aliquota(&x.0)))
            .opt("vTribRegCBS", cbs.map(|x| moeda(&x.1)))
            .build()
    });
    Json::obj()
        .opt("vBC", g.vbc.as_ref().map(moeda))
        .opt("gIBSUF", g.uf.as_ref().map(|t| trib_json(t, "pIBSUF", "vIBSUF")))
        .opt("gIBSMun", g.mun.as_ref().map(|t| trib_json(t, "pIBSMun", "vIBSMun")))
        .put("vIBS", moeda(&g.v_ibs))
        .opt("gCBS", g.cbs.as_ref().map(|t| trib_json(t, "pCBS", "vCBS")))
        .opt("gTribRegular", reg)
        .opt("gTribCompraGov", g.compra_gov.as_ref().map(compra_gov_json))
        .build()
}

fn is_json(i: &Is) -> Json {
    Json::obj()
        .put("CSTIS", Json::str(&i.cst))
        .put("cClassTribIS", Json::str(&i.c_class))
        .put("vBCIS", moeda(&i.vbc))
        .opt("pIS", i.p_is.as_ref().map(aliquota))
        .opt("pISEspec", i.p_espec.as_ref().map(aliquota))
        .opt("adRemIS", i.p_espec.as_ref().map(aliquota))
        .opt("uTrib", i.u_trib.as_ref().map(|u| Json::str(u)))
        .opt("qTrib", i.q_trib.as_ref().map(quantidade))
        .opt("vIS", i.v_is.as_ref().map(moeda))
        .opt("memoriaCalculo", i.memoria.as_ref().map(|m| Json::str(m)))
        .build()
}

pub fn tributos_json(t: &Tributos) -> Json {
    let ibscbs = Json::obj()
        .put("CST", Json::str(&t.cst))
        .put("cClassTrib", Json::str(&t.c_class))
        .opt("gIBSCBS", t.grupo.as_ref().map(grupo_json))
        .build();
    Json::obj().opt("IS", t.is.as_ref().map(is_json)).put("IBSCBS", ibscbs).build()
}

// ---------------------------------------------------------------- totais

/// `ValoresTotaisDomain.create`: somas dos valores não arredondados, formatadas só na saída.
pub fn total_json(itens: &[&Tributos]) -> Json {
    let z = Decimal::zero;
    let (mut vbc, mut vuf, mut vmun, mut vcbs) = (z(), z(), z(), z());
    let (mut duf, mut dmun, mut dcbs, mut vis) = (z(), z(), z(), z());
    let mut tem_is = false;
    for t in itens {
        if let Some(i) = &t.is {
            tem_is = true;
            if let Some(v) = &i.v_is {
                vis = vis.add(v);
            }
        }
        if let Some(g) = &t.grupo {
            if let Some(b) = &g.vbc {
                vbc = vbc.add(b);
            }
            if let Some(u) = &g.uf {
                if let Some(v) = &u.v { vuf = vuf.add(v); }
                if let Some(d) = &u.dif {
                    duf = duf.add(&d.v);
                }
            }
            if let Some(m) = &g.mun {
                if let Some(v) = &m.v { vmun = vmun.add(v); }
                if let Some(d) = &m.dif {
                    dmun = dmun.add(&d.v);
                }
            }
            if let Some(c) = &g.cbs {
                if let Some(v) = &c.v { vcbs = vcbs.add(v); }
                if let Some(d) = &c.dif {
                    dcbs = dcbs.add(&d.v);
                }
            }
        }
    }
    let zero = Decimal::zero();
    let ibs_ent = |dif: &Decimal, v: &Decimal, nome: &str| {
        Json::obj().put("vDif", moeda(dif)).put("vDevTrib", moeda(&zero)).put(nome, moeda(v)).build()
    };
    let gibs = Json::obj()
        .put("gIBSUF", ibs_ent(&duf, &vuf, "vIBSUF"))
        .put("gIBSMun", ibs_ent(&dmun, &vmun, "vIBSMun"))
        .put("vIBS", moeda(&vuf.add(&vmun)))
        .put("vCredPres", moeda(&zero))
        .put("vCredPresCondSus", moeda(&zero))
        .build();
    let gcbs = Json::obj()
        .put("vDif", moeda(&dcbs))
        .put("vDevTrib", moeda(&zero))
        .put("vCBS", moeda(&vcbs))
        .put("vCredPres", moeda(&zero))
        .put("vCredPresCondSus", moeda(&zero))
        .build();
    let mut mono = Json::obj();
    for k in ["vIBSMono", "vCBSMono", "vIBSMonoReten", "vCBSMonoReten", "vIBSMonoRet", "vCBSMonoRet"] {
        mono = mono.put(k, moeda(&zero));
    }
    let tot = Json::obj()
        .put("vBCIBSCBS", moeda(&vbc))
        .put("gIBS", gibs)
        .put("gCBS", gcbs)
        .put("gMono", mono.build())
        .build();
    let is_tot = if tem_is { Some(Json::obj().put("vIS", moeda(&vis)).build()) } else { None };
    Json::obj().put("tribCalc", Json::obj().opt("ISTot", is_tot).put("IBSCBSTot", tot).build()).build()
}
