//! `POST /nfse/base-calculo` (`NfseService.calcularBaseCalculo`, doc seção 16).

use super::cod::*;
use super::entrada::{decimal, inteiro, raiz_invalida, Viol, R};
use super::{campos_invalidos, ler_corpo};
use crate::decimal::Decimal;
use crate::http::{Request, Response};
use crate::json::Json;

/// Um campo numérico do corpo: ausente (padrão ZERO), `null` explícito ou valor.
enum Campo {
    Ausente,
    Nulo,
    Valor(Decimal),
}

fn campo(j: &Json, nome: &str) -> R<Campo> {
    let v = match j.get(nome) {
        None => return Ok(Campo::Ausente),
        Some(v) => v,
    };
    Ok(match decimal(v)? {
        None => Campo::Nulo,
        Some(d) => Campo::Valor(d),
    })
}

fn viol(campo: &str, msg: &str, val: &'static str) -> Viol {
    Viol { campo: campo.to_string(), msg: msg.to_string(), val, recebido: None }
}

pub fn tratar(r: &Request) -> R<Response> {
    let j = ler_corpo(r, super::ASSINATURA_NFSE)?;
    if !matches!(j, Json::Obj(_)) {
        return Err(raiz_invalida("br.gov.serpro.rtc.api.model.input.nfse.NfseBaseCalculoInput", &j));
    }
    // `anoFatoGerador` é Integer: número ou texto, fração truncada.
    let ano = match j.get("anoFatoGerador") {
        Some(v) => inteiro(v, "java.lang.Integer")?,
        None => None,
    };
    let valor = campo(&j, "valorServico")?;
    let nomes = ["descontoIncondicional", "vCalcReeRepRes", "vCalcDedRedIBSCBS", "iss", "pis", "cofins"];
    let mut outros: Vec<Campo> = Vec::with_capacity(6);
    for n in nomes {
        outros.push(campo(&j, n)?);
    }
    let mut v: Vec<Viol> = Vec::new();
    match ano {
        None => v.push(viol("anoFatoGerador", "must not be null", "VAL-001")),
        Some(a) if a <= 0 => v.push(viol("anoFatoGerador", "must be greater than 0", "VAL-012")),
        _ => {}
    }
    match &valor {
        Campo::Valor(d) if d.signum() > 0 => {}
        Campo::Valor(_) => v.push(viol("valorServico", "must be greater than 0", "VAL-012")),
        _ => v.push(viol("valorServico", "must not be null", "VAL-001")),
    }
    for (i, n) in nomes.iter().enumerate() {
        if let Campo::Valor(d) = &outros[i] {
            if d.signum() < 0 {
                v.push(viol(n, "must be greater than or equal to 0", "VAL-013"));
            }
        }
    }
    if !v.is_empty() {
        return Err(campos_invalidos(&v));
    }
    let ano = ano.unwrap_or(0);
    let valor = match valor {
        Campo::Valor(d) => d,
        _ => Decimal::zero(),
    };
    // `null` explícito vira NPE (500 sem `detail`); ausente vale ZERO
    let mut vals: Vec<Option<Decimal>> = Vec::with_capacity(6);
    for c in outros {
        vals.push(match c {
            Campo::Ausente => Some(Decimal::zero()),
            Campo::Nulo => None,
            Campo::Valor(d) => Some(d),
        });
    }
    let campo_invalido = |m: String| Erro::novo(&REG024, m);
    if ano < 2026 {
        return Err(campo_invalido("O ano do fato gerador deve ser 2026 ou superior".to_string()));
    }
    // desc, reerepres, dedred, iss, pis, cofins
    let (pis, cofins, iss) = (&vals[4], &vals[5], &vals[3]);
    if pis.is_none() || cofins.is_none() || iss.is_none() {
        return Err(Erro::npe());
    }
    let diferente = |x: &Option<Decimal>| x.as_ref().map_or(false, |d| d.signum() != 0);
    if ano >= 2027 {
        let mut nomes_v: Vec<&str> = Vec::new();
        if diferente(cofins) {
            nomes_v.push("COFINS");
        }
        if diferente(pis) {
            nomes_v.push("PIS");
        }
        if !nomes_v.is_empty() {
            return Err(campo_invalido(["Os seguintes campos não podem ser informados a partir de 2027: ", &nomes_v.join(", ")].concat()));
        }
    }
    if ano >= 2033 && diferente(iss) {
        return Err(campo_invalido("Os seguintes campos não podem ser informados a partir de 2033: ISS".to_string()));
    }
    // `desc.add(reeRepRes).add(dedRed).add(pis).add(cofins).add(iss)`: o primeiro `null` define a mensagem do NPE
    let mut soma = match &vals[0] {
        Some(d) => d.clone(),
        None => return Err(Erro::sistema("Cannot invoke \"java.math.BigDecimal.add(java.math.BigDecimal)\" because the return value of \"br.gov.serpro.rtc.api.model.input.nfse.NfseBaseCalculoInput.getDescontoIncondicional()\" is null")),
    };
    for x in &vals[1..] {
        match x {
            Some(d) => soma = soma.add(d),
            None => return Err(Erro::sistema("Cannot read field \"intCompact\" because \"<parameter1>\" is null")),
        }
    }
    // Atalho: `1E+999999` menos zero vira um inteiro de um milhão de dígitos no Java (escala 0). O caminho geral
    // reescalaria um inteiro desse tamanho; sem nada a subtrair, o texto sai direto do valor.
    if soma.signum() == 0 && valor.scale() < 0 {
        let corpo = Json::obj().put("baseCalculo", Json::Num(valor.to_plain_string())).build();
        return Ok(super::Saida::novo(corpo, super::super::saida::Cache::Padrao).render());
    }
    let base = valor.subtract(&soma);
    if base.signum() < 0 {
        return Err(campo_invalido("Base de cálculo não pode ser negativa. Valores que não integram a base são maiores que o valor do serviço.".to_string()));
    }
    let corpo = Json::obj().put("baseCalculo", Json::dec(&base)).build();
    Ok(super::Saida::novo(corpo, super::super::saida::Cache::Padrao).render())
}
