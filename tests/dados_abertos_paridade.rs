//! Paridade com o serviço Java: os 413 casos de `corpus/dados-abertos/` contra o banco de referência.
//!
//! Para cada caso (`request.json` -> rota e parâmetros) a requisição passa pela mesma função de roteamento
//! do servidor (`Router::dispatch`, sem rede) e o resultado é comparado com o corpus:
//! status, todos os cabeçalhos (menos `date` e os de transporte) e corpo, byte a byte.
//! Nos casos não determinísticos:
//! * erro `ProblemDetail`: só o `timestamp` é tirado dos dois lados (e o formato dele é conferido);
//! * `/dfe/grupos` sem data ou com `data=` vazia (usam a data de hoje): confere a estrutura.
//!
//! Precisa do banco: `RTC_DB=/caminho/calculadora-pro-V0059.db` (sha256 402be3b4...20ff4, não versionado).
//! Sem a variável o teste NÃO passa em silêncio: imprime o aviso e, com `RTC_EXIGIR_DB=1`, falha.
//! Rode com `-- --show-output` para ver o resumo por rota.

use calculadora_rtc_rs::dados::{router, Dados, Db};
use calculadora_rtc_rs::http::{Method, Request};
use calculadora_rtc_rs::json::{parse, Json};
use std::fs;
use std::path::Path;

const IGNORAR: [&str; 6] = ["date", "connection", "keep-alive", "transfer-encoding", "content-encoding", "content-length"];

fn timestamp_ok(t: &str) -> bool {
    let b = t.as_bytes();
    if b.len() < 20 || !t.ends_with('Z') {
        return false;
    }
    let base = &b[..19];
    let esperado = b"dddd-dd-ddTdd:dd:dd";
    for (i, c) in base.iter().enumerate() {
        let ok = if esperado[i] == b'd' { c.is_ascii_digit() } else { *c == esperado[i] };
        if !ok {
            return false;
        }
    }
    let fim = &t[19..t.len() - 1];
    if fim.is_empty() {
        return true;
    }
    let digitos = fim.strip_prefix('.');
    matches!(digitos, Some(d) if (d.len() == 3 || d.len() == 6 || d.len() == 9) && d.bytes().all(|c| c.is_ascii_digit()))
}

/// Tira o `timestamp` de um objeto; devolve o texto compacto sem ele e o valor tirado.
fn sem_timestamp(texto: &str) -> Option<(String, Option<String>)> {
    let j = parse(texto).ok()?;
    let campos = j.as_obj()?;
    let mut ts = None;
    let mut resto = Vec::new();
    for (k, v) in campos {
        if k == "timestamp" {
            ts = v.as_str().map(|s| s.to_string());
        } else {
            resto.push((k.clone(), v.clone()));
        }
    }
    Some((Json::Obj(resto).to_string_compact(), ts))
}

fn primeira_diferenca(a: &[u8], b: &[u8]) -> String {
    let n = a.len().min(b.len());
    let mut i = 0;
    while i < n && a[i] == b[i] {
        i += 1;
    }
    let ini = i.saturating_sub(40);
    let fa = &a[ini..(i + 60).min(a.len())];
    let fb = &b[ini..(i + 60).min(b.len())];
    format!(
        "primeiro byte diferente na posição {} (esperado {} bytes, obtido {} bytes)\n   esperado: ...{}\n   obtido:   ...{}",
        i,
        a.len(),
        b.len(),
        String::from_utf8_lossy(fa),
        String::from_utf8_lossy(fb)
    )
}

fn estrutura_dfe_grupos(corpo: &str) -> Result<(), String> {
    let j = parse(corpo).map_err(|e| e.to_string())?;
    let grupos = j.as_arr().ok_or("não é lista")?;
    if grupos.is_empty() {
        return Err("lista vazia".to_string());
    }
    for g in grupos {
        for k in ["id", "titulo", "ordem", "tipos"] {
            if g.get(k).is_none() {
                return Err(format!("grupo sem {}", k));
            }
        }
        let tipos = g.get("tipos").and_then(|t| t.as_arr()).ok_or("tipos não é lista")?;
        for t in tipos {
            for k in ["codigo", "titulo", "ordem"] {
                if t.get(k).is_none() {
                    return Err(format!("tipo sem {}", k));
                }
            }
        }
    }
    Ok(())
}

