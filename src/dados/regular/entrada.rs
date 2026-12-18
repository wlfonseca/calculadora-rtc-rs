//! Entrada do cálculo: leitura do JSON como o Jackson do serviço (campos em ordem de declaração, propriedades
//! desconhecidas ignoradas, números coagidos) e as validações de Bean Validation (mensagens em inglês do Hibernate).

use super::cod::{Erro, ILEGIVEL};
use crate::decimal::{Decimal, RoundingMode};
use crate::json::Json;

pub type R<T> = Result<T, Erro>;

/// Uma violação de Bean Validation.
pub struct Viol {
    /// Caminho do campo (`itens[0].cst`, `impostoSeletivo.quantidade`).
    pub campo: String,
    /// Mensagem do Hibernate Validator.
    pub msg: String,
    /// Código `VAL-xxx` da anotação.
    pub val: &'static str,
    /// `toString()` do valor rejeitado (`None` se nulo).
    pub recebido: Option<String>,
}

pub struct Op {
    pub id: Option<String>,
    pub versao: Option<String>,
    /// Data (`AAAA-MM-DD`) de `dhFatoGerador`.
    pub dh_fato_gerador: Option<String>,
    /// Data de `dataHoraEmissao` (deprecado).
    pub data_hora_emissao: Option<String>,
    pub municipio: Option<i64>,
    pub uf: Option<String>,
    pub tp_doc: Option<i64>,
    pub compra_gov: Option<CompraGovIn>,
    pub itens: Option<Vec<Item>>,
}

pub struct CompraGovIn {
    pub tp_ente: Option<i64>,
    pub tp_oper: Option<i64>,
}

#[derive(Clone)]
pub struct Item {
    /// Elemento `null` da lista `itens` (o Java só falha ao tocá-lo).
    pub nulo: bool,
    pub numero: Option<i64>,
    pub ncm: Option<String>,
    pub nbs: Option<String>,
    pub cst: Option<String>,
    pub c_class_trib: Option<String>,
    pub base_calculo: Option<Decimal>,
    pub quantidade: Option<Decimal>,
    pub unidade: Option<String>,
    pub imposto_seletivo: Option<ImpSel>,
    pub trib_regular: Option<TribRegIn>,
    pub componentes: Option<Componentes>,
    pub aliquotas: Option<Aliquotas>,
}

#[derive(Clone)]
pub struct ImpSel {
    pub cst: Option<String>,
    pub c_class_trib: Option<String>,
    pub base_calculo: Option<Decimal>,
    pub quantidade: Option<Decimal>,
    pub unidade: Option<String>,
    pub imposto_informado: Option<Decimal>,
}

impl ImpSel {
    /// `getValorImpostoSeletivoInformado`: `impostoInformado` ou ZERO.
    pub fn informado(&self) -> Decimal {
        self.imposto_informado.clone().unwrap_or_else(Decimal::zero)
    }
}

#[derive(Clone)]
pub struct TribRegIn {
    pub cst: Option<String>,
    pub c_class_trib: Option<String>,
}

/// `gComponentesBC`: vProd, vFrete, vSeg, vOutro, vII, vIS, vDesc, vPIS, vCOFINS, vICMS, vICMSUFDest, vFCP,
/// vFCPUFDest, vICMSMono, vISSQN (nessa ordem).
#[derive(Clone)]
pub struct Componentes {
    pub v: [Option<Decimal>; 15],
}

pub const NOMES_COMPONENTES: [&str; 15] = [
    "vProd", "vFrete", "vSeg", "vOutro", "vII", "vIS", "vDesc", "vPIS", "vCOFINS", "vICMS", "vICMSUFDest", "vFCP",
    "vFCPUFDest", "vICMSMono", "vISSQN",
];

impl Componentes {
    /// `possuiComponentes()`: algum componente não nulo.
    pub fn possui(&self) -> bool {
        self.v.iter().any(|x| x.is_some())
    }
}

#[derive(Clone)]
pub struct Aliquotas {
    pub cbs: Option<Decimal>,
    pub ibs_estadual: Option<Decimal>,
    pub ibs_municipal: Option<Decimal>,
    pub imposto_seletivo: Option<AliqIs>,
}

