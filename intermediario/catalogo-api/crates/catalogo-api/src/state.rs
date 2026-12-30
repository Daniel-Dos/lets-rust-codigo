//! Estado compartilhado pelos handlers.

use std::sync::Arc;

use sqlx::PgPool;

use crate::cache::Cache;
use crate::config::Config;
use crate::repo::Repo;
use crate::telemetry::Metricas;

/// Estado clonável passado aos handlers pelo `axum`.
#[derive(Clone)]
pub struct AppState {
    /// Repositório com o SQL do catálogo.
    pub repo: Repo,
    /// Pool usado pelo health check de prontidão.
    pub pool: PgPool,
    /// Cache Redis opcional.
    pub cache: Cache,
    /// Configuração da aplicação.
    pub config: Arc<Config>,
    /// Registry Prometheus usado por `/metrics`.
    pub metricas: Metricas,
}

impl AppState {
    /// Monta o estado a partir das peças já inicializadas.
    pub fn novo(
        repo: Repo,
        pool: PgPool,
        cache: Cache,
        config: Arc<Config>,
        metricas: Metricas,
    ) -> Self {
        Self {
            repo,
            pool,
            cache,
            config,
            metricas,
        }
    }
}
