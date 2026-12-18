//! Servidor: pool fixo de threads, cada uma aceitando e atendendo uma conexão por vez
//! (keep-alive incluído), com prazos totais de leitura e limites rígidos.
//!
//! Handlers não podem entrar em pânico (o release usa `panic = "abort"`).

use super::request::{Method, Request};
use super::response::{reason, Response};
use super::router::{Resolved, Router};
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct Config {
    /// Número de threads (= conexões simultâneas atendidas).
    pub workers: usize,
    /// Corpo máximo (Content-Length ou soma dos chunks): acima disso, 413.
    pub max_body: usize,
    /// Linha de requisição: acima disso, 414.
    pub max_line: usize,
    /// Linha de requisição + cabeçalhos: acima disso, 431.
    pub max_head: usize,
    /// Quantidade de cabeçalhos: acima disso, 431.
    pub max_headers: usize,
    /// Prazo total para receber a requisição inteira depois do primeiro byte (cabeçalhos).
    pub head_timeout: Duration,
    /// Prazo total para receber o corpo.
    pub body_timeout: Duration,
    /// Espera pela próxima requisição numa conexão keep-alive (e pelo primeiro byte).
    pub idle_timeout: Duration,
    pub write_timeout: Duration,
    /// Depois de tantas requisições a conexão é fechada.
    pub max_requests: usize,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            workers: 4,
            max_body: 1 << 20,
            max_line: 8 * 1024,
            max_head: 16 * 1024,
            max_headers: 64,
            head_timeout: Duration::from_secs(10),
            body_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(5),
            write_timeout: Duration::from_secs(10),
            max_requests: 1000,
        }
    }
}

pub struct Server<S> {
    listener: TcpListener,
    state: Arc<S>,
    router: Router<S>,
    config: Config,
}

#[derive(Clone, Copy)]
enum Fail {
    /// Fecha sem responder (cliente sumiu, ocioso ou erro de E/S).
    Close,
    /// Responde com o status e fecha.
    Status(u16),
}

struct Parsed {
    req: Request,
    keep_alive: bool,
}

struct Conn {
    stream: TcpStream,
    buf: Vec<u8>,
}

impl<S: Send + Sync> Server<S> {
    pub fn bind(addr: &str, config: Config, state: Arc<S>, router: Router<S>) -> std::io::Result<Server<S>> {
        let listener = TcpListener::bind(addr)?;
        Ok(Server { listener, state, router, config })
    }

