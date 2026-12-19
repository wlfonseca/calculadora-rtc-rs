//! Cálculo por item do Simples (`SimplesNacionalCalculoService`) e a saída em JSON. O núcleo (`calcular_item`) não acessa
//! o banco: recebe o regime, o tipo de receita e as alíquotas já resolvidos, e por isso é testável com os vetores do
//! documento (seção 6.4). Política numérica: HALF_EVEN; valor com 2 casas, alíquota com 4 (mínimo 2 sem zeros à direita).

use super::repo::{Destino, Regime, TipoReceita};
use crate::decimal::{Decimal, RoundingMode};
use crate::json::Json;

const MODO: RoundingMode = RoundingMode::HalfEven;

/// `EstadoItemSimplesEnum`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Calculado,
    NaoCalculado,
    NaoImplementado,
    Inconsistencia,
    Falha,
}

impl Estado {
    pub fn nome(self) -> &'static str {
        match self {
            Estado::Calculado => "CALCULADO",
            Estado::NaoCalculado => "NAO_CALCULADO",
            Estado::NaoImplementado => "NAO_IMPLEMENTADO",
            Estado::Inconsistencia => "INCONSISTENCIA_ENTRADA",
            Estado::Falha => "FALHA_TECNICA",
        }
    }
}

/// `MotivoEstadoSimplesDomain`.
#[derive(Clone, Debug)]
pub struct Motivo {
    pub codigo: &'static str,
    pub descricao: String,
}

// Java: MotivoNaoCalculoSimplesEnum (textos com `%s`)
pub fn motivo_cativsn_ausente() -> Motivo {
    Motivo {
        codigo: "CATIVSN_AUSENTE",
        descricao: "O código de atividade do Simples Nacional (cAtivSN) não foi informado; sem ele o IBS e a CBS do item não são calculados (NT 2026.005, §5.3.3).".to_string(),
    }
}

pub fn motivo_cativsn_desconhecido(c: &str) -> Motivo {
    Motivo {
        codigo: "CATIVSN_DESCONHECIDO",
        descricao: ["O código de atividade '", c, "' não existe ou não está vigente na data do fato gerador; o IBS e a CBS do item não são calculados."].concat(),
    }
}

pub fn motivo_inadmissivel(c: &str, documento: &str, tp_doc: i64) -> Motivo {
    Motivo {
        codigo: "CATIVSN_INADMISSIVEL_NO_DOCUMENTO",
        descricao: ["A atividade '", c, "' não é admitida no tipo de documento ", documento, " (tpDoc ", &tp_doc.to_string(), "); o IBS e a CBS do item não são calculados."].concat(),
    }
}

pub fn motivo_sem_aliquota(anexo: &str) -> Motivo {
    Motivo {
        codigo: "ANEXO_SEM_ALIQUOTA_CBS",
        descricao: ["A Tabela de Alíquotas Efetivas do Simples Nacional não traz a alíquota de CBS do Anexo ", anexo, " para o contribuinte no período; o IBS e a CBS do item não são calculados."].concat(),
    }
}

fn motivo_somente_receita() -> Motivo {
    Motivo {
        codigo: "REGIME_SOMENTE_RECEITA",
        descricao: "O optante apura o IBS e a CBS pelo regime regular, fora do Simples Nacional; o item leva ao Simples apenas a receita bruta.".to_string(),
    }
}

pub struct Insumo<'a> {
    pub regime: &'a Regime,
    pub tipo: &'a TipoReceita,
    pub motivo: Option<Motivo>,
    pub base: Option<Decimal>,
    pub valor_is: Option<Decimal>,
    pub p_ibs: Option<Decimal>,
    pub p_cbs: Option<Decimal>,
    pub tp_ente_gov: Option<i64>,
    pub fator_transicao: Option<Decimal>,
    pub casas: Option<i64>,
}

/// `TributosSimplesDomain`; `None` = campo omitido (NON_NULL).
#[derive(Default, Clone)]
pub struct Trib {
    pub v_rbsn: Option<Decimal>,
    pub tp_rbsn: Option<i64>,
    pub tp_rbsn_desc: Option<String>,
    pub v_bc: Option<Decimal>,
    pub p_ibs: Option<Decimal>,
    pub v_ibs: Option<Decimal>,
    pub v_ibs_pend: Option<Decimal>,
    pub p_cbs: Option<Decimal>,
    pub v_cbs: Option<Decimal>,
    pub v_cbs_pend: Option<Decimal>,
    pub is: Option<Decimal>,
    pub total_item: Option<Decimal>,
    pub mem_cbs: Option<String>,
    pub mem_ibs: Option<String>,
}

