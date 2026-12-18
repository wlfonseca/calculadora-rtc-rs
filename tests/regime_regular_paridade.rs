//! Paridade com o serviço Java do regime regular: os casos de `corpus/regular/` (e de `corpus/calculo/`, se existir)
//! contra o banco de referência, pela mesma função de roteamento do servidor (sem rede).
//!
//! Para cada pasta com `response.json`: `request.json` vai por POST para a rota de `rota.txt` e são comparados o status,
//! o corpo (byte a byte) e os 4 cabeçalhos de `meta.json` (`content-type`, `x-calc-db-version`, `x-calc-app-version`,
//! `x-warning-dados-simulados`; `null` = ausente).
//!
//! Diferenças toleradas (todas justificadas):
//! * `timestamp` dos erros do projeto: só o formato é conferido.
//! * ordem das violações de Bean Validation: o Hibernate Validator devolve em ordem não determinística, então os
//!   segmentos de `Campos inválidos.` e os erros `VAL-*` são comparados como conjunto (ver `normalizar`).
//! * `PENDENTES`: livro de etapas; cada entrada some quando a etapa fecha.
//!
//! Precisa do banco: `RTC_DB=/caminho/calculadora-pro-V0059.db`; com `RTC_EXIGIR_DB=1` a ausência falha.

use calculadora_rtc_rs::dados::{router, Dados, Db};
use calculadora_rtc_rs::http::{Method, Request};
use calculadora_rtc_rs::json::{parse, Json};
use std::fs;
use std::path::Path;

/// (trecho do nome da pasta, motivo). Vazio quando todas as etapas estão fechadas.
const PENDENTES: &[(&str, &str)] = &[];

const CABECALHOS: [&str; 4] = ["content-type", "x-calc-db-version", "x-calc-app-version", "x-warning-dados-simulados"];

fn timestamp_ok(t: &str) -> bool {
    let b = t.as_bytes();
    if b.len() < 20 || !t.ends_with('Z') {
        return false;
    }
    let esperado = b"dddd-dd-ddTdd:dd:dd";
    for (i, c) in b[..19].iter().enumerate() {
        let ok = if esperado[i] == b'd' { c.is_ascii_digit() } else { *c == esperado[i] };
        if !ok {
            return false;
        }
    }
    let fim = &t[19..t.len() - 1];
    fim.is_empty() || matches!(fim.strip_prefix('.'), Some(d) if (d.len() == 3 || d.len() == 6 || d.len() == 9) && d.bytes().all(|c| c.is_ascii_digit()))
}

/// Tira o `timestamp` do objeto raiz e devolve o texto compacto sem ele.
fn sem_timestamp(j: &Json) -> (Json, Option<String>) {
    let mut ts = None;
    let mut resto = Vec::new();
    if let Some(campos) = j.as_obj() {
        for (k, v) in campos {
            if k == "timestamp" {
                ts = v.as_str().map(|s| s.to_string());
            } else {
                resto.push((k.clone(), v.clone()));
            }
        }
    }
    (Json::Obj(resto), ts)
}

/// Ordena o que o Hibernate Validator devolve em ordem não determinística.
fn normalizar(j: &Json) -> Json {
    match j {
        Json::Obj(campos) => {
            let mut out = Vec::new();
            for (k, v) in campos {
                let mut nv = normalizar(v);
                if k == "detail" {
                    if let Some(s) = v.as_str() {
                        const PREFIXO: &str = "Um ou mais campos são inválidos - ";
                        if let Some(resto) = s.strip_prefix(PREFIXO) {
                            let mut seg: Vec<&str> = resto.split("] ").collect();
                            seg.sort();
                            nv = Json::Str([PREFIXO, &seg.join("] ")].concat());
                        }
                    }
                }
                out.push((k.clone(), nv));
            }
            Json::Obj(out)
        }
        Json::Arr(a) => {
            let mut v: Vec<Json> = a.iter().map(normalizar).collect();
            let todos_val = !v.is_empty() && v.iter().all(|e| e.get("code").and_then(|c| c.as_str()).map_or(false, |c| c.starts_with("VAL-")));
            if todos_val {
                v.sort_by_key(|e| {
                    (e.get("pointer").and_then(|p| p.as_str()).unwrap_or("").to_string(), e.get("code").and_then(|p| p.as_str()).unwrap_or("").to_string())
                });
            }
            Json::Arr(v)
        }
        x => x.clone(),
    }
}

fn primeira_diferenca(a: &[u8], b: &[u8]) -> String {
    let n = a.len().min(b.len());
    let mut i = 0;
    while i < n && a[i] == b[i] {
        i += 1;
    }
    let ini = i.saturating_sub(60);
    format!(
        "primeiro byte diferente na posição {} (esperado {} bytes, obtido {} bytes)\n   esperado: ...{}\n   obtido:   ...{}",
        i,
        a.len(),
        b.len(),
        String::from_utf8_lossy(&a[ini..(i + 100).min(a.len())]),
        String::from_utf8_lossy(&b[ini..(i + 100).min(b.len())])
    )
}

