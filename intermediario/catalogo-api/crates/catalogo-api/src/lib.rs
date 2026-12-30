//! API HTTP do catálogo: esqueleto acumulativo da trilha intermediária.
//!
//! O crate separa domínio (`catalogo-core`), configuração, persistência
//! (`repo`), cache opcional (`cache`), mensageria (`messaging`), autenticação
//! (`auth`) e rotas (`routes`). O binário apenas compõe as peças.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod app;
pub mod auth;
pub mod cache;
pub mod config;
pub mod db;
pub mod dto;
pub mod error;
pub mod messaging;
pub mod repo;
pub mod routes;
pub mod state;
pub mod telemetry;
