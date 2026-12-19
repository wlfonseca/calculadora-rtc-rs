//! Exemplo mínimo: `cargo run --example http_demo` e `curl localhost:8080/ola/mundo?x=1`.
use calculadora_rtc_rs::http::{Config, Method, Request, Response, Router, Server};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

fn ola(_: &(), r: &Request) -> Response {
    Response::new(200)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(r.param("nome").unwrap_or("").to_string())
}

fn main() {
    let router = Router::new().route(Method::Get, "/ola/{nome}", ola);
    let server = Server::bind("127.0.0.1:8080", Config::default(), Arc::new(()), router).unwrap();
    server.run(&AtomicBool::new(false));
}
