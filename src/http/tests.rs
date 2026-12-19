//! Testes sobre loopback com porta efêmera; cliente feito com `TcpStream`.

use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

struct State {
    hits: AtomicUsize,
}

fn text(s: &str) -> Response {
    Response::new(200).header("Content-Type", "text/plain").body(s)
}

fn h_lit(_: &State, _: &Request) -> Response {
    text("lit")
}
fn h_var(_: &State, r: &Request) -> Response {
    text(&["var:", r.param("id").unwrap()].concat())
}
fn h_two(_: &State, r: &Request) -> Response {
    text(&["two:", r.param("a").unwrap(), ",", r.param("b").unwrap()].concat())
}
fn h_ct(_: &State, r: &Request) -> Response {
    text(&["ct:", r.param("b").unwrap()].concat())
}
fn h_query(_: &State, r: &Request) -> Response {
    let mut s = String::new();
    for (k, v) in &r.query {
        s.push_str(k);
        s.push('=');
        s.push_str(v);
        s.push(';');
    }
    text(&s)
}
fn h_seg(_: &State, r: &Request) -> Response {
    text(&r.segments[1..].join("|"))
}
fn h_echo(st: &State, r: &Request) -> Response {
    st.hits.fetch_add(1, Ordering::SeqCst);
    Response::new(200).header("X-A", "1").header("X-B", "2").header("X-A", "3").body(r.body.clone())
}
fn h_hits(st: &State, _: &Request) -> Response {
    text(&st.hits.load(Ordering::SeqCst).to_string())
}
fn h_nf(_: &State, _: &Request) -> Response {
    Response::new(404).body("nada")
}
fn h_hdr(_: &State, r: &Request) -> Response {
    text(r.header("X-Teste").unwrap_or("-"))
}

fn router() -> Router<State> {
    Router::new()
        .route(Method::Get, "/api/x/lit", h_lit)
        .route(Method::Get, "/api/x/{id}", h_var)
        .route(Method::Get, "/api/y/{a}/{b}", h_two)
        .route(Method::Get, "/api/y/class-trib/{b}", h_ct)
        .route(Method::Get, "/q", h_query)
        .route(Method::Get, "/seg/{a}", h_seg)
        .route(Method::Get, "/seg/{a}/{b}", h_seg)
        .route(Method::Get, "/hits", h_hits)
        .route(Method::Get, "/hdr", h_hdr)
        .route(Method::Post, "/echo", h_echo)
        .route(Method::Put, "/echo", h_echo)
        .on_not_found(h_nf)
}

struct Srv {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    th: Option<JoinHandle<()>>,
}

impl Srv {
    fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.th.take().unwrap().join().unwrap();
    }
    fn conn(&self) -> TcpStream {
        let s = TcpStream::connect(self.addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        s
    }
}

fn start_with(config: Config) -> Srv {
    let state = Arc::new(State { hits: AtomicUsize::new(0) });
    let server = Server::bind("127.0.0.1:0", config, state, router()).unwrap();
    let addr = server.local_addr().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let st2 = stop.clone();
    let th = std::thread::spawn(move || server.run(&st2));
    Srv { addr, stop, th: Some(th) }
}

fn small() -> Config {
    Config {
        workers: 4,
        max_body: 1024,
        max_line: 256,
        max_head: 1024,
        max_headers: 8,
        head_timeout: Duration::from_millis(300),
        body_timeout: Duration::from_millis(300),
        idle_timeout: Duration::from_millis(400),
        write_timeout: Duration::from_secs(2),
        max_requests: 1000,
    }
}

struct Resp {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Resp {
    fn h(&self, n: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).map(|(_, v)| v.as_str())
    }
    fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }
}