#[derive(Clone)]
pub struct AliqIs {
    pub ad_valorem: Option<Decimal>,
    pub ad_rem: Option<Decimal>,
}

// ---------------------------------------------------------------- leitura (Jackson)

pub(in crate::dados) fn parse_err(msg: &str) -> Erro {
    Erro::novo(&ILEGIVEL, ["JSON parse error: ", msg].concat())
}

fn token(j: &Json) -> &'static str {
    match j {
        Json::Null => "VALUE_NULL",
        Json::Bool(true) => "VALUE_TRUE",
        Json::Bool(false) => "VALUE_FALSE",
        Json::Num(_) => "VALUE_NUMBER_INT",
        Json::Str(_) => "VALUE_STRING",
        Json::Arr(_) => "START_ARRAY",
        Json::Obj(_) => "START_OBJECT",
    }
}

/// Corpo cuja raiz não é objeto: mensagem do Jackson para o tipo de destino.
pub(in crate::dados) fn raiz_invalida(tipo: &str, j: &Json) -> Erro {
    let ctor = |arg: &str, valor: &str| {
        parse_err(&["Cannot construct instance of `", tipo, "` (although at least one Creator exists): no ", arg, "-argument constructor/factory method to deserialize from ", valor].concat())
    };
    match j {
        Json::Num(s) if s.bytes().all(|c| c.is_ascii_digit() || c == b'-') => ctor("int/Int", &["Number value (", s, ")"].concat()),
        Json::Num(s) => ctor("double/Double", &["Number value (", s, ")"].concat()),
        Json::Str(s) => ctor("String", &["String value ('", s, "')"].concat()),
        Json::Bool(b) => ctor("boolean/Boolean", &["boolean value (", if *b { "true" } else { "false" }, ")"].concat()),
        _ => nao_desserializa(tipo, j),
    }
}

pub(in crate::dados) fn nao_desserializa(tipo: &str, j: &Json) -> Erro {
    let q = match j {
        Json::Obj(_) => "Object value",
        Json::Arr(_) => "Array value",
        Json::Num(_) => "Number value",
        Json::Bool(_) => "Boolean value",
        _ => "String value",
    };
    parse_err(&["Cannot deserialize value of type `", tipo, "` from ", q, " (token `JsonToken.", token(j), "`)"].concat())
}

pub(in crate::dados) fn texto(j: &Json) -> R<Option<String>> {
    match j {
        Json::Null => Ok(None),
        Json::Str(s) => Ok(Some(s.clone())),
        Json::Num(s) => Ok(Some(s.clone())),
        Json::Bool(b) => Ok(Some(if *b { "true" } else { "false" }.to_string())),
        _ => Err(nao_desserializa("java.lang.String", j)),
    }
}

/// `Long`/`Integer`: número (fração truncada) ou texto de inteiro.
pub(in crate::dados) fn inteiro(j: &Json, tipo: &str) -> R<Option<i64>> {
    let t = match j {
        Json::Null => return Ok(None),
        Json::Num(s) => s.as_str(),
        Json::Str(s) => {
            let b = s.strip_prefix('-').or_else(|| s.strip_prefix('+')).unwrap_or(s);
            if b.is_empty() || !b.bytes().all(|c| c.is_ascii_digit()) {
                return Err(parse_err(
                    &["Cannot deserialize value of type `", tipo, "` from String \"", s, "\": not a valid `", tipo, "` value"].concat(),
                ));
            }
            s.as_str()
        }
        _ => return Err(nao_desserializa(tipo, j)),
    };
    let d = match Decimal::parse(t) {
        Ok(d) => d,
        Err(_) => return Err(nao_desserializa(tipo, j)),
    };
    let (min, max, nome) = if tipo == "java.lang.Long" { (i64::MIN, i64::MAX, "long") } else { (i32::MIN as i64, i32::MAX as i64, "int") };
    let n = d.set_scale(0, RoundingMode::Down).to_plain_string().parse::<i64>().ok().filter(|n| (min..=max).contains(n));
    match n {
        Some(n) => Ok(Some(n)),
        None => Err(parse_err(&["Numeric value (", t, ") out of range of ", nome, " (", &min.to_string(), " - ", &max.to_string(), ")"].concat())),
    }
}

