//! Cálculo de um item: validações do `ProcessamentoItemService`, CBS e IBS (`CalculoCbsIbsService`), Imposto Seletivo,
//! compra governamental e agrupamento (`CalculoTributoService`), memória de cálculo (`MemoriaCalculoService`).
//! Os itens são processados em sequência; dentro do item, IS, depois CBS, IBS UF e IBS Município (o primeiro erro vence).

use super::super::nomenc::Nom;
use super::super::Dados;
use super::cod::*;
use super::entrada::*;
use super::expr::{avaliar, Vars};
use super::repo::{self, dividir_por_cem, Clas, TipoDfe, Trat};
use super::saida::*;
use crate::decimal::{Decimal, RoundingMode};

/// Contexto da operação, comum aos itens.
pub struct Ctx<'a> {
    pub d: &'a Dados,
    /// Data do fato gerador (`AAAA-MM-DD`).
    pub data: &'a str,
    pub municipio: i64,
    pub uf: &'a str,
    pub tipo: Option<&'a TipoDfe>,
    pub tp_ente: Option<i64>,
    pub tp_doc: Option<i64>,
}

fn ano(data: &str) -> i32 {
    data.get(..4).and_then(|a| a.parse().ok()).unwrap_or(0)
}

fn branco(s: &Option<String>) -> bool {
    s.as_deref().map_or(true, |x| x.trim().is_empty())
}

fn arredondar(v: &Decimal) -> Decimal {
    v.set_scale(8, RoundingMode::HalfEven)
}

/// `ArredondamentoUtils.multiplicar`.
fn multiplicar(a: &Decimal, b: &Decimal) -> Decimal {
    arredondar(&a.multiply(b))
}

fn txt(s: &Option<String>) -> &str {
    s.as_deref().unwrap_or("")
}

// ---------------------------------------------------------------- tratamento e classificação do item

struct AliqIs {
    ad_valorem: Option<Decimal>,
    ad_rem: Option<Decimal>,
    unidade: Option<String>,
}

struct Tc {
    /// Tratamento usado no cálculo (o da tributação regular, quando há desoneração).
    cbs: Trat,
    is: Option<Trat>,
    /// Tratamento original (o que exige o grupo de desoneração); só existe com desoneração.
    deson: Option<Trat>,
    aliq_is: Option<AliqIs>,
    tem_deson: bool,
}

// Java: ProcessamentoItemService.java:validarClassificacaoTributariaCbsIbs
fn validar_class(cl: &Clas, cst: &str, ncm: &Option<String>, nbs: &Option<String>) -> R<()> {
    if branco(ncm) && branco(nbs) {
        return Ok(());
    }
    if cl.cst != cst {
        return Err(erro_vinculo_cst(&cl.codigo, cst, "CBS e IBS"));
    }
    Ok(())
}

fn erro_vinculo_cst(cod: &str, cst: &str, tributo: &str) -> Erro {
    Erro::novo(
        &REG006,
        ["Classificação tributária (cClassTrib) de código ", cod, " não está vinculada à situação tributária (CST) de código ", cst, " (", tributo, ")"].concat(),
    )
}

fn vinculo_dfe(c: &Ctx, cl: &Clas) -> R<()> {
    match c.tipo {
        Some(t) => repo::validar_vinculo_tipo(c.d, t, cl.id, &cl.codigo, c.data),
        None => Ok(()),
    }
}

fn nao_vinculada(nom: Nom, valor: &str, cod: &str) -> Erro {
    match nom {
        Nom::Ncm => Erro::novo(&REG011, ["NCM de código ", valor, " não vinculada à Classificação Tributária de código ", cod, " (CBS e IBS)"].concat()),
        Nom::Nbs => Erro::novo(&REG012, ["NBS de código ", valor, " não vinculada à Classificação Tributária de código ", cod, " (CBS e IBS)"].concat()),
    }
}

fn incompleto(nom: Nom) -> Erro {
    match nom {
        Nom::Ncm => Erro::novo(&REG015, "NCM completo não informado".to_string()),
        Nom::Nbs => Erro::novo(&REG016, "NBS completo não informado".to_string()),
    }
}

/// `criticar` de NcmAplicavelService/NbsAplicavelService.
fn criticar(c: &Ctx, nom: Nom, valor: &str, cl: &Clas, tem: bool) -> R<()> {
    if !tem {
        return Ok(());
    }
    if !repo::vinculada(c.d, nom, cl.id, valor, c.data)? {
        return Err(nao_vinculada(nom, valor, &cl.codigo));
    }
    Ok(())
}

/// `validarNcmAplicavel` / `validarNbsAplicavel`.
fn validar_aplicavel(c: &Ctx, nom: Nom, valor: &Option<String>, cl: &Clas) -> R<()> {
    let tam = if matches!(nom, Nom::Ncm) { 8 } else { 9 };
    let v = txt(valor);
    let completo = v.chars().count() == tam;
    let tem = repo::tem_anexo(c.d, nom, cl.id, c.data)?;
    if tem && !completo {
        return Err(incompleto(nom));
    }
    if completo {
        criticar(c, nom, v, cl, tem)?;
    }
    Ok(())
}

fn incompativel(nome: &str, cod: &str, tipo: &TipoDfe) -> Erro {
    Erro::novo(
        &REG030,
        [nome, " não permitida para a Classificação Tributária de código ", cod, " no tipo de documento ", repo::sigla_exibe(&tipo.nome)].concat(),
    )
}

