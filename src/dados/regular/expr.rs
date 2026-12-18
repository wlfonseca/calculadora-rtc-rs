//! Avaliador das expressões de `TRATAMENTO_TRIBUTARIO`.
//!
//! NÃO é um interpretador de JEXL: só reconhece o conjunto fechado de expressões do banco (doc seções 3 e 15,
//! tabela `CONHECIDAS`). Qualquer outra expressão é erro explícito (CAL-008); nada cai num caminho silencioso.
//! A aritmética segue o `AvaliadorExpressaoAritmetica`: `Decimal` exato, `/` com DECIMAL128, resultado em
//! escala 8 HALF_EVEN, variável pura devolvida como está, literal numérico puro em escala 8 HALF_UP.

use super::cod::{Erro, CAL008};
use crate::decimal::{Decimal, RoundingMode, DECIMAL128_DIGITS};

/// As 21 expressões distintas existentes hoje no banco de referência (`SELECT DISTINCT` das 7 colunas
/// `TRTR_EXPRESSAO_*`, sem os vazios). Uma expressão fora desta lista é rejeitada.
pub const CONHECIDAS: [&str; 21] = [
    // alíquota
    "aliquota",
    "0",
    "aliquotaAdRemPrincipal",
    "(1-pBio)*aliquotaAdRemPrincipal+pBio*aliquotaAdRemSecundaria",
    // alíquota efetiva
    "aliquota*(1-percentualReducao)*(1-pRedutorCompraGov/100)",
    "aliquotaAdRemSecundaria",
    // base de cálculo
    "baseCalculoInformada-impostoSeletivoInformado+impostoSeletivoCalculado",
    "baseCalculoInformada",
    "baseCalculoInformada*0.5",
    "(baseCalculoInformada-impostoSeletivoInformado+impostoSeletivoCalculado)*(1-100/100)",
    "quantidade",
    // tributo calculado
    "baseCalculo*aliquotaEfetiva",
    "baseCalculo*aliquotaAdValorem+quantidade*aliquotaAdRem",
    "quantidade*aliquotaAdRemPrincipal",
    "(variacaoPontoPercentual/100)*quantidade*(pBio/(1-pBio))*aliquotaAdRemSecundaria",
    // tributo devido
    "tributoCalculado",
    "(pBio/(1-pBio))*quantidade*aliquotaAdRemSecundaria",
    "quantidade*aliquotaAdRemPrincipal*(1-percentualDiferimento)",
    "quantidade*aliquota",
    // percentual e valor de diferimento
    "1.00",
    "tributoCalculado*1.00",
];

/// Variáveis do mapa de uma avaliação (nome e valor; nulo já trocado por ZERO).
pub struct Vars(Vec<(&'static str, Decimal)>);

impl Vars {
    pub fn new() -> Vars {
        Vars(Vec::with_capacity(20))
    }

    /// `entry(VariavelExpressao, v)`: `null` vira ZERO.
    pub fn put(mut self, nome: &'static str, v: Option<&Decimal>) -> Vars {
        self.0.push((nome, v.cloned().unwrap_or_else(Decimal::zero)));
        self
    }

    fn get(&self, nome: &str) -> Option<&Decimal> {
        self.0.iter().find(|(n, _)| *n == nome).map(|(_, v)| v)
    }
}

fn falha(expr: &str) -> Erro {
    Erro::novo(&CAL008, ["Erro na avaliação de expressão aritmética (", expr, ")"].concat())
}

/// `evaluate(expressão, variáveis, 8)`.
pub fn avaliar(expr: &str, vars: &Vars) -> Result<Decimal, Erro> {
    let e = expr.trim();
    if let Some(v) = vars.get(e) {
        return Ok(v.clone()); // variável pura: valor como está, sem reescalar
    }
    if !CONHECIDAS.contains(&e) {
        return Err(falha(e));
    }
    if !e.is_empty() && e.bytes().all(|c| c.is_ascii_digit() || c == b'.') && e.matches('.').count() <= 1 && !e.starts_with('.') && !e.ends_with('.') {
        return match Decimal::parse(e) {
            Ok(d) => Ok(d.set_scale(8, RoundingMode::HalfUp)), // `new BigDecimal(e).setScale(8, HALF_UP)`
            Err(_) => Err(falha(e)),
        };
    }
    let mut p = Parser { s: e.as_bytes(), i: 0, vars, expr: e };
    let v = p.soma()?;
    if p.i != p.s.len() {
        return Err(falha(e));
    }
    Ok(v.set_scale(8, RoundingMode::HalfEven))
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
    vars: &'a Vars,
    expr: &'a str,
}

/// Arredondamento do `MathContext.DECIMAL128` da aritmética (34 dígitos, HALF_EVEN).
// A CONFIRMAR: o JEXL só arredonda produtos/somas acima de 34 dígitos; nenhuma entrada válida chega lá (doc seção 3).
fn mc(d: Decimal) -> Decimal {
    let p = d.precision();
    if p > DECIMAL128_DIGITS {
        let drop = (p - DECIMAL128_DIGITS) as i32;
        return d.set_scale(d.scale() - drop, RoundingMode::HalfEven);
    }
    d
}

impl Parser<'_> {
    fn pico(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn soma(&mut self) -> Result<Decimal, Erro> {
        let mut v = self.produto()?;
        while let Some(c) = self.pico() {
            if c != b'+' && c != b'-' {
                break;
            }
            self.i += 1;
            let r = self.produto()?;
            v = mc(if c == b'+' { v.add(&r) } else { v.subtract(&r) });
        }
        Ok(v)
    }

    fn produto(&mut self) -> Result<Decimal, Erro> {
        let mut v = self.atomo()?;
        while let Some(c) = self.pico() {
            if c != b'*' && c != b'/' {
                break;
            }
            self.i += 1;
            let r = self.atomo()?;
            v = if c == b'*' {
                mc(v.multiply(&r))
            } else {
                // `ArithmeticException("Division by zero")` vira erro da expressão
                v.divide(&r).map_err(|_| falha(self.expr))?
            };
        }
        Ok(v)
    }

    fn atomo(&mut self) -> Result<Decimal, Erro> {
        match self.pico() {
            Some(b'(') => {
                self.i += 1;
                let v = self.soma()?;
                if self.pico() != Some(b')') {
                    return Err(falha(self.expr));
                }
                self.i += 1;
                Ok(v)
            }
            Some(c) if c.is_ascii_digit() => {
                let ini = self.i;
                while matches!(self.pico(), Some(c) if c.is_ascii_digit() || c == b'.') {
                    self.i += 1;
                }
                Decimal::parse(&self.expr[ini..self.i]).map_err(|_| falha(self.expr))
            }
            Some(c) if c.is_ascii_alphabetic() => {
                let ini = self.i;
                while matches!(self.pico(), Some(c) if c.is_ascii_alphanumeric()) {
                    self.i += 1;
                }
                // modo estrito do JEXL: variável fora do mapa é erro
                match self.vars.get(&self.expr[ini..self.i]) {
                    Some(v) => Ok(v.clone()),
                    None => Err(falha(self.expr)),
                }
            }
            _ => Err(falha(self.expr)),
        }
    }
}