fn read_resp(r: &mut BufReader<TcpStream>, head_only: bool) -> Resp {
    let mut line = String::new();
    r.read_line(&mut line).unwrap();
    assert!(line.starts_with("HTTP/1.1 "), "linha de status: {line:?}");
    let status: u16 = line[9..12].parse().unwrap();
    let mut headers = Vec::new();
    loop {
        line.clear();
        r.read_line(&mut line).unwrap();
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        let (k, v) = l.split_once(": ").unwrap();
        headers.push((k.to_string(), v.to_string()));
    }
    let mut resp = Resp { status, headers, body: Vec::new() };
    if !head_only {
        if let Some(n) = resp.h("content-length") {
            let n: usize = n.parse().unwrap();
            resp.body = vec![0; n];
            r.read_exact(&mut resp.body).unwrap();
        }
    }
    resp
}

/// Uma requisição numa conexão nova; devolve a resposta.
fn once(srv: &Srv, raw: &[u8]) -> Resp {
    let mut s = srv.conn();
    s.write_all(raw).unwrap();
    read_resp(&mut BufReader::new(s), false)
}

fn get(srv: &Srv, target: &str) -> Resp {
    once(srv, ["GET ", target, " HTTP/1.1\r\nHost: t\r\nConnection: close\r\n\r\n"].concat().as_bytes())
}

#[test]
fn precedencia_literal_sobre_variavel() {
    let s = start_with(small());
    assert_eq!(get(&s, "/api/x/lit").text(), "lit");
    assert_eq!(get(&s, "/api/x/outro").text(), "var:outro");
    assert_eq!(get(&s, "/api/y/class-trib/9").text(), "ct:9");
    assert_eq!(get(&s, "/api/y/outra/9").text(), "two:outra,9");
    // literal só vale no segmento exato
    assert_eq!(get(&s, "/api/x/lit2").text(), "var:lit2");
    // sem rota
    let r = get(&s, "/api/x/a/b");
    assert_eq!((r.status, r.text().as_str()), (404, "nada"));
    s.stop();
}

#[test]
fn query_percent_encoding_utf8_e_mais() {
    let s = start_with(small());
    let r = get(&s, "/q?a=1&b=caf%C3%A9&c=x+y&d=%2B&vazio=&solo&&e=%E2%82%AC");
    assert_eq!(r.text(), "a=1;b=café;c=x y;d=+;vazio=;solo=;e=€;");
    let r = get(&s, "/q?nome%20c=a%26b");
    assert_eq!(r.text(), "nome c=a&b;");
    // percent malformado e UTF-8 inválido são 400
    assert_eq!(get(&s, "/q?a=%zz").status, 400);
    assert_eq!(get(&s, "/q?a=%C3").status, 400);
    assert_eq!(get(&s, "/q?a=%").status, 400);
    s.stop();
}

#[test]
fn caminho_decodificado_por_segmento() {
    let s = start_with(small());
    assert_eq!(get(&s, "/seg/caf%C3%A9").text(), "café");
    // %2F não separa segmentos: continua rota de um segmento
    assert_eq!(get(&s, "/seg/a%2Fb").text(), "a/b");
    assert_eq!(get(&s, "/seg/a/b").text(), "a|b");
    assert_eq!(get(&s, "/seg/a/").text(), "a"); // barra final não conta
    assert_eq!(get(&s, "/seg//b").status, 404); // segmento vazio não casa variável
    assert_eq!(get(&s, "/seg/%00").status, 400);
    s.stop();
}

#[test]
fn ponto_ponto_so_roteia() {
    let s = start_with(small());
    // nada é normalizado: ".." é um segmento literal que casa a variável
    assert_eq!(get(&s, "/seg/..").text(), "..");
    assert_eq!(get(&s, "/seg/%2e%2e").text(), "..");
    assert_eq!(get(&s, "/seg/%2E%2e").text(), "..");
    assert_eq!(get(&s, "/seg/a/../b").status, 404); // 3 segmentos: nenhuma rota
    s.stop();
}

#[test]
fn ponto_ponto_nao_escapa_do_prefixo() {
    let s = start_with(small());
    // /api/x/../hits não vira /api/hits nem /hits
    let r = get(&s, "/api/x/../hits");
    assert_eq!(r.status, 404);
    let r = get(&s, "/api/x/%2e%2e/hits");
    assert_eq!(r.status, 404);
    s.stop();
}