/// `ValidacaoNomenclaturaService.validar` (modo PERMISSIVO).
pub(super) fn validar_nomenclatura_dfe(c: &Ctx, t: &TipoDfe, cl: &Clas, ncm: &Option<String>, nbs: &Option<String>) -> R<()> {
    let tipos = repo::tipos_da_classificacao(c.d, cl.id, c.data)?;
    let resultado = if !tipos.contains(&t.nome) {
        "SEM"
    } else {
        let n = repo::tem_anexo(c.d, Nom::Ncm, cl.id, c.data)?;
        let b = repo::tem_anexo(c.d, Nom::Nbs, cl.id, c.data)?;
        repo::decidir(&t.nome, &cl.codigo, n, b)
    };
    let (ncm_b, nbs_b) = (!branco(ncm), !branco(nbs));
    let len = |s: &Option<String>| txt(s).chars().count();
    let tem = |nom| repo::tem_anexo(c.d, nom, cl.id, c.data);
    match resultado {
        "NCM" | "EXCECAO_NCM" => {
            if nbs_b {
                return Err(incompativel("NBS", &cl.codigo, t));
            }
            if len(ncm) != 8 {
                return Err(incompleto(Nom::Ncm));
            }
            criticar(c, Nom::Ncm, txt(ncm), cl, tem(Nom::Ncm)?)
        }
        "NBS" | "EXCECAO_NBS" => {
            if ncm_b {
                return Err(incompativel("NCM", &cl.codigo, t));
            }
            if len(nbs) != 9 {
                return Err(incompleto(Nom::Nbs));
            }
            criticar(c, Nom::Nbs, txt(nbs), cl, tem(Nom::Nbs)?)
        }
        "MISTO" => {
            if ncm_b {
                if len(ncm) != 8 {
                    return Err(incompleto(Nom::Ncm));
                }
                criticar(c, Nom::Ncm, txt(ncm), cl, tem(Nom::Ncm)?)
            } else if nbs_b {
                if len(nbs) != 9 {
                    return Err(incompleto(Nom::Nbs));
                }
                criticar(c, Nom::Nbs, txt(nbs), cl, tem(Nom::Nbs)?)
            } else {
                Err(Erro::novo(
                    &REG033,
                    ["A Classificação Tributária de código ", &cl.codigo, " exige NCM ou NBS completo para o tipo de documento ", repo::sigla_exibe(&t.nome)].concat(),
                ))
            }
        }
        _ => {
            if !ncm_b && !nbs_b {
                return Ok(());
            }
            if matches!(t.nome.as_str(), "NFE" | "NFCE" | "NFSE") {
                if t.nome == "NFSE" {
                    if ncm_b {
                        return Err(incompativel("NCM", &cl.codigo, t));
                    }
                } else if nbs_b {
                    return Err(incompativel("NBS", &cl.codigo, t));
                }
                return Ok(());
            }
            if ncm_b {
                validar_aplicavel(c, Nom::Ncm, ncm, cl)
            } else {
                validar_aplicavel(c, Nom::Nbs, nbs, cl)
            }
        }
    }
}

fn nomenclatura_rotulo(item: &Item) -> (&'static str, &str) {
    if !branco(&item.ncm) {
        ("NCM", txt(&item.ncm))
    } else {
        ("NBS", txt(&item.nbs))
    }
}

// Java: ProcessamentoItemService.java:analisarAliquotaImpostoSeletivo
fn analisar_aliquota_is(c: &Ctx, item: &Item) -> R<Option<AliqIs>> {
    let informadas = match (&item.imposto_seletivo, &item.aliquotas) {
        (Some(_), Some(a)) => a.imposto_seletivo.as_ref(),
        _ => None,
    };
    if let (Some(inf), Some(is)) = (informadas, &item.imposto_seletivo) {
        if inf.ad_rem.is_some() && branco(&is.unidade) {
            return Err(Erro::novo(
                &REG023,
                "A unidade de medida do Imposto Seletivo deve ser informada quando a alíquota ad rem é informada pelo usuário".to_string(),
            ));
        }
    }
    let mut ad_valorem = informadas.and_then(|i| i.ad_valorem.clone());
    let mut ad_rem = informadas.and_then(|i| i.ad_rem.clone());
    let mut unidade = if ad_rem.is_some() { item.imposto_seletivo.as_ref().and_then(|i| i.unidade.clone()) } else { None };
    let ncm = txt(&item.ncm);
    let nbs = txt(&item.nbs);
    if !branco(&item.ncm) && ncm.chars().count() == 8 {
        let (adv, adr) = repo::is_produto(c.d, ncm, c.data)?;
        if ad_valorem.is_none() {
            if let Some(v) = adv {
                ad_valorem = v;
            }
        }
        if ad_rem.is_none() {
            if let Some((v, u)) = adr {
                ad_rem = v;
                unidade = u;
            }
        }
    } else if !branco(&item.nbs) && nbs.chars().count() == 9 && ad_valorem.is_none() {
        ad_valorem = repo::adval_servico(c.d, Some(nbs), 1, None, c.data)?;
    }
    if ad_valorem.is_some() || ad_rem.is_some() {
        return Ok(Some(AliqIs { ad_valorem, ad_rem, unidade }));
    }
    Ok(None)
}

// Java: ProcessamentoItemService.java:existeIncidenciaImpostoSeletivo
fn existe_incidencia_is(c: &Ctx, item: &Item) -> R<bool> {
    let ncm = txt(&item.ncm);
    let nbs = txt(&item.nbs);
    if !branco(&item.ncm) && ncm.chars().count() == 8 {
        let (adv, adr) = repo::is_produto(c.d, ncm, c.data)?;
        return Ok(adv.is_some() || adr.is_some());
    }
    if !branco(&item.nbs) && nbs.chars().count() == 9 {
        return Ok(repo::is_servico(c.d, nbs, c.data)?.is_some());
    }
    Ok(false)
}

fn validar_qtd_unidade(item: &Item, a: &AliqIs) -> R<()> {
    if a.ad_rem.is_some() {
        if let Some(is) = &item.imposto_seletivo {
            let ger = |m: &str| Erro::novo(&REG023, m.to_string());
            match &is.quantidade {
                None => return Err(ger("A quantidade do Imposto Seletivo deve ser informada para alíquota ad rem")),
                Some(q) if q.signum() <= 0 => return Err(ger("A quantidade do Imposto Seletivo deve ser maior do que zero para alíquota ad rem")),
                _ => {}
            }
            if is.unidade.is_none() {
                return Err(ger("A unidade de medida do Imposto Seletivo deve ser informada para alíquota ad rem"));
            }
        }
    }
    if let Some(q) = &item.quantidade {
        if q.signum() <= 0 {
            return Err(Erro::novo(&REG023, "A quantidade do item deve ser maior do que zero".to_string()));
        }
    }
    Ok(())
}