pub struct Resultado {
    pub estado: Estado,
    pub motivo: Option<Motivo>,
    pub trib: Trib,
}

pub fn totalizar<'a>(it: impl Iterator<Item = &'a Decimal>) -> Decimal {
    it.fold(Decimal::zero(), |a, b| a.add(b))
}

fn arredondar(v: &Decimal) -> Decimal {
    v.set_scale(2, MODO)
}

// Java: SimplesNacionalCalculoService.aplicarDeslocamentoCbsIbs
fn deslocar(p_ibs: &Option<Decimal>, p_cbs: &Option<Decimal>, tp_ente: Option<i64>, fator: &Option<Decimal>) -> Result<(Option<Decimal>, Option<Decimal>), String> {
    let tp = match tp_ente {
        Some(t) if p_ibs.is_some() || p_cbs.is_some() => t,
        _ => return Ok((p_ibs.clone(), p_cbs.clone())),
    };
    let ibs = p_ibs.clone().unwrap_or_else(Decimal::zero);
    let cbs = p_cbs.clone().unwrap_or_else(Decimal::zero);
    if tp == 1 {
        return Ok((Some(Decimal::zero()), Some(totalizar([&cbs, &ibs].into_iter()))));
    }
    let f = match fator {
        Some(f) => f,
        None => return Err(["Fator de transição de compra governamental não resolvido para tpEnteGov ", &tp.to_string()].concat()),
    };
    let p_ibs_t = totalizar([&ibs, &f.multiply(&cbs)].into_iter());
    let p_cbs_t = Decimal::one().subtract(f).multiply(&cbs);
    Ok((Some(p_ibs_t), Some(p_cbs_t)))
}

// Java: SimplesNacionalCalculoService.valorTributo
fn valor_tributo(v_rbsn: &Decimal, fator: &Decimal, aliquota: &Option<Decimal>) -> Decimal {
    match aliquota {
        Some(a) if fator.signum() != 0 => v_rbsn.multiply(fator).multiply(&a.move_point_left(2)),
        _ => Decimal::zero(),
    }
}

// Java: SimplesNacionalCalculoService.repartirPorRegime
fn repartir(regime: &Regime, valor: &Decimal, pendente_suspenso: bool) -> Result<(Decimal, Decimal), String> {
    let destino = if pendente_suspenso { regime.pendente } else { regime.devido };
    match destino {
        Some(Destino::Devido) => Ok((valor.clone(), Decimal::zero())),
        Some(Destino::PendenteSuspenso) => Ok((Decimal::zero(), valor.clone())),
        Some(Destino::Zero) => Ok((Decimal::zero(), Decimal::zero())),
        None => Err("Cannot invoke \"br.gov.serpro.rtc.api.simplesnacional.enumeration.DestinoValorSimplesEnum.ordinal()\" because \"destino\" is null".to_string()),
    }
}

/// `DecimalFormat` pt-BR (`#,##0.00` ou `#,##0.00##`), HALF_EVEN: ponto separa milhares, vírgula as casas.
pub fn formatar_pt(d: &Decimal, min_frac: usize, max_frac: usize) -> String {
    let plano = d.set_scale(max_frac as i32, MODO).to_plain_string();
    let (neg, resto) = match plano.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, plano.as_str()),
    };
    let (inteiro, frac) = match resto.find('.') {
        Some(i) => (&resto[..i], &resto[i + 1..]),
        None => (resto, ""),
    };
    let mut f = frac.trim_end_matches('0').to_string();
    while f.len() < min_frac {
        f.push('0');
    }
    let mut out = String::new();
    let todos_zero = inteiro.bytes().all(|c| c == b'0') && f.bytes().all(|c| c == b'0');
    if neg && !todos_zero {
        out.push('-');
    }
    let n = inteiro.len();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if !f.is_empty() {
        out.push(',');
        out.push_str(&f);
    }
    out
}

