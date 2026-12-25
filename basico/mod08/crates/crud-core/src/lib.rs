// crates/crud-core/src/lib.rs
// A biblioteca expõe tipos e funções, sem saber como o usuário interage.

pub mod dominio;
pub mod repositorio;

pub use dominio::Produto;
pub use repositorio::{ErroRepositorio, Repositorio};

// Adicionado no passo 4 do laboratório (feature opcional "store").
#[cfg(feature = "store")]
pub mod store;