pub(super) fn decimal(j: &Json) -> R<Option<Decimal>> {
    match j {
        Json::Null => Ok(None),
        Json::Num(s) => match Decimal::parse(s) {
            Ok(d) => Ok(Some(d)),
            Err(_) => Err(nao_desserializa("java.math.BigDecimal", j)),
        },
        Json::Str(s) => match Decimal::parse(s) {
            Ok(d) => Ok(Some(d)),
            Err(_) => Err(parse_err(
                &["Cannot deserialize value of type `java.math.BigDecimal` from String \"", s, "\": not a valid representation"].concat(),
            )),
        },
        _ => Err(nao_desserializa("java.math.BigDecimal", j)),
    }
}

/// `OffsetDateTime` pelo deserializador do projeto: devolve a parte de data (`toLocalDate()`).
fn data_hora(nome: &str, j: &Json) -> R<Option<String>> {
    let s = match j {
        Json::Null => return Ok(None),
        Json::Str(s) | Json::Num(s) => s.as_str(),
        _ => return Err(nao_desserializa("java.time.OffsetDateTime", j)),
    };
    if matches!(j, Json::Str(_)) && offset_valido(s) {
        return Ok(Some(s[..10].to_string()));
    }
    Err(parse_err(
        &[
            "Campo '", nome, "' [", s, "] inválido. Formato esperado: 'yyyy-MM-dd'T'HH:mm:ssXXX'. Exemplo de valor: '2026-01-05T13:45:00-03:00 ou 2026-05-22T10:57:23Z'",
        ]
        .concat(),
    ))
}

/// `\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}([+-]\d{2}:\d{2}|Z)` com data, hora e deslocamento plausíveis.
fn offset_valido(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 20 || !s.is_char_boundary(19) || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return false;
    }
    let n = |i: usize, j: usize| -> Option<u32> {
        if b[i..j].iter().all(|c| c.is_ascii_digit()) {
            Some(b[i..j].iter().fold(0, |a, c| a * 10 + (c - b'0') as u32))
        } else {
            None
        }
    };
    if !super::super::param::data_valida(&s[..10]) {
        return false;
    }
    match (n(11, 13), n(14, 16), n(17, 19)) {
        (Some(h), Some(m), Some(sg)) if h < 24 && m < 60 && sg < 60 => {}
        _ => return false,
    }
    let z = &b[19..];
    if z == b"Z" {
        return true;
    }
    if z.len() == 6 && (z[0] == b'+' || z[0] == b'-') && z[3] == b':' {
        return matches!((n(20, 22), n(23, 25)), (Some(h), Some(m)) if h <= 18 && m < 60);
    }
    false
}

pub(in crate::dados) fn objeto<'a>(j: &'a Json, tipo: &str) -> R<Option<&'a Json>> {
    match j {
        Json::Null => Ok(None),
        Json::Obj(_) => Ok(Some(j)),
        _ => Err(nao_desserializa(tipo, j)),
    }
}

pub(in crate::dados) fn campo<'a>(o: &'a Json, nome: &str) -> &'a Json {
    // Jackson: em chave repetida vale a última.
    match o {
        Json::Obj(v) => v.iter().rev().find(|(k, _)| k == nome).map(|(_, x)| x).unwrap_or(&Json::Null),
        _ => &Json::Null,
    }
}

fn enum_int(j: &Json, tipo: &str, aceitos: &str, maximo: i64) -> R<Option<i64>> {
    let (txt, v) = match j {
        Json::Null => return Ok(None),
        Json::Num(s) => (s.clone(), s.parse::<i64>().ok()),
        Json::Str(s) => (s.clone(), s.parse::<i64>().ok()),
        _ => return Err(nao_desserializa(tipo, j)),
    };
    match v {
        Some(n) if (1..=maximo).contains(&n) => Ok(Some(n)),
        _ => Err(parse_err(
            &["Cannot deserialize value of type `", tipo, "` from String \"", &txt, "\": not one of the values accepted for Enum class: [", aceitos, "]"].concat(),
        )),
    }
}