// Java: ProcessamentoItemService.java:obterTratamentoClassificacao
fn obter_tratamento(c: &Ctx, item: &Item) -> R<Tc> {
    let d = c.d;
    let (ncm, nbs) = (&item.ncm, &item.nbs);
    let mut cl = repo::classificacao(d, txt(&item.c_class_trib), 2, c.data)?;
    validar_class(&cl, txt(&item.cst), ncm, nbs)?;
    vinculo_dfe(c, &cl)?;
    let mut trat = repo::tratamento_classificacao(d, cl.id, c.data)?;
    let mut deson = None;
    let mut tem_deson = false;
    if trat.exige_desoneracao {
        let reg = match &item.trib_regular {
            Some(r) => r,
            None => {
                return Err(Erro::novo(
                    &REG009,
                    ["Dados da tributação regular devem ser informados para cClassTrib ", txt(&item.c_class_trib), " e CST ", txt(&item.cst)].concat(),
                ))
            }
        };
        let (cst, cc) = (txt(&reg.cst), txt(&reg.c_class_trib));
        deson = Some(trat.clone());
        cl = repo::classificacao(d, cc, 2, c.data)?;
        validar_class(&cl, cst, ncm, nbs)?;
        vinculo_dfe(c, &cl)?;
        trat = repo::tratamento_classificacao(d, cl.id, c.data)?;
        if trat.incompat_suspensao {
            return Err(Erro::novo(
                &REG010,
                ["Classificação tributária (cClassTrib) ", cc, " e situação tributária (CST) ", cst, " incompatíveis com suspensão"].concat(),
            ));
        }
        tem_deson = true;
    } else if let (Some(reg), Some(_)) = (&item.trib_regular, c.tipo) {
        let outra = repo::classificacao(d, txt(&reg.c_class_trib), 2, c.data)?;
        vinculo_dfe(c, &outra)?;
    }

    match c.tipo {
        Some(t) => validar_nomenclatura_dfe(c, t, &cl, ncm, nbs)?,
        None => {
            if branco(ncm) && branco(nbs) {
                validar_aplicavel(c, Nom::Ncm, ncm, &cl)?;
                validar_aplicavel(c, Nom::Nbs, nbs, &cl)?;
            }
            if !branco(ncm) && branco(nbs) {
                validar_aplicavel(c, Nom::Ncm, ncm, &cl)?;
            }
            if !branco(nbs) && branco(ncm) {
                validar_aplicavel(c, Nom::Nbs, nbs, &cl)?;
            }
        }
    }

    let aliq_is = analisar_aliquota_is(c, item)?;
    let (rot, cod) = nomenclatura_rotulo(item);
    if let (Some(t), Some(_)) = (c.tipo, &aliq_is) {
        if !matches!(t.nome.as_str(), "NFE" | "NFCE") {
            return Err(Erro::novo(
                &REG032,
                ["O tipo de documento fiscal (tpDoc) ", &t.tipo.to_string(), " não admite Imposto Seletivo, exigido para ", rot, " de código ", cod].concat(),
            ));
        }
    }
    let nao_informado = || {
        Erro::novo(&REG013, ["Dados do Imposto Seletivo devem ser informados para ", rot, " ", cod, " e data ", c.data].concat())
    };
    if aliq_is.is_none() && ano(c.data) >= 2027 && existe_incidencia_is(c, item)? {
        if item.imposto_seletivo.is_none() {
            return Err(nao_informado());
        }
        return Err(Erro::novo(
            &REG035,
            ["A alíquota do Imposto Seletivo deve ser informada em aliquotasNominais.impostoSeletivo para ", rot, " ", cod, " e data ", c.data, ", pois ainda não foi definida em lei"].concat(),
        ));
    }
    let mut is_trat = None;
    if let Some(a) = &aliq_is {
        let is = match &item.imposto_seletivo {
            Some(i) => i,
            None => return Err(nao_informado()),
        };
        validar_qtd_unidade(item, a)?;
        repo::validar_cst(d, txt(&is.cst), 1, c.data)?;
        let cli = repo::classificacao(d, txt(&is.c_class_trib), 1, c.data)?;
        if cli.cst != txt(&is.cst) {
            return Err(erro_vinculo_cst(&cli.codigo, txt(&is.cst), "Imposto Seletivo"));
        }
        is_trat = Some(repo::tratamento_classificacao(d, cli.id, c.data)?);
    }
    Ok(Tc { cbs: trat, is: is_trat, deson, aliq_is, tem_deson })
}

// Java: ProcessamentoItemService.java:validarAliquotasNominais
fn validar_aliquotas_nominais(c: &Ctx, item: &Item) -> R<()> {
    if ano(c.data) < 2027 {
        if let Some(a) = &item.aliquotas {
            let is = a.imposto_seletivo.as_ref();
            if a.cbs.is_some()
                || a.ibs_estadual.is_some()
                || a.ibs_municipal.is_some()
                || is.map_or(false, |s| s.ad_valorem.is_some() || s.ad_rem.is_some())
            {
                return Err(Erro::novo(
                    &REG036,
                    "As alíquotas nominais não podem ser informadas para operações com fato gerador anterior a 01/01/2027, pois a calculadora resolve as alíquotas vigentes".to_string(),
                ));
            }
        }
        return Ok(());
    }
    if repo::situacao_grupo_ibscbs(c.d, txt(&item.cst), 2, c.data)? != Some(true) {
        return Ok(());
    }
    match &item.aliquotas {
        Some(a) if a.cbs.is_some() && a.ibs_estadual.is_some() && a.ibs_municipal.is_some() => Ok(()),
        _ => Err(Erro::novo(
            &REG037,
            "As alíquotas nominais (os três campos cbs, ibsEstadual e ibsMunicipal) devem ser informadas para operações com fato gerador a partir de 01/01/2027".to_string(),
        )),
    }
}

/// Base de cálculo sem `gComponentesBC`.
// Java: ProcessamentoItemService.java:validarBaseCalculoLegado
fn base_legado(item: &mut Item) -> R<()> {
    let is = match &item.imposto_seletivo {
        None => {
            return match item.base_calculo {
                None => Err(Erro::novo(
                    &REG025,
                    "A base de cálculo de CBS e IBS deve ser informada quando o grupo do Imposto Seletivo não é informado".to_string(),
                )),
                Some(_) => Ok(()),
            }
        }
        Some(i) => i,
    };
    let bcis = match &is.base_calculo {
        Some(b) => b.clone(),
        None => {
            return Err(Erro::novo(
                &REG023,
                "A base de cálculo do Imposto Seletivo deve ser informada quando o grupo de Imposto Seletivo é informado".to_string(),
            ))
        }
    };
    let bc = match &item.base_calculo {
        None => {
            item.base_calculo = Some(arredondar(&bcis.add(&is.informado())));
            return Ok(());
        }
        Some(b) => b,
    };
    if let Some(ii) = &is.imposto_informado {
        if bc.compare_to(&bcis.add(ii)) != std::cmp::Ordering::Equal {
            return Err(Erro::novo(
                &REG026,
                ["A base de cálculo de CBS e IBS informada ", &bc.to_string(), " difere da soma da base de cálculo do Imposto Seletivo ", &bcis.to_string(), " com o Imposto Seletivo informado ", &ii.to_string()].concat(),
            ));
        }
    } else if bc.compare_to(&bcis) == std::cmp::Ordering::Less {
        return Err(Erro::novo(
            &REG027,
            ["A base de cálculo de CBS e IBS informada ", &bc.to_string(), " é menor que a base de cálculo do Imposto Seletivo ", &bcis.to_string()].concat(),
        ));
    }
    Ok(())
}