    pub fn local_addr(&self) -> std::io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Atende até `stop` ficar `true`. Bloqueia a thread chamadora. A parada acorda os workers
    /// com conexões vazias; conexões em andamento terminam no máximo em `idle_timeout`.
    pub fn run(&self, stop: &AtomicBool) {
        let n = self.config.workers.max(1);
        std::thread::scope(|sc| {
            for _ in 0..n {
                sc.spawn(|| self.worker(stop));
            }
            while !stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(20));
            }
            if let Ok(mut a) = self.listener.local_addr() {
                if a.ip().is_unspecified() {
                    a.set_ip(IpAddr::V4(Ipv4Addr::LOCALHOST));
                }
                for _ in 0..n {
                    let _ = TcpStream::connect_timeout(&a, Duration::from_secs(1));
                }
            }
        });
    }

    fn worker(&self, stop: &AtomicBool) {
        loop {
            match self.listener.accept() {
                Ok((s, _)) => {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    self.serve_conn(s, stop);
                }
                Err(_) => {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }

    fn serve_conn(&self, stream: TcpStream, stop: &AtomicBool) {
        let cfg = &self.config;
        let _ = stream.set_nodelay(true);
        let _ = stream.set_write_timeout(Some(cfg.write_timeout));
        let mut c = Conn { stream, buf: Vec::with_capacity(2048) };
        let mut served = 0usize;
        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let Parsed { mut req, keep_alive } = match c.read_request(cfg) {
                Ok(p) => p,
                Err(Fail::Close) => break,
                Err(Fail::Status(code)) => {
                    let _ = c.write(&Response::new(code), 1, false, false);
                    c.linger();
                    return;
                }
            };
            served += 1;
            let keep = keep_alive && served < cfg.max_requests && !stop.load(Ordering::Relaxed);
            let resp = match self.router.resolve(req.method, &req.segments) {
                Resolved::Found(h, params) => {
                    req.params = params;
                    h(&self.state, &req)
                }
                Resolved::NotFound => match self.router.not_found {
                    Some(h) => h(&self.state, &req),
                    None => Response::new(404),
                },
                Resolved::NotAllowed(allow) => {
                    let r = match self.router.not_allowed {
                        Some(h) => h(&self.state, &req),
                        None => Response::new(405),
                    };
                    r.header("Allow", &allow)
                }
            };
            let head_only = req.method == Method::Head;
            if c.write(&resp, req.version_minor, keep, head_only).is_err() || !keep {
                if keep {
                    return;
                }
                c.linger();
                return;
            }
        }
        let _ = c.stream.shutdown(Shutdown::Both);
    }
}

impl Conn {
    /// Lê mais bytes até `deadline`. `on_timeout` diz o que fazer se o prazo estourar.
    fn fill(&mut self, deadline: Instant, on_timeout: Fail) -> Result<(), Fail> {
        let now = Instant::now();
        if now >= deadline {
            return Err(on_timeout);
        }
        if self.stream.set_read_timeout(Some(deadline - now)).is_err() {
            return Err(Fail::Close);
        }
        let mut tmp = [0u8; 8192];
        match self.stream.read(&mut tmp) {
            Ok(0) => Err(Fail::Close),
            Ok(n) => {
                self.buf.extend_from_slice(&tmp[..n]);
                Ok(())
            }
            Err(e) => match e.kind() {
                ErrorKind::WouldBlock | ErrorKind::TimedOut => Err(on_timeout),
                ErrorKind::Interrupted => Ok(()),
                _ => Err(Fail::Close),
            },
        }
    }

    fn ensure(&mut self, len: usize, deadline: Instant) -> Result<(), Fail> {
        while self.buf.len() < len {
            self.fill(deadline, Fail::Status(408))?;
        }
        Ok(())
    }

    /// Garante um CRLF em `buf[from..]` (dentro de `limit` bytes) e devolve o índice do `\r`.
    fn line(&mut self, from: usize, limit: usize, deadline: Instant) -> Result<usize, Fail> {
        let mut scan = from;
        loop {
            if let Some(i) = find(&self.buf[scan..], b"\r\n") {
                return Ok(scan + i);
            }
            if self.buf.len() - from > limit {
                return Err(Fail::Status(400));
            }
            scan = self.buf.len().saturating_sub(1).max(from);
            self.fill(deadline, Fail::Status(408))?;
        }
    }

    fn read_request(&mut self, cfg: &Config) -> Result<Parsed, Fail> {
        // Tolera CRLF sobrando antes da linha de requisição.
        while self.buf.starts_with(b"\r\n") {
            self.buf.drain(..2);
        }
        if self.buf.is_empty() {
            let idle = Instant::now() + cfg.idle_timeout;
            while self.buf.is_empty() || self.buf == b"\r" {
                self.fill(idle, Fail::Close)?;
                while self.buf.starts_with(b"\r\n") {
                    self.buf.drain(..2);
                }
            }
        }
        let head_deadline = Instant::now() + cfg.head_timeout;
        let end = loop {
            if let Some(i) = find(&self.buf, b"\r\n\r\n") {
                break i;
            }
            match self.buf.iter().position(|&b| b == b'\n') {
                Some(p) if p > cfg.max_line => return Err(Fail::Status(414)),
                None if self.buf.len() > cfg.max_line => return Err(Fail::Status(414)),
                _ => {}
            }
            if self.buf.len() > cfg.max_head {
                return Err(Fail::Status(431));
            }
            self.fill(head_deadline, Fail::Status(408))?;
        };
        if self.buf.iter().position(|&b| b == b'\n').is_some_and(|p| p > cfg.max_line) {
            return Err(Fail::Status(414));
        }
        if end > cfg.max_head {
            return Err(Fail::Status(431));
        }
        let head_len = end + 4;
        let (mut req, keep_default, framing, expect) = parse_head(&self.buf[..end + 2], cfg)?;

        // Corpo
        let body_deadline = Instant::now() + cfg.body_timeout;
        let (body, consumed) = match framing {
            Framing::None => (Vec::new(), head_len),
            Framing::Length(n) => {
                if n > cfg.max_body as u64 {
                    return Err(Fail::Status(413));
                }
                let n = n as usize;
                if expect && n > 0 && self.buf.len() == head_len {
                    self.stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").map_err(|_| Fail::Close)?;
                }
                self.ensure(head_len + n, body_deadline)?;
                (self.buf[head_len..head_len + n].to_vec(), head_len + n)
            }
            Framing::Chunked => {
                if expect && self.buf.len() == head_len {
                    self.stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").map_err(|_| Fail::Close)?;
                }
                self.read_chunked(head_len, cfg, body_deadline)?
            }
        };
        self.buf.drain(..consumed);
        req.body = body;
        Ok(Parsed { req, keep_alive: keep_default })
    }

    fn read_chunked(&mut self, mut pos: usize, cfg: &Config, deadline: Instant) -> Result<(Vec<u8>, usize), Fail> {
        let mut body = Vec::new();
        loop {
            let e = self.line(pos, 1024, deadline)?;
            let size = parse_chunk_size(&self.buf[pos..e])?;
            pos = e + 2;
            if size == 0 {
                // trailers: ignorados, até a linha vazia
                let mut total = 0usize;
                loop {
                    let e = self.line(pos, 8192, deadline)?;
                    let empty = e == pos;
                    total += e - pos + 2;
                    pos = e + 2;
                    if empty {
                        return Ok((body, pos));
                    }
                    if total > 8192 {
                        return Err(Fail::Status(431));
                    }
                }
            }
            if size > (cfg.max_body - body.len()) as u64 {
                return Err(Fail::Status(413));
            }
            let size = size as usize;
            self.ensure(pos + size + 2, deadline)?;
            if &self.buf[pos + size..pos + size + 2] != b"\r\n" {
                return Err(Fail::Status(400));
            }
            body.extend_from_slice(&self.buf[pos..pos + size]);
            pos += size + 2;
        }
    }

    fn write(&mut self, r: &Response, minor: u8, keep: bool, head_only: bool) -> std::io::Result<()> {
        let no_body = r.status == 204 || r.status == 304 || r.status < 200;
        let mut out = Vec::with_capacity(256 + if head_only || no_body { 0 } else { r.body.len() });
        out.extend_from_slice(b"HTTP/1.1 ");
        push_u64(&mut out, r.status as u64);
        out.push(b' ');
        out.extend_from_slice(reason(r.status).as_bytes());
        out.extend_from_slice(b"\r\n");
        for (k, v) in &r.headers {
            if k.eq_ignore_ascii_case("content-length")
                || k.eq_ignore_ascii_case("transfer-encoding")
                || k.eq_ignore_ascii_case("connection")
            {
                continue;
            }
            push_clean(&mut out, k);
            out.extend_from_slice(b": ");
            push_clean(&mut out, v);
            out.extend_from_slice(b"\r\n");
        }
        out.extend_from_slice(b"Date: ");
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        push_date(&mut out, secs);
        out.extend_from_slice(b"\r\n");
        if !no_body {
            out.extend_from_slice(b"Content-Length: ");
            push_u64(&mut out, r.body.len() as u64);
            out.extend_from_slice(b"\r\n");
        }
        if !keep {
            out.extend_from_slice(b"Connection: close\r\n");
        } else if minor == 0 {
            out.extend_from_slice(b"Connection: keep-alive\r\n");
        }
        out.extend_from_slice(b"\r\n");
        if !head_only && !no_body {
            out.extend_from_slice(&r.body);
        }
        self.stream.write_all(&out)?;
        self.stream.flush()
    }

    /// Fecha com elegância: encerra a escrita e descarta o que o cliente ainda mandar por um
    /// instante, para o fechamento não virar RST e engolir a resposta de erro.
    fn linger(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Write);
        let end = Instant::now() + Duration::from_millis(300);
        let mut tmp = [0u8; 4096];
        let mut left = 1usize << 20;
        while left > 0 {
            let now = Instant::now();
            if now >= end || self.stream.set_read_timeout(Some(end - now)).is_err() {
                break;
            }
            match self.stream.read(&mut tmp) {
                Ok(0) | Err(_) => break,
                Ok(n) => left = left.saturating_sub(n),
            }
        }
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

enum Framing {
    None,
    Length(u64),
    Chunked,
}

fn parse_chunk_size(line: &[u8]) -> Result<u64, Fail> {
    let hex = match line.iter().position(|&b| b == b';') {
        Some(i) => &line[..i],
        None => line,
    };
    if hex.is_empty() || hex.len() > 16 {
        return Err(Fail::Status(400));
    }
    let mut v = 0u64;
    for &b in hex {
        let d = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => return Err(Fail::Status(400)),
        };
        v = v << 4 | d as u64;
    }
    Ok(v)
}

fn is_tchar(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}

/// `head` vai da linha de requisição até o CRLF do último cabeçalho (inclusive).
/// Devolve a requisição, se a conexão segue aberta, o enquadramento do corpo e `Expect: 100-continue`.
fn parse_head(head: &[u8], cfg: &Config) -> Result<(Request, bool, Framing, bool), Fail> {
    let bad = Fail::Status(400);
    let mut lines = head.split(|&b| b == b'\n');
    let mut next = || -> Result<Option<&[u8]>, Fail> {
        match lines.next() {
            Some([]) | None => Ok(None),
            Some(l) => match l.split_last() {
                Some((b'\r', rest)) if !rest.contains(&b'\r') && !rest.contains(&0) => Ok(Some(rest)),
                _ => Err(Fail::Status(400)),
            },
        }
    };
    let line = next()?.ok_or(bad)?;
    let mut parts = line.split(|&b| b == b' ');
    let (m, t, v) = match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(m), Some(t), Some(v), None) if !m.is_empty() && !t.is_empty() => (m, t, v),
        _ => return Err(bad),
    };
    let minor = match v {
        b"HTTP/1.1" => 1,
        b"HTTP/1.0" => 0,
        _ if v.starts_with(b"HTTP/") => return Err(Fail::Status(505)),
        _ => return Err(bad),
    };
    let method = match Method::parse(m) {
        Some(m) => m,
        None if m.iter().all(|&b| is_tchar(b)) => return Err(Fail::Status(501)),
        None => return Err(bad),
    };
    if t.iter().any(|&b| b <= 0x20 || b >= 0x7f) {
        return Err(bad);
    }
    let target = std::str::from_utf8(t).map_err(|_| bad)?;
    let mut req = Request::new(method, target).ok_or(bad)?;
    req.version_minor = minor;

    let mut cl: Option<u64> = None;
    let mut te_chunked = false;
    let mut te_other = false;
    let mut expect = false;
    let mut conn_close = false;
    let mut conn_keep = false;
    let mut hosts = 0;
    while let Some(l) = next()? {
        if req.headers.len() >= cfg.max_headers {
            return Err(Fail::Status(431));
        }
        let colon = l.iter().position(|&b| b == b':').ok_or(bad)?;
        let name = &l[..colon];
        if name.is_empty() || !name.iter().all(|&b| is_tchar(b)) {
            return Err(bad); // inclui obs-fold, espaço antes dos dois pontos e linha sem nome
        }
        let raw = &l[colon + 1..];
        let value = trim_ows(raw);
        if value.iter().any(|&b| (b < 0x20 && b != b'\t') || b == 0x7f) {
            return Err(bad);
        }
        let name = String::from_utf8_lossy(name).to_ascii_lowercase();
        let value = String::from_utf8(value.to_vec()).map_err(|_| bad)?;
        match name.as_str() {
            "content-length" => {
                if value.is_empty() || value.len() > 19 || !value.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(bad);
                }
                let n: u64 = value.parse().map_err(|_| bad)?;
                if cl.is_some_and(|c| c != n) {
                    return Err(bad);
                }
                cl = Some(n);
            }
            "transfer-encoding" => {
                if value.eq_ignore_ascii_case("chunked") && !te_chunked {
                    te_chunked = true;
                } else {
                    te_other = true;
                }
            }
            "expect" => {
                if value.eq_ignore_ascii_case("100-continue") {
                    expect = true;
                } else {
                    return Err(Fail::Status(417));
                }
            }
            "connection" => {
                for tok in value.split(',') {
                    let tok = tok.trim();
                    conn_close |= tok.eq_ignore_ascii_case("close");
                    conn_keep |= tok.eq_ignore_ascii_case("keep-alive");
                }
            }
            "host" => hosts += 1,
            _ => {}
        }
        req.headers.push((name, value));
    }
    if (minor == 1 && hosts != 1) || hosts > 1 {
        return Err(bad);
    }
    let framing = if te_chunked || te_other {
        if cl.is_some() || minor == 0 {
            return Err(bad); // CL + TE: contrabando de requisição
        }
        if te_other {
            return Err(Fail::Status(501));
        }
        Framing::Chunked
    } else if let Some(n) = cl {
        Framing::Length(n)
    } else {
        Framing::None
    };
    let keep = if minor == 1 { !conn_close } else { conn_keep && !conn_close };
    Ok((req, keep, framing, expect && minor == 1))
}

