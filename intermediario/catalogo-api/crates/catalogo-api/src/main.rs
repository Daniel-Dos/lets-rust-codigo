//! Binário da API: composição das peças e ciclo de vida da aplicação.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use catalogo_api::{
    app, auth, cache::Cache, config::Config, db, messaging, repo::Repo, state::AppState, telemetry,
};
use catalogo_core::Papel;
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let config = Arc::new(Config::do_ambiente()?);
    telemetry::iniciar(&config)?;

    let pool = db::conectar(&config).await?;
    let metricas = telemetry::Metricas::global()?;
    let repo = Repo::novo(pool.clone());

    iniciar_admin(&repo, &config).await?;

    let cache = Cache::novo(config.redis_url(), &config.cache_prefixo);
    if cache.ativo() {
        tracing::info!(prefixo = %cache.prefixo(), "cache Redis configurado");
    } else {
        tracing::info!("cache Redis desativado (REDIS_URL ausente)");
    }

    let estado = AppState::novo(repo, pool.clone(), cache, Arc::clone(&config), metricas);
    let aplicacao = app::router(estado);

    let token = CancellationToken::new();
    let workers = messaging::iniciar_workers(pool.clone(), Arc::clone(&config), token.clone());

    let ouvinte = tokio::net::TcpListener::bind(config.endereco)
        .await
        .with_context(|| format!("não foi possível escutar em {}", config.endereco))?;
    tracing::info!(
        endereco = %config.endereco,
        ambiente = ?config.ambiente,
        "catalogo-api iniciada"
    );

    let resultado = axum::serve(ouvinte, aplicacao)
        .with_graceful_shutdown(telemetry::desligamento_ordenado())
        .await
        .context("falha ao servir HTTP");

    token.cancel();
    let _ = tokio::time::timeout(Duration::from_secs(5), workers).await;
    let _ = tokio::time::timeout(Duration::from_secs(5), pool.close()).await;
    tracing::info!("servidor encerrado");
    resultado?;
    Ok(())
}

async fn iniciar_admin(repo: &Repo, config: &Config) -> Result<()> {
    if repo.contar_usuarios().await? > 0 {
        return Ok(());
    }
    let (Some(usuario), Some(senha)) = (config.admin_usuario.as_deref(), config.admin_senha())
    else {
        tracing::warn!("sem usuários e sem ADMIN_USER/ADMIN_PASSWORD; nenhum admin criado");
        return Ok(());
    };
    let senha = senha.to_owned();
    let hash = tokio::task::spawn_blocking(move || auth::gerar_hash(&senha))
        .await
        .map_err(|erro| anyhow::anyhow!("falha no spawn_blocking: {erro}"))?
        .map_err(|erro| anyhow::anyhow!("falha ao gerar hash do admin: {erro}"))?;
    repo.inserir_usuario(usuario.trim(), &hash, Papel::Admin)
        .await?;
    tracing::info!(usuario, "admin inicial criado");
    Ok(())
}