/// `ElementoBaseCalculo`: (índice do componente, soma?, bases RG/IS/SN, natureza, ano inicial, ano final, DF-e válidos).
type Elem = (usize, bool, [bool; 3], Option<char>, i32, i32, &'static [i64]);
const ELEMENTOS: [Elem; 15] = [
    (0, true, [true, true, true], None, 2026, 2033, &[55, 65]),
    (1, true, [true, true, true], None, 2026, 2033, &[55, 65]),
    (2, true, [true, true, true], None, 2026, 2033, &[55, 65]),
    (3, true, [true, true, true], None, 2026, 2033, &[55, 65]),
    (4, true, [true, true, false], Some('B'), 2026, 2033, &[55]),
    (5, true, [true, false, true], None, 2027, 2033, &[55, 65]),
    (6, false, [true, true, true], None, 2026, 2033, &[55, 65]),
    (7, false, [true, true, false], None, 2026, 2026, &[55, 65]),
    (8, false, [true, true, false], None, 2026, 2026, &[55, 65]),
    (9, false, [true, true, false], Some('B'), 2026, 2032, &[55, 65]),
    (10, false, [true, true, false], Some('B'), 2026, 2032, &[55]),
    (11, false, [true, true, false], Some('B'), 2026, 2032, &[55, 65]),
    (12, false, [true, true, false], Some('B'), 2026, 2032, &[55]),
    (13, false, [true, true, false], Some('B'), 2026, 2032, &[55, 65]),
    (14, false, [true, true, false], Some('S'), 2026, 2032, &[55, 65]),
];

/// Base de cálculo a partir de `gComponentesBC`.
// Java: ProcessamentoItemService.java:validarBaseCalculoComComponentes + BaseCalculoUnificadaService.java:calcular
fn base_componentes(c: &Ctx, item: &mut Item) -> R<()> {
    let tp = match c.tp_doc {
        Some(t) if t == 55 || t == 65 => t,
        _ => return Err(Erro::novo(&REG024, "Tipo de documento deve ser 55 (NF-e) ou 65 (NFC-e)".to_string())),
    };
    let natureza = match (!branco(&item.ncm), !branco(&item.nbs)) {
        (true, false) => Some('B'),
        (false, true) => Some('S'),
        _ => None,
    };
    let ano = ano(c.data);
    let comp = match &item.componentes {
        Some(x) => x,
        None => return Err(Erro::npe()),
    };
    // somas [soma, subtrai] por base RG, IS, SN
    let mut acum = [[Decimal::zero(), Decimal::zero()], [Decimal::zero(), Decimal::zero()], [Decimal::zero(), Decimal::zero()]];
    for (i, soma, bases, nat, ini, fim, tipos) in ELEMENTOS {
        let compoe = ano >= ini && ano <= fim && (nat.is_none() || nat == natureza) && tipos.contains(&tp);
        let valor = match &comp.v[i] {
            Some(v) if compoe && v.signum() != 0 => v,
            _ => continue,
        };
        for (b, aplica) in bases.iter().enumerate() {
            if *aplica {
                let k = if soma { 0 } else { 1 };
                acum[b][k] = acum[b][k].add(valor);
            }
        }
    }
    let base = |b: usize| arredondar(&acum[b][0].subtract(&acum[b][1]));
    if let Some(is) = item.imposto_seletivo.as_mut() {
        let calc = base(1);
        if calc.signum() < 0 {
            return Err(Erro::novo(&REG023, "A base de cálculo do Imposto Seletivo calculada a partir dos componentes é negativa".to_string()));
        }
        match &is.base_calculo {
            Some(decl) if decl.compare_to(&arredondar(&calc)) != std::cmp::Ordering::Equal => return Err(inconsistente(decl, &calc)),
            Some(_) => {}
            None => is.base_calculo = Some(calc),
        }
        return Ok(());
    }
    let calc = base(0);
    if calc.signum() < 0 {
        return Err(Erro::novo(&REG023, "A base de cálculo calculada a partir dos componentes é negativa".to_string()));
    }
    match &item.base_calculo {
        Some(decl) if decl.compare_to(&arredondar(&calc)) != std::cmp::Ordering::Equal => Err(inconsistente(decl, &calc)),
        Some(_) => Ok(()),
        None => {
            item.base_calculo = Some(calc);
            Ok(())
        }
    }
}

fn inconsistente(decl: &Decimal, calc: &Decimal) -> Erro {
    Erro::novo(&REG034, ["A base de cálculo declarada (", &decl.to_string(), ") diverge da base calculada a partir dos componentes informados (", &calc.to_string(), ")"].concat())
}

// ---------------------------------------------------------------- entrada de um item

/// `processarItem`: valida, calcula e devolve os tributos do item.
pub fn processar_item(c: &Ctx, item: &mut Item) -> R<Tributos> {
    // Java: ProcessamentoItemService.java:processarItem (padrões da plataforma)
    if item.quantidade.is_none() {
        item.quantidade = Some(Decimal::one());
    }
    if item.unidade.is_none() {
        item.unidade = Some("UN".to_string());
    }
    if item.componentes.as_ref().map_or(false, |x| x.possui()) {
        base_componentes(c, item)?;
    } else {
        base_legado(item)?;
    }


    // Java: ProcessamentoItemService.java:validarNcmNbs
    if !branco(&item.ncm) && !branco(&item.nbs) {
        return Err(Erro::novo(&REG001, "Não é permitido informar NCM e NBS simultaneamente para um item".to_string()));
    }
    if !branco(&item.ncm) && !repo::existe_ncm(c.d, txt(&item.ncm), c.data)? {
        return Err(Erro::novo(&REG002, ["NCM de código ", txt(&item.ncm), " não encontrada para a data ", c.data].concat()));
    }
    if !branco(&item.nbs) && !repo::existe_nbs(c.d, txt(&item.nbs), c.data)? {
        return Err(Erro::novo(&REG003, ["NBS de código ", txt(&item.nbs), " não encontrada para a data ", c.data].concat()));
    }
    repo::validar_cst(c.d, txt(&item.cst), 2, c.data)?;
    validar_aliquotas_nominais(c, item)?;
    let tc = obter_tratamento(c, item)?;
    let uf_cd = repo::uf_codigo(c.d, c.uf)?;
    let p_redutor = repo::redutor(c.d, c.tp_ente, c.data)?;
    calcular(c, item, &tc, uf_cd, &p_redutor)
}

// ---------------------------------------------------------------- Imposto Seletivo

fn vars_is(q: Option<&Decimal>, base_inf: Option<&Decimal>, is_inf: &Decimal, adv: Option<&Decimal>, adr: Option<&Decimal>, base: Option<&Decimal>, calc: Option<&Decimal>) -> Vars {
    let z = Decimal::zero();
    let v = Vars::new()
        .put("quantidade", q)
        .put("aliquota", None)
        .put("aliquotaEfetiva", None)
        .put("baseCalculoInformada", base_inf)
        .put("impostoSeletivoInformado", Some(is_inf))
        .put("impostoSeletivoCalculado", Some(&z))
        .put("percentualReducao", None)
        .put("aliquotaAdValorem", adv)
        .put("aliquotaAdRem", adr);
    let v = if let Some(b) = base { v.put("baseCalculo", Some(b)) } else { v };
    if let Some(t) = calc {
        v.put("tributoCalculado", Some(t))
    } else {
        v
    }
}

// Java: CalculoImpostoSeletivoService.java:calcularImpostoSeletivo
fn calcular_is(c: &Ctx, item: &Item, t: &Trat, a: &AliqIs) -> R<Is> {
    let tt = repo::tratamento_tributario(c.d, t.id_trat)?;
    let is = match &item.imposto_seletivo {
        Some(i) => i,
        None => return Err(Erro::npe()),
    };
    let adv = a.ad_valorem.as_ref().map(dividir_por_cem);
    let adr = a.ad_rem.as_ref();
    let inf = is.informado();
    let (q, bi) = (is.quantidade.as_ref(), is.base_calculo.as_ref());
    let exp = |e: &Option<String>| e.clone().unwrap_or_default();
    let base = avaliar(&exp(&tt.base), &vars_is(q, bi, &inf, adv.as_ref(), adr, None, None))?;
    let calc = avaliar(&exp(&tt.calculado), &vars_is(q, bi, &inf, adv.as_ref(), adr, Some(&base), None))?;
    let devido = match tt.devido.as_deref() {
        Some(e) if !e.trim().is_empty() => Some(avaliar(e, &vars_is(q, bi, &inf, adv.as_ref(), adr, Some(&base), Some(&calc)))?),
        _ => None,
    };
    Ok(Is {
        cst: txt(&is.cst).to_string(),
        c_class: txt(&is.c_class_trib).to_string(),
        vbc: base,
        p_is: adv.as_ref().map(|v| v.move_point_right(2)),
        p_espec: a.ad_rem.clone(),
        u_trib: is.unidade.clone(),
        q_trib: is.quantidade.clone(),
        v_is: devido,
        memoria: None,
    })
}

// ---------------------------------------------------------------- CBS e IBS

/// `\baliquota\b` com `\w` = `[A-Za-z0-9_]`.
fn usa_aliquota(e: &str) -> bool {
    let b = e.as_bytes();
    let w = |x: u8| x.is_ascii_alphanumeric() || x == b'_';
    let mut i = 0;
    while let Some(p) = e[i..].find("aliquota") {
        let ini = i + p;
        let fim = ini + 8;
        if (ini == 0 || !w(b[ini - 1])) && (fim >= b.len() || !w(b[fim])) {
            return true;
        }
        i = ini + 1;
    }
    false
}

/// Alíquota nominal informada (dividida por 100) ou a buscada no banco; devolve também se a nominal foi aplicada.
fn ou_nominal(nominal: &Option<Decimal>, buscar: impl FnOnce() -> R<Decimal>) -> R<(Decimal, bool)> {
    match nominal {
        Some(n) => Ok((dividir_por_cem(n), true)),
        None => Ok((buscar()?, false)),
    }
}

fn nao_branco(e: &Option<String>) -> Option<&str> {
    e.as_deref().filter(|x| !x.trim().is_empty())
}

struct Comuns<'a> {
    q: &'a Decimal,
    perc_red: Option<&'a Decimal>,
    base_inf: Option<&'a Decimal>,
    is_inf: &'a Decimal,
    is_calc: &'a Decimal,
}