#[test]
fn post_com_corpo_e_cabecalhos_em_ordem() {
    let s = start_with(small());
    let r = once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 5\r\nConnection: close\r\n\r\nol\xc3\xa1!");
    assert_eq!(r.status, 200);
    assert_eq!(r.body, "olá!".as_bytes());
    let names: Vec<&str> = r.headers.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(&names[..3], &["X-A", "X-B", "X-A"]);
    assert_eq!(r.h("content-length"), Some("5"));
    assert!(r.h("date").unwrap().ends_with(" GMT"));
    assert_eq!(r.h("connection"), Some("close"));
    s.stop();
}

#[test]
fn keep_alive_duas_requisicoes_na_mesma_conexao() {
    let s = start_with(small());
    let mut c = s.conn();
    c.write_all(b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 3\r\n\r\nabc").unwrap();
    let mut r = BufReader::new(c.try_clone().unwrap());
    let a = read_resp(&mut r, false);
    assert_eq!((a.status, a.text().as_str()), (200, "abc"));
    assert_eq!(a.h("connection"), None);
    c.write_all(b"GET /hits HTTP/1.1\r\nHost: t\r\n\r\n").unwrap();
    let b = read_resp(&mut r, false);
    assert_eq!(b.text(), "1");
    // pipeline: duas requisições num único write
    c.write_all(b"GET /hits HTTP/1.1\r\nHost: t\r\n\r\nGET /api/x/lit HTTP/1.1\r\nHost: t\r\nConnection: close\r\n\r\n").unwrap();
    assert_eq!(read_resp(&mut r, false).text(), "1");
    let last = read_resp(&mut r, false);
    assert_eq!(last.text(), "lit");
    assert_eq!(last.h("connection"), Some("close"));
    let mut rest = Vec::new();
    r.read_to_end(&mut rest).unwrap(); // servidor fechou
    assert!(rest.is_empty());
    s.stop();
}

#[test]
fn http_1_0_fecha_por_padrao() {
    let s = start_with(small());
    let r = once(&s, b"GET /hits HTTP/1.0\r\n\r\n");
    assert_eq!(r.status, 200);
    assert_eq!(r.h("connection"), Some("close"));
    s.stop();
}

#[test]
fn nao_encontrada_e_metodo_errado() {
    let s = start_with(small());
    assert_eq!(get(&s, "/nao/existe").status, 404);
    let r = once(&s, b"DELETE /echo HTTP/1.1\r\nHost: t\r\nConnection: close\r\n\r\n");
    assert_eq!(r.status, 405);
    assert_eq!(r.h("allow"), Some("POST, PUT"));
    let r = once(&s, b"POST /hits HTTP/1.1\r\nHost: t\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    assert_eq!(r.status, 405);
    assert_eq!(r.h("allow"), Some("GET, HEAD"));
    // método desconhecido
    assert_eq!(once(&s, b"BREW /hits HTTP/1.1\r\nHost: t\r\n\r\n").status, 501);
    s.stop();
}

#[test]
fn head_tem_content_length_sem_corpo() {
    let s = start_with(small());
    let mut c = s.conn();
    c.write_all(b"HEAD /api/x/lit HTTP/1.1\r\nHost: t\r\n\r\nGET /api/x/lit HTTP/1.1\r\nHost: t\r\nConnection: close\r\n\r\n").unwrap();
    let mut r = BufReader::new(c);
    let h = read_resp(&mut r, true);
    assert_eq!((h.status, h.h("content-length")), (200, Some("3")));
    // a próxima resposta começa logo em seguida: HEAD não mandou corpo
    assert_eq!(read_resp(&mut r, false).text(), "lit");
    s.stop();
}

#[test]
fn requisicoes_invalidas_sao_400() {
    let s = start_with(small());
    for raw in [
        &b"GET\r\n\r\n"[..],
        b"GET /a\r\n\r\n",
        b"GET /a HTTP/1.1 x\r\nHost: t\r\n\r\n",
        b"GET a HTTP/1.1\r\nHost: t\r\n\r\n",
        b"GET /a HTTP/1.1\r\n\r\n",                           // sem Host
        b"GET /a HTTP/1.1\r\nHost: t\r\nHost: u\r\n\r\n",     // Host duplo
        b"GET /a HTTP/1.1\r\nHost: t\nX: y\r\n\r\n",          // LF puro
        b"GET /a HTTP/1.1\r\nHost : t\r\n\r\n",               // espaço antes dos dois pontos
        b"GET /a HTTP/1.1\r\nHost: t\r\n x: y\r\n\r\n",       // obs-fold
        b"GET /a HTTP/1.1\r\nHost: t\r\nsemdoispontos\r\n\r\n",
        b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: abc\r\n\r\n",
        b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: -1\r\n\r\n",
        b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\nab",
        b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
        b"GET /a\x01b HTTP/1.1\r\nHost: t\r\n\r\n",
        b"GET /a\xffb HTTP/1.1\r\nHost: t\r\n\r\n",
        b"GET /a%zz HTTP/1.1\r\nHost: t\r\n\r\n",
    ] {
        let r = once(&s, raw);
        assert_eq!(r.status, 400, "{:?}", String::from_utf8_lossy(raw));
        assert_eq!(r.h("connection"), Some("close"));
    }
    assert_eq!(once(&s, b"GET /a HTTP/2.0\r\nHost: t\r\n\r\n").status, 505);
    assert_eq!(once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nTransfer-Encoding: gzip\r\n\r\n").status, 501);
    assert_eq!(once(&s, b"GET /a HTTP/1.1\r\nHost: t\r\nExpect: foo\r\n\r\n").status, 417);
    s.stop();
}

#[test]
fn corpo_grande_e_413() {
    let s = start_with(small()); // max_body = 1024
    // Content-Length declarado acima do limite: 413 sem ler o corpo
    let r = once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 1025\r\n\r\n");
    assert_eq!(r.status, 413);
    assert_eq!(r.h("connection"), Some("close"));
    // no limite passa
    let mut raw = b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 1024\r\nConnection: close\r\n\r\n".to_vec();
    raw.extend(std::iter::repeat(b'x').take(1024));
    let r = once(&s, &raw);
    assert_eq!((r.status, r.body.len()), (200, 1024));
    // corpo real muito maior que o limite, mandado todo: o 413 chega mesmo assim
    let mut raw = b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 200000\r\n\r\n".to_vec();
    raw.extend(std::iter::repeat(b'x').take(200_000));
    assert_eq!(once(&s, &raw).status, 413);
    s.stop();
}

#[test]
fn chunked_na_requisicao() {
    let s = start_with(small());
    let r = once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nabc\r\n4;ext=1\r\ndefg\r\n0\r\nX-Trailer: 1\r\n\r\n");
    assert_eq!((r.status, r.text().as_str()), (200, "abcdefg"));
    // chunk acima do limite
    let r = once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nTransfer-Encoding: chunked\r\n\r\n800\r\n");
    assert_eq!(r.status, 413);
    // tamanho inválido e terminador faltando
    assert_eq!(once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n").status, 400);
    assert_eq!(once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabcXY0\r\n\r\n").status, 400);
    s.stop();
}

#[test]
fn expect_100_continue() {
    let s = start_with(small());
    let mut c = s.conn();
    c.write_all(b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 4\r\nExpect: 100-continue\r\nConnection: close\r\n\r\n").unwrap();
    let mut r = BufReader::new(c.try_clone().unwrap());
    let mut l = String::new();
    r.read_line(&mut l).unwrap();
    assert_eq!(l, "HTTP/1.1 100 Continue\r\n");
    r.read_line(&mut l).unwrap(); // linha em branco
    c.write_all(b"dado").unwrap();
    let resp = read_resp(&mut r, false);
    assert_eq!((resp.status, resp.text().as_str()), (200, "dado"));
    // corpo grande demais: responde 413 sem pedir o corpo
    let big = once(&s, b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 99999\r\nExpect: 100-continue\r\n\r\n");
    assert_eq!(big.status, 413);
    s.stop();
}

#[test]
fn linha_de_requisicao_longa_414() {
    let s = start_with(small()); // max_line = 256
    let t = "a".repeat(300);
    let r = get(&s, &["/", &t].concat());
    assert_eq!(r.status, 414);
    // mesmo sem terminar a linha
    let mut c = s.conn();
    c.write_all(b"GET /").unwrap();
    c.write_all("b".repeat(400).as_bytes()).unwrap();
    assert_eq!(read_resp(&mut BufReader::new(c), false).status, 414);
    s.stop();
}

#[test]
fn cabecalho_gigante_e_excesso_de_cabecalhos_431() {
    let s = start_with(small()); // max_head = 1024, max_headers = 8
    let big = ["GET /a HTTP/1.1\r\nHost: t\r\nX-Big: ", &"v".repeat(2000), "\r\n\r\n"].concat();
    assert_eq!(once(&s, big.as_bytes()).status, 431);
    // gigante e sem fim: servidor não acumula sem limite
    let mut c = s.conn();
    c.write_all(b"GET /a HTTP/1.1\r\nHost: t\r\nX-Big: ").unwrap();
    c.write_all("v".repeat(5000).as_bytes()).unwrap();
    assert_eq!(read_resp(&mut BufReader::new(c), false).status, 431);
    let mut many = String::from("GET /a HTTP/1.1\r\nHost: t\r\n");
    for i in 0..20 {
        many.push_str(&["X-", &i.to_string(), ": 1\r\n"].concat());
    }
    many.push_str("\r\n");
    assert_eq!(once(&s, many.as_bytes()).status, 431);
    s.stop();
}

#[test]
fn requisicao_lenta_leva_408() {
    let s = start_with(small()); // head_timeout = 300 ms
    let mut c = s.conn();
    c.write_all(b"GET /a HTTP/1.1\r\nHost: t\r\n").unwrap();
    // goteja um byte por vez; o prazo é total, não por leitura
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(80));
        if c.write_all(b"X").is_err() {
            break;
        }
    }
    let mut r = BufReader::new(c);
    assert_eq!(read_resp(&mut r, false).status, 408);
    // corpo que não chega
    let mut c = s.conn();
    c.write_all(b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 10\r\n\r\nabc").unwrap();
    assert_eq!(read_resp(&mut BufReader::new(c), false).status, 408);
    s.stop();
}

#[test]
fn conexao_ociosa_e_fechada_sem_resposta() {
    let s = start_with(small()); // idle_timeout = 400 ms
    let mut c = s.conn();
    let mut buf = Vec::new();
    c.read_to_end(&mut buf).unwrap();
    assert!(buf.is_empty());
    // keep-alive que não manda a segunda requisição
    let mut c = s.conn();
    c.write_all(b"GET /hits HTTP/1.1\r\nHost: t\r\n\r\n").unwrap();
    let mut r = BufReader::new(c);
    assert_eq!(read_resp(&mut r, false).status, 200);
    let mut rest = Vec::new();
    r.read_to_end(&mut rest).unwrap();
    assert!(rest.is_empty());
    s.stop();
}

#[test]
fn cliente_que_fecha_no_meio_nao_derruba_o_servidor() {
    let mut cfg = small();
    cfg.workers = 1; // uma só thread: se travasse ou morresse, o teste pegaria
    let s = start_with(cfg);
    for partial in [
        &b"GET /a HT"[..],
        b"POST /echo HTTP/1.1\r\nHost: t\r\nContent-Length: 100\r\n\r\nabc",
        b"POST /echo HTTP/1.1\r\nHost: t\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nab",
        b"",
    ] {
        let mut c = s.conn();
        c.write_all(partial).unwrap();
        drop(c);
    }
    // cliente que pede e fecha sem ler a resposta
    let mut c = s.conn();
    c.write_all(b"GET /api/x/lit HTTP/1.1\r\nHost: t\r\n\r\n").unwrap();
    drop(c);
    assert_eq!(get(&s, "/api/x/lit").text(), "lit");
    s.stop();
}

#[test]
fn cabecalhos_sem_diferenciar_maiusculas() {
    let s = start_with(small());
    let r = once(&s, b"GET /hdr HTTP/1.1\r\nhOsT: t\r\nx-TESTE:   valor  \r\nConnection: Close\r\n\r\n");
    assert_eq!(r.text(), "valor");
    assert_eq!(r.h("connection"), Some("close"));
    s.stop();
}

#[test]
fn pool_atende_conexoes_em_paralelo() {
    let mut cfg = small();
    cfg.workers = 4;
    cfg.idle_timeout = Duration::from_secs(2);
    let s = start_with(cfg);
    // 3 conexões keep-alive abertas ao mesmo tempo, uma quarta ainda é atendida
    let mut open = Vec::new();
    for _ in 0..3 {
        let mut c = s.conn();
        c.write_all(b"GET /hits HTTP/1.1\r\nHost: t\r\n\r\n").unwrap();
        let mut r = BufReader::new(c.try_clone().unwrap());
        assert_eq!(read_resp(&mut r, false).status, 200);
        open.push((c, r));
    }
    assert_eq!(get(&s, "/api/x/lit").text(), "lit");
    drop(open);
    s.stop();
}

#[test]
fn max_requests_fecha_a_conexao() {
    let mut cfg = small();
    cfg.max_requests = 2;
    let s = start_with(cfg);
    let mut c = s.conn();
    let mut r = BufReader::new(c.try_clone().unwrap());
    c.write_all(b"GET /hits HTTP/1.1\r\nHost: t\r\n\r\n").unwrap();
    assert_eq!(read_resp(&mut r, false).h("connection"), None);
    c.write_all(b"GET /hits HTTP/1.1\r\nHost: t\r\n\r\n").unwrap();
    assert_eq!(read_resp(&mut r, false).h("connection"), Some("close"));
    s.stop();
}

#[test]
fn router_sem_rede() {
    fn id(_: &(), _: &Request) -> Response {
        Response::new(200)
    }
    let r: Router<()> = Router::new()
        .route(Method::Get, "/", id)
        .route(Method::Get, "/a/{x}/c", id)
        .route(Method::Get, "/a/b/{y}", id)
        .route(Method::Post, "/a/b/{y}", id);
    let seg = |p: &str| Request::new(Method::Get, p).unwrap().segments;
    assert!(matches!(r.resolve(Method::Get, &seg("/")), Resolved::Found(_, p) if p.is_empty()));
    // empate em variáveis: o literal mais à esquerda vence
    match r.resolve(Method::Get, &seg("/a/b/c")) {
        Resolved::Found(_, p) => assert_eq!(p, vec![("y".to_string(), "c".to_string())]),
        _ => panic!(),
    }
    match r.resolve(Method::Get, &seg("/a/z/c")) {
        Resolved::Found(_, p) => assert_eq!(p, vec![("x".to_string(), "z".to_string())]),
        _ => panic!(),
    }
    assert!(matches!(r.resolve(Method::Get, &seg("/b")), Resolved::NotFound));
    assert!(matches!(r.resolve(Method::Head, &seg("/a/z/c")), Resolved::Found(..)));
    assert!(matches!(r.resolve(Method::Put, &seg("/a/b/q")), Resolved::NotAllowed(a) if a == "GET, HEAD, POST"));
}

#[test]
#[should_panic(expected = "rota duplicada")]
fn rota_duplicada_derruba_na_partida() {
    fn id(_: &(), _: &Request) -> Response {
        Response::new(200)
    }
    let _: Router<()> = Router::new().route(Method::Get, "/a/{x}", id).route(Method::Get, "/a/{y}", id);
}

#[test]
fn data_http() {
    let mut v = Vec::new();
    server::push_date(&mut v, 784_111_777);
    assert_eq!(String::from_utf8(v).unwrap(), "Sun, 06 Nov 1994 08:49:37 GMT");
    let mut v = Vec::new();
    server::push_date(&mut v, 951_782_400); // 2000-02-29
    assert_eq!(String::from_utf8(v).unwrap(), "Tue, 29 Feb 2000 00:00:00 GMT");
}

#[test]
fn parada_encerra_run() {
    let s = start_with(small());
    assert_eq!(get(&s, "/hits").status, 200);
    s.stop(); // join: se não voltasse, o teste travaria
}
