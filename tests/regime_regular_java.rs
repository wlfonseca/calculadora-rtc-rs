//! Testes de unidade a partir das asserções dos testes Java (`src/test/java/.../testesintegracao`): as entradas
//! `resources/entradas/...` que não têm rota HTTP no corpus (chamam o service direto). Os valores esperados vêm
//! literalmente das asserções `isEqualByComparingTo(..., "valor")` do Java; asserções que comparam com valores
//! calculados dentro do próprio teste ficam fora (contadas em `puladas`) e as entradas sem asserção literal em
//! `PENDENTES_JAVA`. Também confere a regressão `Teste_Varios_Itens` contra o gabarito (sem `memoriaCalculo`).
//!
//! Precisa do banco: `RTC_DB=/caminho/calculadora-pro-V0059.db` (com `RTC_EXIGIR_DB=1` a ausência falha).

use calculadora_rtc_rs::dados::{router, Dados, Db};
use calculadora_rtc_rs::decimal::Decimal;
use calculadora_rtc_rs::http::{Method, Request};
use calculadora_rtc_rs::json::{parse, Json};
use std::fs;
use std::path::Path;

/// (teste Java, entrada, [(caminho em objetos[0], valor esperado)], asserções puladas por usarem valores calculados no teste)
const CASOS: &[(&str, &str, &[(&str, &str)], usize)] = &[
    ("Teste_000001_1", "entradas/calculoscorretos/Teste_000001_1.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.90"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "1.80"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.10"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0.20"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 0),
    ("Teste_000001_2", "entradas/calculoscorretos/Teste_000001_2.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "247.30"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "8.40"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "20.77"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0.12"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0.12"), ("tribCalc.IS.vBCIS", "200.00"), ("tribCalc.IS.pIS", "13.00"), ("tribCalc.IS.pISEspec", "21.30"), ("tribCalc.IS.vIS", "47.30")], 0),
    ("Teste_000001_3", "entradas/calculoscorretos/Teste_000001_3.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 6),
    ("Teste_000001_4", "entradas/calculoscorretos/Teste_000001_4.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "247.30"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0"), ("tribCalc.IS.vBCIS", "200.00"), ("tribCalc.IS.pIS", "13.00"), ("tribCalc.IS.pISEspec", "21.30"), ("tribCalc.IS.vIS", "47.30")], 6),
    ("Teste_000001_5", "entradas/calculoscorretos/Teste_000001_5.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "8.40"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "16.80"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0.10"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0.10")], 0),
    ("Teste_000001_6", "entradas/calculoscorretos/Teste_000001_6.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "210.54"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "8.40"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "17.69"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0.11"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0.11"), ("tribCalc.IS.vBCIS", "200.00"), ("tribCalc.IS.pIS", "5.27"), ("tribCalc.IS.vIS", "10.54")], 0),
    ("Teste_000001_7", "entradas/calculoscorretos/Teste_000001_7.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 6),
    ("Teste_000001_8", "entradas/calculoscorretos/Teste_000001_8.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "210.54"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0"), ("tribCalc.IS.vBCIS", "200.00"), ("tribCalc.IS.pIS", "5.27"), ("tribCalc.IS.vIS", "10.54")], 6),
    ("Teste_011002_1", "entradas/calculoscorretos/Teste_011002_1.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.90"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0.72"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.10"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0.08"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 2),
    ("Teste_200002_1", "entradas/calculoscorretos/Teste_200002_1.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.90"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.10"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 0),
    ("Teste_200002_2", "entradas/calculoscorretos/Teste_200002_2.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "247.30"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "8.40"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0"), ("tribCalc.IS.vBCIS", "200.00"), ("tribCalc.IS.pIS", "13.00"), ("tribCalc.IS.pISEspec", "21.30"), ("tribCalc.IS.vIS", "47.30")], 0),
    ("Teste_200002_3", "entradas/calculoscorretos/Teste_200002_3.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 6),
    ("Teste_200002_4", "entradas/calculoscorretos/Teste_200002_4.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "247.30"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0"), ("tribCalc.IS.vBCIS", "200.00"), ("tribCalc.IS.pIS", "13.00"), ("tribCalc.IS.pISEspec", "21.30"), ("tribCalc.IS.vIS", "47.30")], 6),
    ("Teste_200032_1", "entradas/calculoscorretos/Teste_200032_1.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.90"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0.72"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.10"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0.08"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 2),
    ("Teste_200032_2", "entradas/calculoscorretos/Teste_200032_2.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "247.30"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "8.40"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "8.31"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.05"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0.05"), ("tribCalc.IS.vBCIS", "200"), ("tribCalc.IS.pIS", "13.00"), ("tribCalc.IS.pISEspec", "21.30"), ("tribCalc.IS.vIS", "47.30")], 2),
    ("Teste_200032_3", "entradas/calculoscorretos/Teste_200032_3.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 6),
    ("Teste_200032_4", "entradas/calculoscorretos/Teste_200032_4.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "247.30"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0.00"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0"), ("tribCalc.IS.vBCIS", "200.00"), ("tribCalc.IS.pIS", "13.00"), ("tribCalc.IS.pISEspec", "21.30"), ("tribCalc.IS.vIS", "47.30")], 6),
    ("Teste_510002_1", "entradas/calculoscorretos/Teste_510002_1.json", &[("tribCalc.IBSCBS.gIBSCBS.vBC", "200.00"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.pCBS", "0.9"), ("tribCalc.IBSCBS.gIBSCBS.gCBS.vCBS", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.pIBSUF", "0.10"), ("tribCalc.IBSCBS.gIBSCBS.gIBSUF.vIBSUF", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.pIBSMun", "0"), ("tribCalc.IBSCBS.gIBSCBS.gIBSMun.vIBSMun", "0")], 2),
];

/// Testes Java sem asserção literal extraível (pendentes de transcrição manual).
const PENDENTES_JAVA: &[(&str, &str)] = &[
    ("Teste_000001_9", "vários arquivos/métodos"),
    ("Teste_000001_EquivalenciaAliquotasNominais", "vários arquivos/métodos"),
    ("Teste_620001_1", "asserções só com valores calculados no próprio teste"),
];

/// Asserções dos testes de total (`Teste_totais_1`), transcritas do Java.
const TOTAIS: &[(&str, &str)] = &[
    ("total.tribCalc.ISTot.vIS", "47.30"),
    ("total.tribCalc.IBSCBSTot.vBCIBSCBS", "647.30"),
    ("total.tribCalc.IBSCBSTot.gCBS.vDevTrib", "0.00"),
    ("total.tribCalc.IBSCBSTot.gCBS.vDif", "6.72"),
    ("total.tribCalc.IBSCBSTot.gCBS.vCBS", "37.57"),
    ("total.tribCalc.IBSCBSTot.gCBS.vCredPres", "0.00"),
    ("total.tribCalc.IBSCBSTot.gCBS.vCredPresCondSus", "0.00"),
    ("total.tribCalc.IBSCBSTot.gIBS.gIBSUF.vDif", "0.04"),
    ("total.tribCalc.IBSCBSTot.gIBS.gIBSUF.vDevTrib", "0.00"),
    ("total.tribCalc.IBSCBSTot.gIBS.gIBSUF.vIBSUF", "0.22"),
    ("total.tribCalc.IBSCBSTot.gIBS.gIBSMun.vDif", "0.04"),
    ("total.tribCalc.IBSCBSTot.gIBS.gIBSMun.vDevTrib", "0.00"),
    ("total.tribCalc.IBSCBSTot.gIBS.gIBSMun.vIBSMun", "0.22"),
    ("total.tribCalc.IBSCBSTot.gIBS.vIBS", "0.44"),
    ("total.tribCalc.IBSCBSTot.gIBS.vCredPres", "0.00"),
    ("total.tribCalc.IBSCBSTot.gIBS.vCredPresCondSus", "0.00"),
    ("total.tribCalc.IBSCBSTot.gMono.vCBSMono", "14.70"),
    ("total.tribCalc.IBSCBSTot.gMono.vIBSMono", "14.71"),
    ("total.tribCalc.IBSCBSTot.gMono.vCBSMonoRet", "0.00"),
    ("total.tribCalc.IBSCBSTot.gMono.vIBSMonoRet", "0.00"),
    ("total.tribCalc.IBSCBSTot.gMono.vCBSMonoReten", "0.00"),
    ("total.tribCalc.IBSCBSTot.gMono.vIBSMonoReten", "0.00"),
];

fn dados() -> Option<Dados> {
    match std::env::var("RTC_DB") {
        Ok(p) if !p.is_empty() && Path::new(&p).exists() => {
            let imm = std::env::var("RTC_IMMUTABLE").map(|v| v == "1").unwrap_or(false);
            Some(Dados::novo(Db::novo(&p, imm)))
        }
        _ => {
            eprintln!("\n# AVISO: testes das asserções Java NÃO executados (defina RTC_DB=<caminho>/calculadora-pro-V0059.db)\n");
            if std::env::var("RTC_EXIGIR_DB").map(|v| v == "1").unwrap_or(false) {
                panic!("RTC_EXIGIR_DB=1 e RTC_DB ausente");
            }
            None
        }
    }
}

/// `None` quando o banco de referência V0059 não tem a classificação usada pelo teste Java (o Java testa com outro
/// banco): fica registrado como pendência e não como falha.
fn chamar(d: &Dados, arquivo: &str) -> Option<Json> {
    let corpo = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/java").join(arquivo)).unwrap();
    let mut req = Request::new(Method::Post, "/api/calculadora/regime-geral")
        .unwrap()
        .with_header("host", "rtc-regular")
        .with_header("content-type", "application/json")
        .with_body(corpo);
    let r = router().dispatch(d, &mut req);
    let txt = String::from_utf8_lossy(&r.body).to_string();
    if r.status == 404 && txt.contains("classificacao-tributaria-nao-encontrada") {
        eprintln!("PENDENTE (banco V0059 sem a classificação): {}: {}", arquivo, txt);
        return None;
    }
    assert_eq!(r.status, 200, "{}: {}", arquivo, txt);
    Some(parse(&txt).unwrap())
}

fn caminho<'a>(j: &'a Json, p: &str) -> Option<&'a Json> {
    let mut atual = j;
    for parte in p.split('.') {
        atual = atual.get(parte)?;
    }
    Some(atual)
}

fn num(j: &Json) -> Decimal {
    Decimal::parse(j.as_str().expect("valor numérico como texto")).unwrap()
}

#[test]
fn asercoes_dos_testes_java() {
    let d = match dados() {
        Some(d) => d,
        None => return,
    };
    let mut erros = Vec::new();
    let mut puladas = 0;
    for (nome, arquivo, esperados, sk) in CASOS {
        puladas += sk;
        let saida = match chamar(&d, arquivo) {
            Some(s) => s,
            None => continue,
        };
        let obj = &saida.get("objetos").unwrap().as_arr().unwrap()[0];
        for (p, v) in *esperados {
            let esp = Decimal::parse(v).unwrap();
            match caminho(obj, p) {
                Some(o) if num(o).compare_to(&esp) == std::cmp::Ordering::Equal => {}
                outro => erros.push(format!("{} {}: esperado {}, obtido {:?}", nome, p, v, outro.map(|o| o.as_str().map(|s| s.to_string())))),
            }
        }
    }
    eprintln!("{} entradas Java conferidas; {} asserções puladas (valor calculado no teste); pendentes: {:?}", CASOS.len(), puladas, PENDENTES_JAVA);
    assert!(erros.is_empty(), "divergências das asserções Java:\n{}", erros.join("\n"));
}

#[test]
fn totais_1_do_java() {
    let d = match dados() {
        Some(d) => d,
        None => return,
    };
    let saida = match chamar(&d, "entradas/calculoscorretos/totais/Teste_totais_1.json") {
        Some(s) => s,
        None => return,
    };
    let mut erros = Vec::new();
    for (p, v) in TOTAIS {
        let esp = Decimal::parse(v).unwrap();
        match caminho(&saida, p) {
            Some(o) if num(o).compare_to(&esp) == std::cmp::Ordering::Equal => {}
            outro => erros.push(format!("{}: esperado {}, obtido {:?}", p, v, outro.map(|o| o.as_str().map(|s| s.to_string())))),
        }
    }
    assert!(erros.is_empty(), "{}", erros.join("\n"));
}

/// `TesteRegressaoVariosItens`: saída completa contra o gabarito, sem `memoriaCalculo` e `calculoSimulado`.
#[test]
fn regressao_varios_itens_contra_gabarito() {
    let d = match dados() {
        Some(d) => d,
        None => return,
    };
    let obtido = chamar(&d, "entradas/calculoscorretos/varios_itens/Teste_Varios_Itens.json").expect("Varios_Itens usa só classificações do V0059");
    let esperado = parse(&fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/java/Teste_Varios_Itens.saida.json")).unwrap()).unwrap();
    let mut difs = Vec::new();
    comparar("$", &esperado, &obtido, &mut difs);
    assert!(difs.is_empty(), "{} diferenças:\n{}", difs.len(), difs.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

fn comparar(p: &str, e: &Json, o: &Json, difs: &mut Vec<String>) {
    match (e, o) {
        (Json::Obj(a), Json::Obj(b)) => {
            let util = |c: &&(String, Json)| c.0 != "memoriaCalculo" && c.0 != "calculoSimulado";
            for (k, v) in a.iter().filter(util) {
                match b.iter().find(|(k2, _)| k2 == k) {
                    Some((_, v2)) => comparar(&format!("{}.{}", p, k), v, v2, difs),
                    None => difs.push(format!("{}.{}: ausente na saída", p, k)),
                }
            }
            for (k, _) in b.iter().filter(util) {
                if !a.iter().any(|(k2, _)| k2 == k) {
                    difs.push(format!("{}.{}: a mais na saída", p, k));
                }
            }
        }
        (Json::Arr(a), Json::Arr(b)) => {
            if a.len() != b.len() {
                difs.push(format!("{}: tamanho {} x {}", p, a.len(), b.len()));
            }
            for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
                comparar(&format!("{}[{}]", p, i), x, y, difs);
            }
        }
        _ => {
            let (a, b) = (e.to_string_compact(), o.to_string_compact());
            let igual = a == b || matches!((e, o), (Json::Str(x), Json::Str(y)) if matches!((Decimal::parse(x), Decimal::parse(y)), (Ok(m), Ok(n)) if m.compare_to(&n) == std::cmp::Ordering::Equal));
            if !igual {
                difs.push(format!("{}: esperado {} obtido {}", p, a, b));
            }
        }
    }
}