fn moeda(v: &Decimal) -> String {
    formatar_pt(v, 2, 2)
}

// Java: SimplesNacionalCalculoService.memoriaCalculo
fn memoria(tipo: &TipoReceita, v_rbsn: &Decimal, v_bc: &Decimal, aliquota: &Option<Decimal>, valor: &(Decimal, Decimal)) -> String {
    let zero = Decimal::zero();
    [
        "Receita bruta do Simples Nacional de R$ ", &moeda(v_rbsn), " (", &tipo.descricao, "). A base de cálculo utilizada é de R$ ", &moeda(v_bc),
        ", com alíquota efetiva de ", &formatar_pt(aliquota.as_ref().unwrap_or(&zero), 2, 4), "%. Valor devido de R$ ", &moeda(&valor.0),
        " e pendente/suspenso de R$ ", &moeda(&valor.1), ".",
    ]
    .concat()
}

/// Par de alíquotas depois do deslocamento da compra governamental e do arredondamento do leiaute (testável sem banco).
pub fn aliquotas_transformadas(p_ibs: &Option<Decimal>, p_cbs: &Option<Decimal>, tp_ente: Option<i64>, fator: &Option<Decimal>, casas: Option<i64>) -> Result<(Option<Decimal>, Option<Decimal>), String> {
    let (i, c) = deslocar(p_ibs, p_cbs, tp_ente, fator)?;
    Ok(match casas {
        Some(n) => (i.map(|v| v.set_scale(n as i32, MODO)), c.map(|v| v.set_scale(n as i32, MODO))),
        None => (i, c),
    })
}

// Java: SimplesNacionalCalculoService.calcularItem
pub fn calcular_item(i: &Insumo) -> Result<Resultado, String> {
    let tipo = i.tipo;
    let is_compoe = tipo.is_compoe_receita == Some(true);
    let zero = Decimal::zero();
    let v_rbsn = if tipo.compoe_receita == Some(true) {
        let mut parcelas: Vec<&Decimal> = Vec::new();
        if let Some(b) = &i.base {
            parcelas.push(b);
        }
        if is_compoe {
            if let Some(v) = &i.valor_is {
                parcelas.push(v);
            }
        }
        arredondar(&totalizar(parcelas.into_iter()))
    } else {
        zero.clone()
    };
    let motivo = if i.regime.calcula == Some(false) { Some(motivo_somente_receita()) } else { i.motivo.clone() };
    if let Some(m) = motivo {
        let trib = Trib { v_rbsn: Some(v_rbsn), tp_rbsn: Some(tipo.codigo), tp_rbsn_desc: Some(tipo.descricao.clone()), ..Trib::default() };
        return Ok(Resultado { estado: Estado::NaoCalculado, motivo: Some(m), trib });
    }
    let (p_ibs, p_cbs) = aliquotas_transformadas(&i.p_ibs, &i.p_cbs, i.tp_ente_gov, &i.fator_transicao, i.casas)?;
    let fator = &tipo.fator;
    let pend = tipo.pendente_suspenso == Some(true);
    let v_bc = arredondar(&v_rbsn.multiply(fator));
    let valor_ibs = arredondar(&valor_tributo(&v_rbsn, fator, &p_ibs));
    let valor_cbs = arredondar(&valor_tributo(&v_rbsn, fator, &p_cbs));
    let gera_ibs = i.regime.gera_ibs == Some(true);
    let ibs = if gera_ibs { Some(repartir(i.regime, &valor_ibs, pend)?) } else { None };
    let cbs = repartir(i.regime, &valor_cbs, pend)?;
    let mut parcelas: Vec<&Decimal> = Vec::new();
    if let Some(x) = &ibs {
        parcelas.push(&x.0);
    }
    parcelas.push(&cbs.0);
    if let Some(v) = &i.valor_is {
        parcelas.push(v);
    }
    let total = totalizar(parcelas.into_iter());
    let trib = Trib {
        v_rbsn: Some(v_rbsn.clone()),
        tp_rbsn: Some(tipo.codigo),
        tp_rbsn_desc: Some(tipo.descricao.clone()),
        v_bc: Some(v_bc.clone()),
        p_ibs: if gera_ibs { p_ibs.clone() } else { None },
        v_ibs: ibs.as_ref().map(|x| x.0.clone()),
        v_ibs_pend: ibs.as_ref().map(|x| x.1.clone()),
        p_cbs: p_cbs.clone(),
        v_cbs: Some(cbs.0.clone()),
        v_cbs_pend: Some(cbs.1.clone()),
        is: i.valor_is.clone(),
        total_item: Some(total),
        mem_cbs: Some(memoria(tipo, &v_rbsn, &v_bc, &p_cbs, &cbs)),
        mem_ibs: ibs.as_ref().map(|x| memoria(tipo, &v_rbsn, &v_bc, &p_ibs, x)),
    };
    Ok(Resultado { estado: Estado::Calculado, motivo: None, trib })
}

