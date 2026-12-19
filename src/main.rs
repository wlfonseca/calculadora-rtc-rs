//! Servidor das calculadoras RTC (port em Rust).
//!
//! Configuração (variável de ambiente, ou argumento equivalente):
//! * `RTC_MODO` / `--modo <regular|simples>`: qual conjunto de rotas atende (padrão `regular`); o mesmo binário serve os dois,
//!   cada um num processo com o banco do seu modo;
//! * `RTC_DB` / `--db <arquivo>`: banco SQLite do modo (`calculadora-pro-V0059.db` no regular, V0073 no simples), obrigatório,
//!   aberto só para leitura;
//! * `RTC_PORT` / `--port <n>`: porta (padrão 8080);
//! * `RTC_BIND` / `--bind <ip>`: endereço (padrão `0.0.0.0`);
//! * `RTC_IMMUTABLE=1` / `--immutable`: abre o banco com `immutable=1` (arquivo em mídia só de leitura);
//! * `RTC_WORKERS` / `--workers <n>`: threads de atendimento (padrão 4, uma conexão de banco por thread);
//! * `--version`: imprime a versão e sai;
//! * `--health <porta> <caminho>`: GET em 127.0.0.1 e sai com 0 se a resposta for 200 (healthcheck de imagem sem shell).

use calculadora_rtc_rs::dados::{self, Dados, Db};
use calculadora_rtc_rs::http::{Config, Server};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

fn valor(args: &[String], flag: &str, env: &str) -> Option<String> {
    for i in 0..args.len() {
        if args[i] == flag {
            return args.get(i + 1).cloned();
        }
    }
    std::env::var(env).ok().filter(|v| !v.is_empty())
}

fn ligado(args: &[String], flag: &str, env: &str) -> bool {
    args.iter().any(|a| a == flag) || std::env::var(env).map(|v| v == "1").unwrap_or(false)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version") {
        println!("calculadora-rtc {}", calculadora_rtc_rs::VERSION);
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--health") {
        let porta = args.get(i + 1).map(String::as_str).unwrap_or("8080");
        let rota = args.get(i + 2).map(String::as_str).unwrap_or("/");
        std::process::exit(if saude(porta, rota) { 0 } else { 1 });
    }
    let caminho = match valor(&args, "--db", "RTC_DB") {
        Some(c) => c,
        None => {
            eprintln!("faltou o banco: use RTC_DB=<arquivo> ou --db <arquivo>");
            std::process::exit(2);
        }
    };
    let porta = valor(&args, "--port", "RTC_PORT").unwrap_or_else(|| "8080".to_string());
    let bind = valor(&args, "--bind", "RTC_BIND").unwrap_or_else(|| "0.0.0.0".to_string());
    let db = Db::novo(&caminho, ligado(&args, "--immutable", "RTC_IMMUTABLE"));
    if let Err(e) = db.verificar() {
        eprintln!("{}: {}", caminho, e);
        std::process::exit(1);
    }
    let mut config = Config::default();
    if let Some(n) = valor(&args, "--workers", "RTC_WORKERS").and_then(|v| v.parse::<usize>().ok()) {
        if n > 0 {
            config.workers = n;
        }
    }
    let mut addr = bind;
    addr.push(':');
    addr.push_str(&porta);
    let modo = valor(&args, "--modo", "RTC_MODO").unwrap_or_else(|| "regular".to_string());
    let (estado, rotas) = match modo.as_str() {
        "regular" => (Dados::novo(db), dados::router()),
        "simples" => (Dados::simples(db), dados::router_simples()),
        outro => {
            eprintln!("modo desconhecido: {} (use regular ou simples)", outro);
            std::process::exit(2);
        }
    };
    let server = match Server::bind(&addr, config, Arc::new(estado), rotas) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("não foi possível abrir {}: {}", addr, e);
            std::process::exit(1);
        }
    };
    eprintln!("calculadora-rtc {} ({}) em {}", calculadora_rtc_rs::VERSION, modo, addr);
    server.run(&AtomicBool::new(false));
}

/// Healthcheck sem shell nem curl: pede `rota` ao próprio servidor e confere o `200`.
fn saude(porta: &str, rota: &str) -> bool {
    use std::io::{Read, Write};
    use std::time::Duration;
    let mut addr = String::from("127.0.0.1:");
    addr.push_str(porta);
    let alvo = match addr.parse() {
        Ok(a) => a,
        Err(_) => return false,
    };
    let t = Duration::from_secs(3);
    let mut s = match std::net::TcpStream::connect_timeout(&alvo, t) {
        Ok(s) => s,
        Err(_) => return false,
    };
    let _ = s.set_read_timeout(Some(t));
    let mut req = String::from("GET ");
    req.push_str(rota);
    req.push_str(" HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    if s.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 16];
    s.read_exact(&mut buf).is_ok() && buf.starts_with(b"HTTP/1.1 200")
}