impl Op {
    pub fn de_json(j: &Json) -> R<Op> {
        if !matches!(j, Json::Obj(_)) {
            return Err(raiz_invalida("br.gov.serpro.rtc.api.model.input.OperacaoInput", j));
        }
        let compra_gov = match objeto(campo(j, "gCompraGov"), "br.gov.serpro.rtc.api.model.input.CompraGovernamentalInput")? {
            None => None,
            Some(o) => Some(CompraGovIn {
                tp_ente: enum_int(
                    campo(o, "tpEnteGov"),
                    "br.gov.serpro.rtc.api.model.input.calculadora.enumeration.TipoEnteGovernamental",
                    "1, 2, 3, 4, 5, 6",
                    6,
                )?,
                tp_oper: enum_int(
                    campo(o, "tpOperGov"),
                    "br.gov.serpro.rtc.api.model.input.calculadora.enumeration.TipoOperacaoGovernamental",
                    "1, 2, 3, 4, 5",
                    5,
                )?,
            }),
        };
        let itens = match campo(j, "itens") {
            Json::Null => None,
            Json::Arr(a) => {
                let mut v = Vec::with_capacity(a.len());
                for x in a {
                    v.push(if matches!(x, Json::Null) { Item::nulo() } else { Item::de_json(x)? });
                }
                Some(v)
            }
            x => return Err(nao_desserializa("java.util.ArrayList<br.gov.serpro.rtc.api.model.input.ItemOperacaoInput>", x)),
        };
        Ok(Op {
            id: texto(campo(j, "id"))?,
            versao: texto(campo(j, "versao"))?,
            dh_fato_gerador: data_hora("dhFatoGerador", campo(j, "dhFatoGerador"))?,
            data_hora_emissao: data_hora("dataHoraEmissao", campo(j, "dataHoraEmissao"))?,
            municipio: inteiro(campo(j, "municipio"), "java.lang.Long")?,
            uf: texto(campo(j, "uf"))?,
            tp_doc: inteiro(campo(j, "tpDoc"), "java.lang.Integer")?,
            compra_gov,
            itens,
        })
    }

    /// `getFatoGeradorAplicavel`: data de `dhFatoGerador`, senão de `dataHoraEmissao`.
    pub fn fato_gerador(&self) -> Option<&str> {
        self.dh_fato_gerador.as_deref().or(self.data_hora_emissao.as_deref())
    }

    pub fn tp_ente(&self) -> Option<i64> {
        self.compra_gov.as_ref().and_then(|c| c.tp_ente)
    }
}

impl Item {
    fn nulo() -> Item {
        Item {
            nulo: true,
            numero: None,
            ncm: None,
            nbs: None,
            cst: None,
            c_class_trib: None,
            base_calculo: None,
            quantidade: None,
            unidade: None,
            imposto_seletivo: None,
            trib_regular: None,
            componentes: None,
            aliquotas: None,
        }
    }

    fn de_json(j: &Json) -> R<Item> {
        if !matches!(j, Json::Obj(_)) {
            return Err(nao_desserializa("br.gov.serpro.rtc.api.model.input.ItemOperacaoInput", j));
        }
        let imposto_seletivo = match objeto(campo(j, "impostoSeletivo"), "br.gov.serpro.rtc.api.model.input.ImpostoSeletivoInput")? {
            None => None,
            Some(o) => Some(ImpSel {
                cst: texto(campo(o, "cst"))?,
                c_class_trib: texto(campo(o, "cClassTrib"))?,
                base_calculo: decimal(campo(o, "baseCalculo"))?,
                quantidade: decimal(campo(o, "quantidade"))?,
                unidade: texto(campo(o, "unidade"))?,
                imposto_informado: decimal(campo(o, "impostoInformado"))?,
            }),
        };
        let trib_regular = match objeto(campo(j, "tributacaoRegular"), "br.gov.serpro.rtc.api.model.input.TributacaoRegularInput")? {
            None => None,
            Some(o) => Some(TribRegIn { cst: texto(campo(o, "cst"))?, c_class_trib: texto(campo(o, "cClassTrib"))? }),
        };
        let componentes = match objeto(campo(j, "gComponentesBC"), "br.gov.serpro.rtc.api.model.input.basecalculo.ComponentesBaseCalculoInput")? {
            None => None,
            Some(o) => {
                let mut v: [Option<Decimal>; 15] = Default::default();
                for (i, n) in NOMES_COMPONENTES.iter().enumerate() {
                    v[i] = decimal(campo(o, n))?;
                }
                Some(Componentes { v })
            }
        };
        let aliquotas = match objeto(campo(j, "aliquotasNominais"), "br.gov.serpro.rtc.api.model.input.AliquotasNominaisInput")? {
            None => None,
            Some(o) => {
                let is = match objeto(campo(o, "impostoSeletivo"), "br.gov.serpro.rtc.api.model.input.AliquotasNominaisImpostoSeletivo")? {
                    None => None,
                    Some(x) => Some(AliqIs { ad_valorem: decimal(campo(x, "adValorem"))?, ad_rem: decimal(campo(x, "adRem"))? }),
                };
                Some(Aliquotas {
                    cbs: decimal(campo(o, "cbs"))?,
                    ibs_estadual: decimal(campo(o, "ibsEstadual"))?,
                    ibs_municipal: decimal(campo(o, "ibsMunicipal"))?,
                    imposto_seletivo: is,
                })
            }
        };
        Ok(Item {
            nulo: false,
            numero: inteiro(campo(j, "numero"), "java.lang.Integer")?,
            ncm: texto(campo(j, "ncm"))?,
            nbs: texto(campo(j, "nbs"))?,
            cst: texto(campo(j, "cst"))?,
            c_class_trib: texto(campo(j, "cClassTrib"))?,
            base_calculo: decimal(campo(j, "baseCalculo"))?,
            quantidade: decimal(campo(j, "quantidade"))?,
            unidade: texto(campo(j, "unidade"))?,
            imposto_seletivo,
            trib_regular,
            componentes,
            aliquotas,
        })
    }