// Java: CalculoCbsIbsService.java:calcularCbsIbs
fn calcular_cbs_ibs(c: &Ctx, tributo: i64, uf: Option<i64>, mun: Option<i64>, item: &Item, t: &Trat, is_calc: &Decimal, tem_reg: bool, p_redutor: &Decimal) -> R<Option<CbsIbs>> {
    let d = c.d;
    let tt = repo::tratamento_tributario(d, t.id_trat)?;
    let cl = repo::classificacao_calculo(d, t.id_class)?;
    let situacao = repo::situacao_grupo_ibscbs(d, txt(&item.cst), tributo, c.data)?;
    if tt.possui_ajuste {
        return Err(Erro::novo(
            &CAL007,
            ["A classificação tributária ", &cl.codigo, " ainda não possui tratamento tributário implementado na Calculadora. Essa funcionalidade está prevista no roadmap e será disponibilizada em versão futura."].concat(),
        ));
    }
    let perc_red = if tt.possui_reducao { Some(dividir_por_cem(&repo::percentual_reducao(d, cl.id, tributo, c.data)?)) } else { None };
    let tipo = if cl.codigo == "510001" { "Padrão" } else { cl.tipo_aliquota.as_str() };
    let nominal = item.aliquotas.as_ref().and_then(|a| match tributo {
        2 => a.cbs.clone(),
        3 => a.ibs_estadual.clone(),
        4 => a.ibs_municipal.clone(),
        _ => None,
    });
    let mut aplicada = false;
    let mut dividida = false;
    let valor_aliquota: Option<Decimal>;
    match tipo {
        "Padrão" => {
            let (v, ap) = ou_nominal(&nominal, || Ok(dividir_por_cem(&repo::aliquota_padrao(d, tributo, uf, mun, c.data)?)))?;
            (valor_aliquota, aplicada, dividida) = (Some(v), ap, true);
        }
        "Uniforme nacional (referência)" => {
            let (v, ap) = ou_nominal(&nominal, || Ok(dividir_por_cem(&repo::aliquota_referencia(d, tributo, c.data)?)))?;
            (valor_aliquota, aplicada, dividida) = (Some(v), ap, true);
        }
        "Uniforme setorial" => {
            if tt.possui_monofasia {
                // A CONFIRMAR: monofasia inalcançável (todo tratamento com monofasia tem ajuste e cai em CAL-007 antes).
                return Err(Erro::novo(&CAL007, ["A classificação tributária ", &cl.codigo, " ainda não possui tratamento tributário implementado na Calculadora. Essa funcionalidade está prevista no roadmap e será disponibilizada em versão futura."].concat()));
            }
            let (v, ap) = ou_nominal(&nominal, || {
                let mut v = repo::adval_servico(d, item.nbs.as_deref(), tributo, Some(cl.id), c.data)?;
                if v.is_none() {
                    v = repo::adval_por_classificacao(d, tributo, cl.id, c.data)?;
                }
                match v {
                    Some(v) => Ok(dividir_por_cem(&v)),
                    None => Err(Erro::novo(&REG023, ["Alíquota uniforme setorial não encontrada em ", c.data].concat())),
                }
            })?;
            (valor_aliquota, aplicada, dividida) = (Some(v), ap, true);
        }
        "Fixa" => {
            let (v, ap) = ou_nominal(&nominal, || match repo::adval_por_classificacao(d, tributo, cl.id, c.data)? {
                Some(v) => Ok(dividir_por_cem(&v)),
                None => Err(Erro::novo(&REG023, ["Alíquota fixa não encontrada em ", c.data].concat())),
            })?;
            (valor_aliquota, aplicada, dividida) = (Some(v), ap, true);
        }
        "Sem alíquota" => match &nominal {
            Some(n) => (valor_aliquota, aplicada, dividida) = (Some(dividir_por_cem(n)), true, true),
            None => valor_aliquota = Some(Decimal::zero()),
        },
        "Alíquotas Combinadas (Ad Valorem e Ad Rem)" => valor_aliquota = None,
        outro => {
            // `cClassTrib` e `cst` locais só existem com tributação regular; senão o Java imprime "null".
            let reg = item.trib_regular.as_ref().filter(|_| tem_reg);
            let cc = reg.map_or("null", |r| txt(&r.c_class_trib));
            let cs = reg.map_or("null", |r| txt(&r.cst));
            return Err(Erro::novo(&CAL006, ["Tipo de alíquota (", outro, ") desconhecido para cClassTrib ", cc, " e CST ", cs].concat()));
        }
    }

    let qtd = item.quantidade.clone().unwrap_or_else(Decimal::one);
    let is_inf = item.imposto_seletivo.as_ref().map_or_else(Decimal::zero, |i| i.informado());
    let cm = Comuns { q: &qtd, perc_red: perc_red.as_ref(), base_inf: item.base_calculo.as_ref(), is_inf: &is_inf, is_calc };
    let z = Decimal::zero();
    // ZERO para as variáveis que não se aplicam (`entry` troca null por ZERO), igual ao mapa do Java.
    let mono = |v: Vars| -> Vars {
        v.put("aliquotaAdRemPrincipal", None).put("aliquotaAdRemSecundaria", None).put("variacaoPontoPercentual", None).put("pBio", None).put("percentualDiferimento", None)
    };
    let ad = |v: Vars| -> Vars { v.put("aliquotaAdValorem", None).put("aliquotaAdRem", None) };

    // alíquota
    let exp_aliq = tt.aliquota.clone();
    let res_aliq: Option<Decimal> = if aplicada && !exp_aliq.as_deref().map_or(false, usa_aliquota) {
        valor_aliquota.clone()
    } else if let Some(e) = nao_branco(&exp_aliq) {
        let v = Vars::new().put("aliquota", valor_aliquota.as_ref()).put("quantidade", Some(cm.q)).put("percentualReducao", cm.perc_red);
        Some(avaliar(e, &mono(ad(v)))?)
    } else {
        None
    };
    // alíquota efetiva
    let res_efet: Option<Decimal> = match nao_branco(&tt.efetiva) {
        Some(e) => {
            let v = Vars::new()
                .put("quantidade", Some(cm.q))
                .put("aliquota", res_aliq.as_ref())
                .put("percentualReducao", cm.perc_red)
                .put("pRedutorCompraGov", Some(p_redutor));
            Some(avaliar(e, &mono(ad(v)))?)
        }
        None => None,
    };
    let base_vars = |extra_base: Option<&Decimal>, calc: Option<&Decimal>| -> Vars {
        let mut v = Vars::new()
            .put("quantidade", Some(cm.q))
            .put("aliquota", res_aliq.as_ref())
            .put("aliquotaEfetiva", res_efet.as_ref())
            .put("baseCalculoInformada", cm.base_inf)
            .put("impostoSeletivoInformado", Some(cm.is_inf))
            .put("impostoSeletivoCalculado", Some(cm.is_calc))
            .put("percentualReducao", cm.perc_red);
        if let Some(b) = extra_base {
            v = v.put("baseCalculo", Some(b));
        }
        if let Some(t) = calc {
            v = v.put("tributoCalculado", Some(t));
        }
        mono(ad(v))
    };
    let exp = |e: &Option<String>| e.clone().unwrap_or_default();
    let mut base = avaliar(&exp(&tt.base), &base_vars(None, None))?;
    if base.compare_to(&z) == std::cmp::Ordering::Less {
        base = Decimal::zero();
    }
    let mut calculado = avaliar(&exp(&tt.calculado), &base_vars(Some(&base), None))?;
    let mut devido = match nao_branco(&tt.devido) {
        Some(e) => Some(avaliar(e, &base_vars(Some(&base), Some(&calculado)))?),
        None => None,
    };
    let (mut p_dif, mut v_dif) = (None, None);
    if let (Some(ep), Some(ev)) = (nao_branco(&tt.perc_dif), nao_branco(&tt.val_dif)) {
        let v5 = |dif: Option<&Decimal>| {
            let mut v = Vars::new()
                .put("tributoCalculado", Some(&calculado))
                .put("quantidade", Some(cm.q))
                .put("baseCalculo", Some(&base))
                .put("aliquota", res_aliq.as_ref())
                .put("aliquotaEfetiva", res_efet.as_ref())
                .put("baseCalculoInformada", cm.base_inf)
                .put("impostoSeletivoInformado", Some(cm.is_inf))
                .put("impostoSeletivoCalculado", Some(cm.is_calc))
                .put("percentualReducao", cm.perc_red);
            if let Some(x) = dif {
                v = v.put("percentualDiferimento", Some(x));
            }
            ad(v)
        };
        let pd = avaliar(ep, &v5(None))?;
        let vd = avaliar(ev, &v5(Some(&pd)))?;
        // Java: CalculoCbsIbsService.java:calcularCbsIbs — o valor de diferimento é subtraído duas vezes (comportamento do Java)
        calculado = arredondar(&calculado.subtract(&vd));
        let dv = arredondar(&calculado.subtract(&vd));
        devido = Some(dv);
        if calculado.compare_to(&z) == std::cmp::Ordering::Less {
            calculado = Decimal::zero();
        }
        if let Some(x) = &devido {
            if x.compare_to(&z) == std::cmp::Ordering::Less {
                devido = Some(Decimal::zero());
            }
        }
        p_dif = Some(pd);
        v_dif = Some(vd);
    }

    match situacao {
        Some(true) => {}
        Some(false) => return Ok(None),
        None => return Err(Erro::npe()),
    }

    let red = if !cl.grupo_reducao || (tem_reg && c.tp_ente.is_none()) {
        None
    } else {
        match (&perc_red, &res_efet) {
            (Some(p), Some(e)) => Some(Red { p_red: p.move_point_right(2), p_efet: if dividida { e.move_point_right(2) } else { e.clone() } }),
            _ => None,
        }
    };
    let compra_gov = if c.tp_ente.is_some() {
        let e = match &res_efet {
            Some(e) => e,
            None => return Err(Erro::npe()),
        };
        let mut g = CompraGov::zero();
        let (p, v) = (e.move_point_right(2), devido.clone().unwrap_or_else(Decimal::zero));
        match tributo {
            2 => {
                g.p_cbs = p;
                g.v_cbs = v;
            }
            3 => {
                g.p_uf = p;
                g.v_uf = v;
            }
            _ => {
                g.p_mun = p;
                g.v_mun = v;
            }
        }
        Some(g)
    } else {
        None
    };
    let trib_regular = if tem_reg {
        let al = match &res_aliq {
            Some(a) => a,
            None => return Err(Erro::npe()),
        };
        let pr = perc_red.clone().unwrap_or_else(Decimal::zero);
        let efet = if tt.possui_reducao { multiplicar(al, &Decimal::one().subtract(&pr)) } else { al.clone() };
        let tributo_devido = multiplicar(&base, &efet);
        let reg = item.trib_regular.as_ref();
        Some(TribReg {
            cst: reg.and_then(|r| r.cst.clone()).unwrap_or_default(),
            c_class: reg.and_then(|r| r.c_class_trib.clone()).unwrap_or_default(),
            base: base.clone(),
            aliq_efet: if dividida { efet.move_point_right(2) } else { efet },
            devido: tributo_devido,
        })
    } else {
        None
    };
    let dif = match (&v_dif, &p_dif) {
        (Some(v), Some(p)) => Some(Dif { p: p.move_point_right(2), v: v.clone() }),
        _ => None,
    };
    Ok(Some(CbsIbs {
        red,
        compra_gov,
        trib_regular,
        dif,
        calculado: if tem_reg { Decimal::zero() } else { calculado },
        devido: if tem_reg { Some(Decimal::zero()) } else { devido },
        aliquota: if tem_reg {
            Some(Decimal::zero())
        } else {
            match &res_aliq {
                Some(a) if dividida => Some(a.move_point_right(2)),
                x => x.clone(),
            }
        },
        base,
        memoria: None,
    }))
}

