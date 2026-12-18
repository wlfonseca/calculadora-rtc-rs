//! Paridade com o serviço Java do Simples Nacional: os casos de `corpus/simples/` contra o banco de referência do Simples
//! (V0073), pela mesma função de roteamento do servidor (sem rede).
//!
//! Para cada pasta: o método vem de `meta.json`; em GET o alvo é a `url` de `request.json`, nos demais é `rota.txt` (mais
//! `?query`) e o corpo é o `request.json` como veio. São comparados o status, o corpo (byte a byte) e os cabeçalhos de
//! `meta.json` (`content-type`, `x-calc-db-version`, `x-calc-app-version`, `cache-control`, `allow`; `null` = ausente).
//!
//! Diferenças toleradas (todas justificadas):
//! * `timestamp` dos erros: só o formato é conferido.
//! * HEAD: o servidor não envia o corpo, então só status e cabeçalhos contam.
//! * casos marcados `nao_deterministico`: comparados como conjunto das repetições (`__repN`) do mesmo caso.
//!
//! Precisa do banco: `RTC_DB_SIMPLES=/caminho/simples-referencia.db`; sem ele o teste AVISA e pula; com `RTC_EXIGIR_DB=1`
//! a ausência falha.

use calculadora_rtc_rs::dados::{router_simples, Dados, Db};
use calculadora_rtc_rs::http::{Method, Request};
use calculadora_rtc_rs::json::{parse, Json};
use std::fs;
use std::path::Path;

const CABECALHOS: [&str; 5] = ["content-type", "x-calc-db-version", "x-calc-app-version", "cache-control", "allow"];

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

/// Tira o `timestamp` do objeto raiz.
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

fn pastas(raiz: &Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = match fs::read_dir(raiz) {
        Ok(d) => d.map(|e| e.unwrap().path()).filter(|p| p.is_dir() && p.join("response.json").exists()).collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

fn metodo(s: &str) -> Method {
    Method::parse(s.as_bytes()).unwrap_or_else(|| panic!("método do corpus: {}", s))
}

#[test]
fn corpus_simples_paridade() {
    let db = match std::env::var("RTC_DB_SIMPLES") {
        Ok(p) if !p.is_empty() && Path::new(&p).exists() => p,
        _ => {
            eprintln!("\n# AVISO: paridade do Simples NÃO executada (defina RTC_DB_SIMPLES=<caminho>/simples-referencia.db)\n");
            if std::env::var("RTC_EXIGIR_DB").map(|v| v == "1").unwrap_or(false) {
                panic!("RTC_EXIGIR_DB=1 e RTC_DB_SIMPLES ausente");
            }
            return;
        }
    };
    let imm = std::env::var("RTC_IMMUTABLE").map(|v| v == "1").unwrap_or(false);
    let dados = Dados::simples(Db::novo(&db, imm));
    let rotas = router_simples();

    let todas = pastas(&Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus").join("simples"));
    assert!(todas.len() >= 498, "corpus do Simples incompleto: {} casos", todas.len());

    let mut por_cat: Vec<(String, usize, usize)> = Vec::new();
    let mut falhas: Vec<String> = Vec::new();
    let mut nao_deterministicos = 0usize;

    for p in &todas {
        let nome = p.file_name().unwrap().to_string_lossy().to_string();
        let corpo_req = fs::read(p.join("request.json")).unwrap();
        let rota = fs::read_to_string(p.join("rota.txt")).unwrap().trim().to_string();
        let meta = parse(&fs::read_to_string(p.join("meta.json")).unwrap()).unwrap();
        let esperado = fs::read_to_string(p.join("response.json")).unwrap();
        let status_esp = meta.get("status").and_then(|s| s.as_i64()).unwrap() as u16;
        let met = metodo(meta.get("metodo").and_then(|m| m.as_str()).unwrap());

        // GET: o alvo vem de `url`; nos demais, de `rota.txt` mais a query do `meta.json`.
        let url = if met == Method::Get { parse(&String::from_utf8_lossy(&corpo_req)).ok().and_then(|j| j.get("url").and_then(|u| u.as_str()).map(|s| s.to_string())) } else { None };
        let (alvo, corpo) = match url {
            Some(u) => (u, Vec::new()),
            None => {
                let mut a = rota.clone();
                if let Some(q) = meta.get("query").and_then(|q| q.as_str()).filter(|q| !q.is_empty()) {
                    a.push('?');
                    a.push_str(q);
                }
                (a, corpo_req)
            }
        };
        let mut req = Request::new(met, &alvo).unwrap_or_else(|| panic!("alvo do corpus: {}", alvo)).with_header("host", "rtc-simples").with_body(corpo);
        // `content_type_requisicao`: ausente = application/json; `null` = sem cabeçalho
        match meta.get("content_type_requisicao") {
            None => req = req.with_header("content-type", "application/json"),
            Some(v) => {
                if let Some(ct) = v.as_str() {
                    req = req.with_header("content-type", ct);
                }
            }
        }
        let resp = rotas.dispatch(&dados, &mut req);
        let obtido = if met == Method::Head { String::new() } else { String::from_utf8_lossy(&resp.body).to_string() };
        let esperado = if met == Method::Head { String::new() } else { esperado };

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
            let base = nome.split("__rep").next().unwrap().to_string();
            let chave = |t: &str| parse(t).ok().map(|j| sem_timestamp(&j).0.to_string_compact());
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
                    let (ec, oc) = (e.to_string_compact(), o.to_string_compact());
                    if ec != oc {
                        erros.push(primeira_diferenca(ec.as_bytes(), oc.as_bytes()));
                    } else if let Some(t) = ts {
                        if !timestamp_ok(&t) {
                            erros.push(format!("timestamp fora do formato Instant: {}", t));
                        }
                    }
                }
                _ => erros.push(primeira_diferenca(esperado.as_bytes(), obtido.as_bytes())),
            }
        }

        let cat = meta.get("grupo").and_then(|g| g.as_str()).unwrap_or("?").to_string();
        let pos = match por_cat.iter().position(|r| r.0 == cat) {
            Some(i) => i,
            None => {
                por_cat.push((cat, 0, 0));
                por_cat.len() - 1
            }
        };
        let ult = &mut por_cat[pos];
        ult.1 += 1;
        if erros.is_empty() {
            ult.2 += 1;
        } else {
            falhas.push(format!("{}\n   {}", nome, erros.join("\n   ")));
        }
    }

    por_cat.sort();
    println!("\n== paridade do Simples Nacional ==");
    let (mut t, mut ok) = (0, 0);
    for (c, n, o) in &por_cat {
        println!("{:>22}: {:>2} de {:>2}{}", c, o, n, if o == n { "" } else { "   <-- falha" });
        t += n;
        ok += o;
    }
    println!("TOTAL: {} de {} casos idênticos ao Java ({} não determinísticos no Java, iguais a alguma repetição)", ok, t, nao_deterministicos);
    for f in &falhas {
        println!("\nFALHA {}", f);
    }
    assert!(falhas.is_empty(), "{} caso(s) divergem do Java (ver FALHA acima)", falhas.len());
}