    /// `numero` ou, sem ele, índice + 1.
    pub fn nobj(&self, indice: usize) -> i64 {
        self.numero.unwrap_or(indice as i64 + 1)
    }
}

// ---------------------------------------------------------------- Bean Validation

const NN: &str = "must not be null";
const GE0: &str = "must be greater than or equal to 0";

struct Acum<'a> {
    pre: &'a str,
    v: Vec<Viol>,
}

impl Acum<'_> {
    fn add(&mut self, campo: &str, msg: &str, val: &'static str, recebido: Option<String>) {
        self.v.push(Viol { campo: [self.pre, campo].concat(), msg: msg.to_string(), val, recebido });
    }

    fn nao_nulo(&mut self, campo: &str, presente: bool) -> bool {
        if !presente {
            self.add(campo, NN, "VAL-001", None);
        }
        presente
    }

    /// `@Pattern(\d+)` e `@Size(n, n)`.
    fn cod_digitos(&mut self, campo: &str, v: &Option<String>, n: usize) {
        if !self.nao_nulo(campo, v.is_some()) {
            return;
        }
        let s = v.as_deref().unwrap_or("");
        if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
            self.add(campo, "Informar somente dígitos", "VAL-009", Some(s.to_string()));
        }
        if s.chars().count() != n {
            self.add(campo, &["size must be between ", &n.to_string(), " and ", &n.to_string()].concat(), "VAL-004", Some(s.to_string()));
        }
    }

    /// `@PositiveOrZero` (se `nao_neg`) e `@Digits(inteiros, fração)`.
    fn valor(&mut self, campo: &str, v: &Option<Decimal>, nao_neg: bool, dig: Option<(u32, i32)>) {
        let d = match v {
            Some(d) => d,
            None => return,
        };
        if nao_neg && d.signum() < 0 {
            self.add(campo, GE0, "VAL-013", Some(d.to_string()));
        }
        if let Some((int, frac)) = dig {
            let parte_int = d.precision() as i64 - d.scale() as i64;
            let parte_frac = d.scale().max(0);
            if parte_int > int as i64 || parte_frac > frac {
                let m = ["numeric value out of bounds (<", &int.to_string(), " digits>.<", &frac.to_string(), " digits> expected)"].concat();
                self.add(campo, &m, "VAL-010", Some(d.to_string()));
            }
        }
    }

    fn aliquota(&mut self, campo: &str, v: &Option<Decimal>) {
        self.valor(campo, v, true, Some((3, 4)));
        if let Some(d) = v {
            if d.compare_to(&Decimal::new(10000, 2)) == std::cmp::Ordering::Greater {
                self.add(campo, "must be less than or equal to 100.00", "VAL-008", Some(d.to_string()));
            }
        }
    }

    fn faixa(&mut self, campo: &str, v: Option<i64>, min: i64, max: i64) {
        if let Some(n) = v {
            if n < min {
                self.add(campo, &["must be greater than or equal to ", &min.to_string()].concat(), "VAL-005", Some(n.to_string()));
            }
            if n > max {
                self.add(campo, &["must be less than or equal to ", &max.to_string()].concat(), "VAL-006", Some(n.to_string()));
            }
        }
    }
}