fn categoria(nome: &str, meta: &Json) -> String {
    match meta.get("grupo").and_then(|g| g.as_str()) {
        Some(g) => ["calculo/", g].concat(),
        None => ["regular/", nome.split("__").next().unwrap_or(nome)].concat(),
    }
}

fn pastas(raiz: &Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = match fs::read_dir(raiz) {
        Ok(d) => d.map(|e| e.unwrap().path()).filter(|p| p.is_dir() && p.join("response.json").exists()).collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

#[test]
fn corpus_regime_regular_paridade() {
    let db = match std::env::var("RTC_DB") {
        Ok(p) if !p.is_empty() && Path::new(&p).exists() => p,
        _ => {
            eprintln!("\n# AVISO: paridade do regime regular NÃO executada (defina RTC_DB=<caminho>/calculadora-pro-V0059.db)\n");
            if std::env::var("RTC_EXIGIR_DB").map(|v| v == "1").unwrap_or(false) {
                panic!("RTC_EXIGIR_DB=1 e RTC_DB ausente");
            }
            return;
        }
    };
    let imm = std::env::var("RTC_IMMUTABLE").map(|v| v == "1").unwrap_or(false);
    let dados = Dados::novo(Db::novo(&db, imm));
    let rotas = router();

    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let mut todas = pastas(&base.join("regular"));
    todas.extend(pastas(&base.join("calculo")));

    let mut por_cat: Vec<(String, usize, usize)> = Vec::new();
    let mut falhas: Vec<String> = Vec::new();
    let mut toleradas: Vec<String> = Vec::new();
    let mut normalizados = 0usize;
    let mut nao_deterministicos = 0usize;

    for p in &todas {
        let nome = p.file_name().unwrap().to_string_lossy().to_string();
        let corpo_req = fs::read(p.join("request.json")).unwrap();
        let rota = fs::read_to_string(p.join("rota.txt")).unwrap().trim().to_string();
        let meta = parse(&fs::read_to_string(p.join("meta.json")).unwrap()).unwrap();
        let esperado = fs::read_to_string(p.join("response.json")).unwrap();
        let status_esp = meta.get("status").and_then(|s| s.as_i64()).unwrap() as u16;

        let mut req = Request::new(Method::Post, &rota).expect("rota do corpus").with_header("host", "rtc-regular").with_body(corpo_req);
        // `content_type_requisicao` (corpus/calculo): ausente = application/json; `null` = sem cabeçalho
        match meta.get("content_type_requisicao") {
            None => req = req.with_header("content-type", "application/json"),
            Some(v) => {
                if let Some(ct) = v.as_str() {
                    req = req.with_header("content-type", ct);
                }
            }
        }
        if std::env::var("RTC_PROGRESSO").is_ok() {
            eprintln!("caso {}", nome);
        }
        let resp = rotas.dispatch(&dados, &mut req);
        let obtido = String::from_utf8_lossy(&resp.body).to_string();

        let nao_det = meta.get("nao_deterministico").and_then(|v| v.as_bool()).unwrap_or(false);
        let mut erros: Vec<String> = Vec::new();
        if resp.status != status_esp {
            erros.push(format!("status {} (esperado {})", resp.status, status_esp));
        }
        let hs = meta.get("headers").unwrap();
        for k in CABECALHOS {
            let esp = hs.get(k).and_then(|v| v.as_str());
            let obt = resp.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|(_, v)| v.as_str());
            if esp != obt {
                erros.push(format!("cabeçalho {}: esperado {:?}, obtido {:?}", k, esp, obt));
            }
        }
        if nao_det {
            // O Java varia o corpo entre repetições (itens em `parallelStream`: qual erro sobe primeiro não é fixo).
            // Aceita o corpo obtido se, sem `timestamp` e normalizado, for igual ao de qualquer repetição do mesmo caso.
            let base = nome.split("__rep").next().unwrap().to_string();
            let chave = |t: &str| parse(t).ok().map(|j| normalizar(&sem_timestamp(&j).0).to_string_compact());
            let o = chave(&obtido);
            let igual = todas.iter().filter(|q| q.file_name().unwrap().to_string_lossy().split("__rep").next() == Some(base.as_str())).any(|q| {
                let t = fs::read_to_string(q.join("response.json")).unwrap_or_default();
                o.is_some() && chave(&t) == o
            });
            if igual {
                nao_deterministicos += 1;
            } else {
                erros.push("corpo não bate com nenhuma das repetições do Java (nao_deterministico)".to_string());
            }
        } else if obtido.as_bytes() != esperado.as_bytes() {
            match (parse(&esperado), parse(&obtido)) {
                (Ok(e), Ok(o)) => {
                    let (e, _) = sem_timestamp(&e);
                    let (o, ts) = sem_timestamp(&o);
                    let (en, on) = (normalizar(&e).to_string_compact(), normalizar(&o).to_string_compact());
                    let (ec, oc) = (e.to_string_compact(), o.to_string_compact());
                    if en != on {
                        erros.push(primeira_diferenca(ec.as_bytes(), oc.as_bytes()));
                    } else {
                        if ec != oc {
                            normalizados += 1;
                        }
                        if status_esp >= 400 {
                            if let Some(t) = ts {
                                if !timestamp_ok(&t) {
                                    erros.push(format!("timestamp fora do formato Instant: {}", t));
                                }
                            }
                        }
                    }
                }
                _ => erros.push(primeira_diferenca(esperado.as_bytes(), obtido.as_bytes())),
            }
        }

        let cat = categoria(&nome, &meta);
        if por_cat.last().map(|r| r.0 != cat).unwrap_or(true) {
            por_cat.push((cat, 0, 0));
        }
        let ult = por_cat.last_mut().unwrap();
        ult.1 += 1;
        if erros.is_empty() {
            ult.2 += 1;
        } else if let Some((_, motivo)) = PENDENTES.iter().find(|(t, _)| nome.contains(t)) {
            ult.2 += 1;
            toleradas.push(format!("{}  [{}]", nome, motivo));
        } else {
            falhas.push(format!("{}\n   {}", nome, erros.join("\n   ")));
        }
    }

    println!("\n== paridade do regime regular ==");
    let (mut t, mut ok) = (0, 0);
    for (c, n, o) in &por_cat {
        println!("{:>22}: {:>2} de {:>2}{}", c, o, n, if o == n { "" } else { "   <-- falha" });
        t += n;
        ok += o;
    }
    println!("TOTAL: {} de {} casos idênticos ao Java ({} só com a ordem do Bean Validation normalizada; {} não determinísticos no Java, iguais a alguma repetição)", ok, t, normalizados, nao_deterministicos);
    for x in &toleradas {
        println!("TOLERADA {}", x);
    }
    for f in &falhas {
        println!("\nFALHA {}", f);
    }
    assert!(falhas.is_empty(), "{} casos divergem do Java (ver o resumo acima)", falhas.len());
    assert!(t >= 53, "o corpus deveria ter ao menos 53 casos, achei {}", t);
}

/// Toda expressão de `TRATAMENTO_TRIBUTARIO` (as 7 colunas `TRTR_EXPRESSAO_*`) tem de ser reconhecida pelo avaliador.
#[test]
fn expressoes_do_banco_sao_reconhecidas() {
    let db = match std::env::var("RTC_DB") {
        Ok(p) if !p.is_empty() && Path::new(&p).exists() => p,
        _ => {
            eprintln!("AVISO: expressoes_do_banco_sao_reconhecidas não executado (RTC_DB ausente)");
            if std::env::var("RTC_EXIGIR_DB").map(|v| v == "1").unwrap_or(false) {
                panic!("RTC_EXIGIR_DB=1 e RTC_DB ausente");
            }
            return;
        }
    };
    let imm = std::env::var("RTC_IMMUTABLE").map(|v| v == "1").unwrap_or(false);
    let d = Dados::novo(Db::novo(&db, imm));
    let cols = ["ALIQUOTA", "ALIQUOTA_EFETIVA", "BASE_CALCULO", "TRIBUTO_CALCULADO", "TRIBUTO_DEVIDO", "PERCENTUAL_DIFERIMENTO", "VALOR_DIFERIMENTO"];
    let mut distintas = std::collections::BTreeSet::new();
    for c in cols {
        let sql = format!("SELECT DISTINCT TRTR_EXPRESSAO_{c} FROM TRATAMENTO_TRIBUTARIO WHERE TRTR_EXPRESSAO_{c} IS NOT NULL");
        for l in d.db.linhas(&sql, &[]).unwrap() {
            if let Some(rusqlite::types::Value::Text(t)) = l.first() {
                distintas.insert((c, t.clone()));
            }
        }
    }
    assert!(distintas.len() >= 20, "poucas expressões distintas lidas: {}", distintas.len());
    let nao: Vec<_> = distintas.iter().filter(|(_, e)| !calculadora_rtc_rs::dados::expressao_reconhecida(e)).collect();
    assert!(nao.is_empty(), "expressões fora do conjunto fechado: {:?}", nao);
    println!("{} expressões distintas, todas reconhecidas", distintas.len());
}