// ---------------------------------------------------------------- memória de cálculo

/// `TokenizerService.substituirPlaceholders`.
fn substituir(t: &str, v: &[(&str, String)]) -> String {
    if !t.contains('[') {
        return t.to_string();
    }
    let mut out = String::with_capacity(t.len());
    let mut ultimo = 0;
    while ultimo < t.len() {
        let abre = match t[ultimo..].find('[') {
            Some(p) => ultimo + p,
            None => {
                out.push_str(&t[ultimo..]);
                break;
            }
        };
        let fecha = match t[abre + 1..].find(']') {
            Some(p) => abre + 1 + p,
            None => {
                out.push_str(&t[ultimo..]);
                break;
            }
        };
        out.push_str(&t[ultimo..abre]);
        let chave = &t[abre + 1..fecha];
        if let Some((_, x)) = v.iter().find(|(k, _)| *k == chave) {
            out.push_str(x);
        }
        ultimo = fecha + 1;
    }
    out
}

fn memoria(c: &Ctx, t: &Trat, valores: Vec<(&'static str, String)>) -> R<String> {
    let (norma, modelo) = repo::fundamentacao(c.d, t.id_class, c.data)?;
    let tt = repo::tratamento_tributario(c.d, t.id_trat)?;
    let mut v: Vec<(&str, String)> = vec![("norma", norma.unwrap_or_default()), ("tratamento", tt.descricao)];
    v.extend(valores);
    Ok(match modelo.as_deref() {
        Some(m) if !m.trim().is_empty() => substituir(m, &v),
        _ => "Texto de memória de cálculo não encontrado".to_string(),
    })
}

fn memoria_cbs(c: &Ctx, t: &Trat, o: &CbsIbs, q: &Decimal, un: &str) -> R<String> {
    let s = |x: &Option<Decimal>| x.as_ref().map_or_else(|| "0".to_string(), |d| d.to_string());
    let (pr, pd, vd) = (
        o.red.as_ref().map_or_else(|| "0".to_string(), |r| r.p_red.to_string()),
        o.dif.as_ref().map_or_else(|| "0".to_string(), |x| x.p.to_string()),
        o.dif.as_ref().map_or_else(|| "0".to_string(), |x| x.v.to_string()),
    );
    memoria(
        c,
        t,
        vec![
            ("base_calculo", o.base.to_string()),
            ("aliquota_ad_valorem", s(&o.aliquota)),
            ("aliquota_ad_rem", "0".to_string()),
            ("quantidade", q.to_string()),
            ("unidade", un.to_string()),
            ("percentual_reducao", pr),
            ("percentual_diferimento", pd),
            ("valor_diferimento", vd),
            ("aliquota_desoneracao", "0".to_string()),
            ("montante_desoneracao", "0".to_string()),
        ],
    )
}

// ---------------------------------------------------------------- compra governamental

/// `getValoresEfetivos`: rateio entre os entes.
fn valores_efetivos(g: &CompraGov, tp_ente: i64, p_transf: &Decimal, data: &str) -> CompraGov {
    if data < "2027-01-01" {
        return g.clone();
    }
    let mut r = CompraGov::zero();
    if tp_ente == 1 {
        r.p_cbs = g.p_cbs.add(&g.p_uf).add(&g.p_mun);
        r.v_cbs = g.v_cbs.add(&g.v_uf).add(&g.v_mun);
        return r;
    }
    let t = dividir_por_cem(p_transf);
    let p_transferir = g.p_cbs.multiply(&t);
    let v_transferir = g.v_cbs.multiply(&t);
    r.p_cbs = g.p_cbs.subtract(&p_transferir);
    r.v_cbs = g.v_cbs.subtract(&v_transferir);
    let p_final = p_transferir.add(&g.p_uf).add(&g.p_mun);
    let v_final = v_transferir.add(&g.v_uf).add(&g.v_mun);
    if tp_ente == 2 || tp_ente == 3 {
        r.p_uf = p_final;
        r.v_uf = v_final;
    } else if tp_ente == 4 {
        r.p_mun = p_final;
        r.v_mun = v_final;
    } else {
        // Consórcio e Comitê Gestor: `isMunicipio()` do Java usa o ente equivalente (Município).
        r.p_mun = p_final;
        r.v_mun = v_final;
    }
    r
}

fn trata_impacto(o: &mut Option<CbsIbs>, efetivo: &Option<CompraGov>, escolher: fn(&CompraGov) -> (&Decimal, &Decimal)) {
    if let (Some(o), Some(g)) = (o.as_mut(), efetivo) {
        let (p, v) = escolher(g);
        let (p, v) = (p.clone(), v.clone());
        let red = o.red.get_or_insert(Red { p_red: Decimal::zero(), p_efet: Decimal::zero() });
        if let Some(reg) = o.trib_regular.as_mut() {
            red.p_red = Decimal::zero();
            red.p_efet = Decimal::zero();
            o.devido = Some(Decimal::zero());
            reg.aliq_efet = p;
            reg.devido = v;
        } else {
            red.p_efet = p;
            o.devido = Some(v);
        }
    }
}

// ---------------------------------------------------------------- agrupamento por item

// Java: CalculoTributoService.java:calcular
fn calcular(c: &Ctx, item: &Item, tc: &Tc, uf_cd: i64, p_redutor: &Decimal) -> R<Tributos> {
    let d = c.d;
    let qtd = item.quantidade.clone().unwrap_or_else(Decimal::one);
    let un = item.unidade.clone().unwrap_or_default();
    let mut is_out = None;
    if let (Some(ti), Some(a)) = (&tc.is, &tc.aliq_is) {
        let mut x = calcular_is(c, item, ti, a)?;
        // memória do IS, logo após o cálculo
        let is = item.imposto_seletivo.as_ref();
        let s = |o: &Option<Decimal>| o.as_ref().map_or_else(String::new, |d| d.to_string());
        x.memoria = Some(memoria(
            c,
            ti,
            vec![
                ("base_calculo", x.vbc.to_string()),
                ("aliquota_ad_valorem", s(&x.p_is)),
                ("aliquota_ad_rem", s(&x.p_espec)),
                ("quantidade", is.and_then(|i| i.quantidade.as_ref()).map_or_else(String::new, |q| q.to_string())),
                ("unidade", is.and_then(|i| i.unidade.clone()).unwrap_or_default()),
            ],
        )?);
        is_out = Some(x);
    }
    let is_calc = is_out.as_ref().and_then(|i| i.v_is.clone()).unwrap_or_else(Decimal::zero);
    let trat_mem = if tc.tem_deson { tc.deson.as_ref().unwrap_or(&tc.cbs) } else { &tc.cbs };
    let um = |tributo: i64, uf: Option<i64>, mun: Option<i64>| -> R<Option<CbsIbs>> {
        let mut o = calcular_cbs_ibs(c, tributo, uf, mun, item, &tc.cbs, &is_calc, tc.tem_deson, p_redutor)?;
        if let Some(x) = o.as_mut() {
            x.memoria = Some(memoria_cbs(c, trat_mem, x, &qtd, &un)?);
        }
        Ok(o)
    };
    let mut cbs = um(2, None, None)?;
    let mut uf = um(3, Some(uf_cd), None)?;
    let mut mun = um(4, None, Some(c.municipio))?;

    let grupo = if cbs.is_none() && uf.is_none() && mun.is_none() {
        None
    } else {
        let p_transf = repo::transferencia_cbs(d, c.data)?;
        // consolida a compra governamental dos três tributos (todos ou nenhum)
        let tem = |o: &Option<CbsIbs>| o.as_ref().map_or(false, |x| x.compra_gov.is_some());
        let bruta = if tem(&cbs) && tem(&uf) && tem(&mun) {
            let (a, b, m) = (
                cbs.as_ref().and_then(|x| x.compra_gov.as_ref()),
                uf.as_ref().and_then(|x| x.compra_gov.as_ref()),
                mun.as_ref().and_then(|x| x.compra_gov.as_ref()),
            );
            match (a, b, m) {
                (Some(a), Some(b), Some(m)) => Some(CompraGov {
                    p_cbs: a.p_cbs.clone(),
                    v_cbs: a.v_cbs.clone(),
                    p_uf: b.p_uf.clone(),
                    v_uf: b.v_uf.clone(),
                    p_mun: m.p_mun.clone(),
                    v_mun: m.v_mun.clone(),
                }),
                _ => None,
            }
        } else if tem(&cbs) || tem(&uf) || tem(&mun) {
            return Err(Erro::sistema("Erro ao consolidar valores de compras governamentais. Algum dos tributos não calculou compra governamental."));
        } else {
            None
        };
        let efetivo = match (&bruta, c.tp_ente) {
            (Some(g), Some(t)) => Some(valores_efetivos(g, t, &p_transf, c.data)),
            _ => None,
        };
        trata_impacto(&mut cbs, &efetivo, |g| (&g.p_cbs, &g.v_cbs));
        trata_impacto(&mut uf, &efetivo, |g| (&g.p_uf, &g.v_uf));
        trata_impacto(&mut mun, &efetivo, |g| (&g.p_mun, &g.v_mun));

        let vbc = cbs.as_ref().or(uf.as_ref()).or(mun.as_ref()).map(|x| x.base.clone());
        let trib = |o: &Option<CbsIbs>| -> Option<Trib> {
            o.as_ref().map(|x| Trib { p: x.aliquota.clone().unwrap_or_else(Decimal::zero), dif: x.dif.clone(), red: x.red.clone(), v: x.devido.clone(), memoria: x.memoria.clone() })
        };
        let (g_uf, g_mun, g_cbs) = (trib(&uf), trib(&mun), trib(&cbs));
        let soma = |t: &Option<Trib>| -> R<Decimal> {
            match t {
                None => Ok(Decimal::zero()),
                Some(x) => x.v.clone().ok_or_else(Erro::npe),
            }
        };
        let v_ibs = soma(&g_uf)?.add(&soma(&g_mun)?);
        // Java: CalculoTributoService.java:getTributacaoRegular — a cadeia devolve null se um elo não tiver regular
        fn reg_de(o: &Option<CbsIbs>) -> Option<&TribReg> {
            o.as_ref().and_then(|x| x.trib_regular.as_ref())
        }
        let reg = match reg_de(&cbs) {
            Some(r) => {
                let mut a = TribRegAgr { cst: r.cst.clone(), c_class: r.c_class.clone(), uf: None, mun: None, cbs: Some((r.aliq_efet.clone(), r.devido.clone())) };
                match reg_de(&uf) {
                    Some(u) => {
                        a.uf = Some((u.aliq_efet.clone(), u.devido.clone()));
                        match reg_de(&mun) {
                            Some(m) => {
                                a.mun = Some((m.aliq_efet.clone(), m.devido.clone()));
                                Some(a)
                            }
                            None => None,
                        }
                    }
                    None => None,
                }
            }
            None => match reg_de(&uf) {
                Some(u) => {
                    let mut a = TribRegAgr { cst: u.cst.clone(), c_class: u.c_class.clone(), uf: Some((u.aliq_efet.clone(), u.devido.clone())), mun: None, cbs: None };
                    match reg_de(&mun) {
                        Some(m) => {
                            a.mun = Some((m.aliq_efet.clone(), m.devido.clone()));
                            Some(a)
                        }
                        None => None,
                    }
                }
                None => None,
            },
        };
        let mut gcg = bruta;
        if reg.is_some() {
            if let Some(g) = gcg.as_mut() {
                *g = CompraGov::zero();
            }
        }
        Some(Grupo { vbc, uf: g_uf, mun: g_mun, v_ibs, cbs: g_cbs, reg, compra_gov: gcg })
    };
    Ok(Tributos { is: is_out, cst: txt(&item.cst).to_string(), c_class: txt(&item.c_class_trib).to_string(), grupo })
}
