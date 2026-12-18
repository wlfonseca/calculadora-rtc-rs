//! Servidor HTTP/1.1 mínimo sobre `std::net`, sem dependências.
//!
//! Feito para rodar atrás do Caddy (que termina TLS) em imagem `scratch`.
//! Decisões e limites: `docs/decisoes.md`, seção HTTP.

mod request;
mod response;
mod router;
mod server;

#[cfg(test)]
mod tests;

pub use request::{Method, Request};
pub use response::{reason, Response};
pub use router::{Handler, Resolved, Router};
pub use server::{Config, Server};
