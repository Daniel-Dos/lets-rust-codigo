//! Crate de apoio mínimo do `catalogo-api` para compilar o composition root
//! mostrado nas aulas do módulo 5. As regras ficam no domínio, o serviço
//! depende da porta `ProdutoRepository` e `repo` traz o adapter Postgres.

pub mod api;
pub mod config;
pub mod dominio;
pub mod repo;
pub mod servico;