#[test]
fn corpus_dados_abertos_paridade() {
    let db = match std::env::var("RTC_DB") {
        Ok(p) if !p.is_empty() && Path::new(&p).exists() => p,
        _ => {
            eprintln!("\n########################################################################");
            eprintln!("# AVISO: teste de paridade dos dados abertos NÃO executado.");
            eprintln!("# Falta o banco de referência: defina RTC_DB=<caminho>/calculadora-pro-V0059.db");
            eprintln!("# (sha256 402be3b4b82109d5b84abc001ea9380341a1185bc8cd830d36675d1d39720ff4, ver corpus/README.md).");
            eprintln!("########################################################################\n");
            if std::env::var("RTC_EXIGIR_DB").map(|v| v == "1").unwrap_or(false) {
                panic!("RTC_EXIGIR_DB=1 e RTC_DB ausente");
            }
            return;
        }
    };
    let imm = std::env::var("RTC_IMMUTABLE").map(|v| v == "1").unwrap_or(false);
    let dados = Dados::novo(Db::novo(&db, imm));
    let rotas = router();

    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/dados-abertos");
    let mut pastas: Vec<_> = fs::read_dir(&raiz).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect();
    pastas.sort();

    let mut total = 0usize;
    let mut passou = 0usize;
    let mut por_rota: Vec<(String, usize, usize)> = Vec::new();
    let mut falhas: Vec<String> = Vec::new();

    for p in &pastas {
        let nome = p.file_name().unwrap().to_string_lossy().to_string();
        let req_json = parse(&fs::read_to_string(p.join("request.json")).unwrap()).unwrap();
        let meta = parse(&fs::read_to_string(p.join("meta.json")).unwrap()).unwrap();
        let esperado = fs::read_to_string(p.join("response.json")).unwrap();
        let url = req_json.get("url").and_then(|u| u.as_str()).unwrap().to_string();
        let status_esp = meta.get("status").and_then(|s| s.as_i64()).unwrap() as u16;
        let det = meta.get("deterministico").and_then(|d| d.as_bool()).unwrap_or(true);

        let mut req = Request::new(Method::Get, &url).expect("url do corpus").with_header("host", "rtc-regular");
        let resp = rotas.dispatch(&dados, &mut req);

        let mut erros: Vec<String> = Vec::new();
        if resp.status != status_esp {
            erros.push(format!("status {} (esperado {})", resp.status, status_esp));
        }

        // cabeçalhos: conjunto completo, sem os de transporte
        let mut h_esp: Vec<(String, String)> = Vec::new();
        for par in meta.get("headers_todos").and_then(|h| h.as_arr()).unwrap() {
            let par = par.as_arr().unwrap();
            let k = par[0].as_str().unwrap().to_ascii_lowercase();
            if !IGNORAR.contains(&k.as_str()) {
                h_esp.push((k, par[1].as_str().unwrap().to_string()));
            }
        }
        let mut h_obt: Vec<(String, String)> = resp
            .headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .filter(|(k, _)| !IGNORAR.contains(&k.as_str()))
            .collect();
        h_esp.sort();
        h_obt.sort();
        if h_esp != h_obt {
            erros.push(format!("cabeçalhos diferentes\n   esperado: {:?}\n   obtido:   {:?}", h_esp, h_obt));
        }

        // corpo
        let obtido = String::from_utf8_lossy(&resp.body).to_string();
        if det {
            if obtido.as_bytes() != esperado.as_bytes() {
                erros.push(primeira_diferenca(esperado.as_bytes(), obtido.as_bytes()));
            }
        } else if status_esp >= 400 {
            match (sem_timestamp(&esperado), sem_timestamp(&obtido)) {
                (Some((e, _)), Some((o, ts))) => {
                    if e != o {
                        erros.push(format!("corpo sem timestamp diferente\n   esperado: {}\n   obtido:   {}", e, o));
                    }
                    // Só o erro do projeto tem timestamp; o do Spring (about:blank) não.
                    let projeto = o.contains("\"type\":\"http");
                    match ts {
                        Some(t) if projeto => {
                            if !timestamp_ok(&t) {
                                erros.push(format!("timestamp fora do formato Instant: {}", t));
                            }
                        }
                        None if projeto => erros.push("faltou o timestamp".to_string()),
                        _ => {}
                    }
                }
                _ => erros.push("corpo de erro não é um objeto JSON".to_string()),
            }
        } else if let Err(e) = estrutura_dfe_grupos(&obtido) {
            erros.push(format!("estrutura de /dfe/grupos: {}", e));
        }

        total += 1;
        let rota = nome.split("__").next().unwrap().to_string();
        if por_rota.last().map(|r| r.0 != rota).unwrap_or(true) {
            por_rota.push((rota, 0, 0));
        }
        let ult = por_rota.last_mut().unwrap();
        ult.1 += 1;
        if erros.is_empty() {
            passou += 1;
            ult.2 += 1;
        } else {
            falhas.push(format!("{}  {}\n   {}", nome, url, erros.join("\n   ")));
        }
    }

    println!("\n== paridade dos dados abertos ==");
    for (r, n, ok) in &por_rota {
        println!("{:>4}: {:>2} de {:>2}{}", r, ok, n, if ok == n { "" } else { "   <-- falha" });
    }
    println!("TOTAL: {} de {} casos idênticos ao Java", passou, total);
    for f in &falhas {
        println!("\nFALHA {}", f);
    }
    assert!(falhas.is_empty(), "{} casos divergem do Java (ver o resumo acima)", falhas.len());
    assert_eq!(total, 413, "o corpus deveria ter 413 casos");
}