// Java: ArredondamentoUtils.formatarMoeda (TDec1302)
pub fn json_valor(v: &Decimal) -> Json {
    Json::Str(v.set_scale(2, MODO).to_plain_string())
}

// Java: ArredondamentoUtils.formatarAliquota (TDec0302_04)
pub fn json_aliquota(v: &Decimal) -> Json {
    let s = v.set_scale(4, MODO).strip_trailing_zeros();
    let s = if s.scale() < 2 { s.set_scale(2, MODO) } else { s };
    Json::Str(s.to_plain_string())
}

pub fn motivo_json(m: &Motivo) -> Json {
    Json::obj().put("codigo", Json::str(m.codigo)).put("descricao", Json::str(&m.descricao)).build()
}

pub fn trib_json(t: &Trib) -> Json {
    let mem = match &t.mem_cbs {
        Some(c) => Some(
            Json::obj().put("cbs", Json::str(c)).opt("ibs", t.mem_ibs.as_deref().map(Json::str)).build(),
        ),
        None => None,
    };
    Json::obj()
        .opt("vRBSNitem", t.v_rbsn.as_ref().map(json_valor))
        .opt("tpRBSN", t.tp_rbsn.map(Json::int))
        .opt("tpRBSNDescricao", t.tp_rbsn_desc.as_deref().map(Json::str))
        .opt("vBC", t.v_bc.as_ref().map(json_valor))
        .opt("pIBSSN", t.p_ibs.as_ref().map(json_aliquota))
        .opt("vIBSSN", t.v_ibs.as_ref().map(json_valor))
        .opt("vIBSPendSusp", t.v_ibs_pend.as_ref().map(json_valor))
        .opt("pCBSSN", t.p_cbs.as_ref().map(json_aliquota))
        .opt("vCBSSN", t.v_cbs.as_ref().map(json_valor))
        .opt("vCBSPendSusp", t.v_cbs_pend.as_ref().map(json_valor))
        .opt("IS", t.is.as_ref().map(|v| Json::obj().put("valor", json_valor(v)).build()))
        .opt("totalItem", t.total_item.as_ref().map(json_valor))
        .opt("memoriaCalculo", mem)
        .build()
}

fn soma(tribs: &[&Trib], f: impl for<'a> Fn(&'a Trib) -> Option<&'a Decimal>) -> Option<Decimal> {
    let v: Vec<&Decimal> = tribs.iter().filter_map(|t| f(*t)).collect();
    if v.is_empty() {
        None
    } else {
        Some(totalizar(v.into_iter()))
    }
}