impl Op {
    /// Violações dos campos globais (tudo menos o conteúdo dos itens), na ordem de declaração.
    pub fn validar_globais(&self) -> Vec<Viol> {
        let mut a = Acum { pre: "", v: Vec::new() };
        a.nao_nulo("id", self.id.is_some());
        a.nao_nulo("versao", self.versao.is_some());
        if a.nao_nulo("municipio", self.municipio.is_some()) {
            a.faixa("municipio", self.municipio, 0, 9_999_999);
        }
        if let Some(u) = &self.uf {
            if u.chars().count() != 2 {
                a.add("uf", "size must be between 2 and 2", "VAL-004", Some(u.clone()));
            }
        }
        a.faixa("tpDoc", self.tp_doc, 1, 999);
        if let Some(c) = &self.compra_gov {
            a.nao_nulo("gCompraGov.tpEnteGov", c.tp_ente.is_some());
        }
        if self.itens.as_ref().map_or(true, |i| i.is_empty()) {
            a.add("itens", "must not be empty", "VAL-003", self.itens.as_ref().map(|_| "[]".to_string()));
        }
        a.v
    }
}

impl Item {
    /// Violações do item; `pre` é o prefixo do caminho (`itens[0].` ou vazio).
    pub fn validar(&self, pre: &str) -> Vec<Viol> {
        if self.nulo {
            return Vec::new();
        }
        let mut a = Acum { pre, v: Vec::new() };
        if a.nao_nulo("numero", self.numero.is_some()) {
            a.faixa("numero", self.numero, 1, 9_999_999);
        }
        a.cod_digitos("cst", &self.cst, 3);
        a.cod_digitos("cClassTrib", &self.c_class_trib, 6);
        a.valor("baseCalculo", &self.base_calculo, true, Some((13, 2)));
        a.valor("quantidade", &self.quantidade, false, Some((11, 4)));
        if let Some(i) = &self.imposto_seletivo {
            a.cod_digitos("impostoSeletivo.cst", &i.cst, 3);
            a.cod_digitos("impostoSeletivo.cClassTrib", &i.c_class_trib, 6);
            if a.nao_nulo("impostoSeletivo.baseCalculo", i.base_calculo.is_some()) {
                a.valor("impostoSeletivo.baseCalculo", &i.base_calculo, true, Some((13, 2)));
            }
            a.valor("impostoSeletivo.quantidade", &i.quantidade, true, Some((11, 4)));
            a.valor("impostoSeletivo.impostoInformado", &i.imposto_informado, true, Some((13, 2)));
        }
        if let Some(t) = &self.trib_regular {
            a.cod_digitos("tributacaoRegular.cst", &t.cst, 3);
            a.cod_digitos("tributacaoRegular.cClassTrib", &t.c_class_trib, 6);
        }
        if let Some(c) = &self.componentes {
            for (i, n) in NOMES_COMPONENTES.iter().enumerate() {
                a.valor(&["gComponentesBC.", n].concat(), &c.v[i], true, None);
            }
        }
        if let Some(l) = &self.aliquotas {
            a.aliquota("aliquotasNominais.cbs", &l.cbs);
            a.aliquota("aliquotasNominais.ibsEstadual", &l.ibs_estadual);
            a.aliquota("aliquotasNominais.ibsMunicipal", &l.ibs_municipal);
            if let Some(s) = &l.imposto_seletivo {
                a.aliquota("aliquotasNominais.impostoSeletivo.adValorem", &s.ad_valorem);
                if let Some(d) = &s.ad_rem {
                    if d.signum() < 0 {
                        a.add("aliquotasNominais.impostoSeletivo.adRem", "must be greater than or equal to 0.00", "VAL-007", Some(d.to_string()));
                    }
                }
            }
        }
        a.v
    }
}