/// Os `REAL` entram como texto com 15 dígitos (`CAST(col AS TEXT)`): só é fiel ao `BigDecimal.valueOf(double)`
/// do Java se o texto fizer ida e volta. Confere todas as colunas `REAL` lidas pelas rotas.
#[test]
fn reais_do_banco_fazem_ida_e_volta() {
    let db = match std::env::var("RTC_DB") {
        Ok(p) if !p.is_empty() && Path::new(&p).exists() => p,
        _ => {
            eprintln!("AVISO: reais_do_banco_fazem_ida_e_volta não executado (RTC_DB ausente)");
            return;
        }
    };
    let imm = std::env::var("RTC_IMMUTABLE").map(|v| v == "1").unwrap_or(false);
    let d = Dados::novo(Db::novo(&db, imm));
    let colunas = [
        ("PERCENTUAL_REDUCAO", "PERE_VALOR"),
        ("ALIQUOTA_REFERENCIA", "ALRE_VALOR"),
        ("ALIQUOTA_PADRAO", "ALPA_VALOR"),
        ("REDUTOR_COMPRA_GOVERNAMENTAL", "RCGO_VALOR"),
        ("TRANSFERENCIA_CBS_ENTE_GOV", "TCEG_VALOR"),
        ("ALIQUOTA_AD_VALOREM", "AADV_VALOR"),
        ("ALIQUOTA_AD_REM", "AARE_VALOR"),
    ];
    for (t, c) in colunas {
        let sql = format!(
            "SELECT COUNT(*) FROM {t} WHERE {c} IS NOT NULL AND (typeof({c}) != 'real' OR CAST(CAST({c} AS TEXT) AS REAL) != {c} \
             OR ABS({c}) >= 10000000 OR (ABS({c}) < 0.001 AND {c} != 0))"
        );
        let l = d.db.linhas(&sql, &[]).unwrap_or_else(|_| panic!("consulta de {t}.{c}"));
        let n = match l.first().and_then(|r| r.first()) {
            Some(rusqlite::types::Value::Integer(n)) => *n,
            _ => -1,
        };
        assert_eq!(n, 0, "{t}.{c}: valores que o texto de 15 dígitos não representa fielmente");
    }
}