fn trim_ows(mut s: &[u8]) -> &[u8] {
    while let [b' ' | b'\t', rest @ ..] = s {
        s = rest;
    }
    while let [rest @ .., b' ' | b'\t'] = s {
        s = rest;
    }
    s
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

fn push_u64(out: &mut Vec<u8>, mut v: u64) {
    let mut tmp = [0u8; 20];
    let mut i = tmp.len();
    loop {
        i -= 1;
        tmp[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    out.extend_from_slice(&tmp[i..]);
}

fn push2(out: &mut Vec<u8>, v: u64) {
    out.push(b'0' + (v / 10) as u8);
    out.push(b'0' + (v % 10) as u8);
}

/// Copia trocando CR, LF e NUL por espaço (evita divisão de resposta).
fn push_clean(out: &mut Vec<u8>, s: &str) {
    for &b in s.as_bytes() {
        out.push(if b == b'\r' || b == b'\n' || b == 0 { b' ' } else { b });
    }
}

/// Data IMF-fixdate (`Sun, 06 Nov 1994 08:49:37 GMT`), calendário civil de Hinnant.
pub(crate) fn push_date(out: &mut Vec<u8>, secs: u64) {
    const WD: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MO: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u64;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    out.extend_from_slice(WD[((days + 4).rem_euclid(7)) as usize].as_bytes());
    out.extend_from_slice(b", ");
    push2(out, d);
    out.push(b' ');
    out.extend_from_slice(MO[(m - 1) as usize].as_bytes());
    out.push(b' ');
    push_u64(out, y as u64);
    out.push(b' ');
    push2(out, rem / 3600);
    out.push(b':');
    push2(out, rem % 3600 / 60);
    out.push(b':');
    push2(out, rem % 60);
    out.extend_from_slice(b" GMT");
}