/// `TotalSimplesDomain.totalizar`: `None` se nenhum objeto tem `tribCalc`.
pub fn total_json(tribs: &[&Trib]) -> Option<Json> {
    if tribs.is_empty() {
        return None;
    }
    let ibs = soma(tribs, |t| t.v_ibs.as_ref());
    let cbs = soma(tribs, |t| t.v_cbs.as_ref());
    let is = soma(tribs, |t| t.is.as_ref());
    let total = if ibs.is_some() || cbs.is_some() || is.is_some() {
        Some(totalizar([&ibs, &cbs, &is].into_iter().flatten()))
    } else {
        None
    };
    Some(
        Json::obj()
            .opt("vRBSNtot", soma(tribs, |t| t.v_rbsn.as_ref()).as_ref().map(json_valor))
            .opt("vBC", soma(tribs, |t| t.v_bc.as_ref()).as_ref().map(json_valor))
            .opt("vIBSSNtot", ibs.as_ref().map(json_valor))
            .opt("vIBSSNtotPendSusp", soma(tribs, |t| t.v_ibs_pend.as_ref()).as_ref().map(json_valor))
            .opt("vCBSSNtot", cbs.as_ref().map(json_valor))
            .opt("vCBSSNtotPendSusp", soma(tribs, |t| t.v_cbs_pend.as_ref()).as_ref().map(json_valor))
            .opt("totalIs", is.as_ref().map(json_valor))
            .opt("totalTributos", total.as_ref().map(json_valor))
            .build(),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::cmp::Ordering;

    fn d(s: &str) -> Decimal {
        Decimal::parse(s).unwrap()
    }

    fn regime(devido: Destino, pendente: Destino, gera_ibs: bool) -> Regime {
        Regime { codigo: "T".to_string(), calcula: Some(true), gera_ibs: Some(gera_ibs), devido: Some(devido), pendente: Some(pendente) }
    }

    fn pleno() -> Regime {
        regime(Destino::Devido, Destino::PendenteSuspenso, true)
    }

    fn tipo(codigo: i64, fator: &str, pendente: bool, is_compoe: bool) -> TipoReceita {
        TipoReceita {
            codigo,
            descricao: "Receita bruta - interna".to_string(),
            compoe_receita: Some(true),
            is_compoe_receita: Some(is_compoe),
            fator: d(fator),
            pendente_suspenso: Some(pendente),
            exige_aliquota: Some(true),
            vedado_nao_tributavel: Some(false),
        }
    }

    fn calcular(r: &Regime, t: &TipoReceita, base: &str, vis: Option<&str>, p_ibs: &str, p_cbs: &str, tp_ente: Option<i64>, fator: Option<&str>) -> Trib {
        let i = Insumo {
            regime: r,
            tipo: t,
            motivo: None,
            base: Some(d(base)),
            valor_is: vis.map(d),
            p_ibs: Some(d(p_ibs)),
            p_cbs: Some(d(p_cbs)),
            tp_ente_gov: tp_ente,
            fator_transicao: fator.map(d),
            casas: None,
        };
        let res = calcular_item(&i).unwrap();
        assert_eq!(res.estado, Estado::Calculado);
        res.trib
    }

    fn v(x: &Option<Decimal>) -> String {
        json_valor(x.as_ref().unwrap()).as_str().unwrap().to_string()
    }

    // Teste_SimplesNacionalCalculoService: receita interna
    #[test]
    fn vetor_interna() {
        let t = calcular(&pleno(), &tipo(1, "1.0", false, false), "1000.00", None, "1.25", "2.75", None, None);
        assert_eq!((v(&t.v_ibs).as_str(), v(&t.v_cbs).as_str(), v(&t.total_item).as_str()), ("12.50", "27.50", "40.00"));
        assert_eq!(t.mem_cbs.unwrap(), "Receita bruta do Simples Nacional de R$ 1.000,00 (Receita bruta - interna). A base de cálculo utilizada é de R$ 1.000,00, com alíquota efetiva de 2,75%. Valor devido de R$ 27,50 e pendente/suspenso de R$ 0,00.");
    }

    // 950 + vIS 50: 11.875 e 26.125 arredondam para 11.88 e 26.12 (HALF_EVEN); o IS só entra no totalItem
    #[test]
    fn vetor_imposto_seletivo() {
        let t = calcular(&pleno(), &tipo(1, "1.0", false, false), "950.00", Some("50.00"), "1.25", "2.75", None, None);
        assert_eq!((v(&t.v_ibs).as_str(), v(&t.v_cbs).as_str(), v(&t.is).as_str(), v(&t.total_item).as_str()), ("11.88", "26.12", "50.00", "88.00"));
        assert_eq!(v(&t.v_rbsn), "950.00");
    }

    // Hipótese de teste do Java: com `impostoSeletivoCompoeReceita` ligado a receita é 1000.00
    #[test]
    fn vetor_is_compoe_receita() {
        let t = calcular(&pleno(), &tipo(1, "1.0", false, true), "950.00", Some("50.00"), "1.25", "2.75", None, None);
        assert_eq!(v(&t.v_rbsn), "1000.00");
        assert_eq!((v(&t.v_ibs).as_str(), v(&t.v_cbs).as_str()), ("12.50", "27.50"));
    }

    #[test]
    fn vetor_tprbsn_5_fator_meio() {
        let t = calcular(&pleno(), &tipo(5, "0.5", false, false), "1000.00", None, "1.25", "2.75", None, None);
        assert_eq!((v(&t.v_bc).as_str(), v(&t.v_ibs).as_str(), v(&t.v_cbs).as_str()), ("500.00", "6.25", "13.75"));
    }

    #[test]
    fn vetor_pendente_suspenso() {
        let t = calcular(&pleno(), &tipo(4, "1.0", true, false), "1000.00", None, "1.25", "2.75", None, None);
        assert_eq!((v(&t.v_ibs_pend).as_str(), v(&t.v_cbs_pend).as_str(), v(&t.total_item).as_str()), ("12.50", "27.50", "0.00"));
    }

    #[test]
    fn vetor_destino_zero() {
        let r = regime(Destino::PendenteSuspenso, Destino::Zero, true);
        let t = calcular(&r, &tipo(4, "1.0", true, false), "1000.00", None, "1.25", "2.75", None, None);
        for x in [&t.v_ibs, &t.v_cbs, &t.v_ibs_pend, &t.v_cbs_pend, &t.total_item] {
            assert_eq!(v(x), "0.00");
        }
    }

    #[test]
    fn vetor_uniao() {
        let t = calcular(&pleno(), &tipo(1, "1.0", false, false), "1000.00", None, "1.25", "2.75", Some(1), None);
        assert_eq!(json_aliquota(t.p_cbs.as_ref().unwrap()).as_str(), Some("4.00"));
        assert_eq!(json_aliquota(t.p_ibs.as_ref().unwrap()).as_str(), Some("0.00"));
        assert_eq!(v(&t.v_cbs), "40.00");
    }

    #[test]
    fn vetor_estado_fator_dez_por_cento() {
        let (i, c) = aliquotas_transformadas(&Some(d("1.25")), &Some(d("2.75")), Some(2), &Some(d("0.10")), None).unwrap();
        assert_eq!(i.unwrap().compare_to(&d("1.525")), Ordering::Equal);
        assert_eq!(c.unwrap().compare_to(&d("2.475")), Ordering::Equal);
    }

    #[test]
    fn estado_sem_fator_e_falha_tecnica() {
        let e = aliquotas_transformadas(&Some(d("1")), &Some(d("1")), Some(3), &None, None).unwrap_err();
        assert_eq!(e, "Fator de transição de compra governamental não resolvido para tpEnteGov 3");
    }

    // Teste_ArredondamentoUtils
    #[test]
    fn formatos_de_saida() {
        let a = |s: &str| json_aliquota(&d(s)).as_str().unwrap().to_string();
        assert_eq!(a("1.683937937838946361026295"), "1.6839");
        assert_eq!(a("0.01867380622521988789135487"), "0.0187");
        assert_eq!(a("2.8780"), "2.878");
        assert_eq!(a("0"), "0.00");
        assert_eq!(a("60.0000"), "60.00");
        let m = |s: &str| json_valor(&d(s)).as_str().unwrap().to_string();
        assert_eq!(m("804.37"), "804.37");
        assert_eq!(m("0"), "0.00");
        assert_eq!(m("0E-8"), "0.00");
        assert_eq!(m("2.005"), "2.00");
        assert_eq!(m("2.015"), "2.02");
        assert_eq!(m("224.774999995"), "224.77");
    }

    #[test]
    fn decimal_format_pt_br() {
        assert_eq!(formatar_pt(&d("1234567.895"), 2, 2), "1.234.567,90");
        assert_eq!(formatar_pt(&d("1000"), 2, 2), "1.000,00");
        assert_eq!(formatar_pt(&d("2.75"), 2, 4), "2,75");
        assert_eq!(formatar_pt(&d("0.0257"), 2, 4), "0,0257");
        assert_eq!(formatar_pt(&d("1.12345"), 2, 4), "1,1234");
        assert_eq!(formatar_pt(&d("1.12355"), 2, 4), "1,1236");
        assert_eq!(formatar_pt(&d("0"), 2, 4), "0,00");
    }
}
