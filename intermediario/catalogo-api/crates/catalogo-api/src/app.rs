//! Montagem do `Router` com rotas, middlewares e CORS.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::request_id::{PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;

use crate::error::ApiError;
use crate::routes;
use crate::state::AppState;
use crate::telemetry::{self, CABECALHO_REQUEST_ID, GeradorRequestId};

/// Tamanho máximo aceito no corpo das requisições (1 MiB).
const LIMITE_CORPO: usize = 1024 * 1024;

/// Monta o `Router` completo da aplicação.
pub fn router(estado: AppState) -> Router {
    let cors = if estado.config.cors_origens.is_empty() {
        CorsLayer::new()
    } else {
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(estado.config.cors_origens.clone()))
            .allow_methods([
                axum::http::Method::GET,
                axum::http::Method::POST,
                axum::http::Method::PUT,
                axum::http::Method::DELETE,
            ])
            .allow_headers([
                axum::http::header::AUTHORIZATION,
                axum::http::header::CONTENT_TYPE,
            ])
    };

    routes::router(estado)
        .layer(middleware::from_fn(telemetry::registrar_metricas))
        .layer(middleware::from_fn(telemetry::cabecalhos_seguranca))
        .layer(PropagateRequestIdLayer::new(CABECALHO_REQUEST_ID))
        .layer(SetRequestIdLayer::new(
            CABECALHO_REQUEST_ID,
            GeradorRequestId,
        ))
        .layer(cors)
        .layer(DefaultBodyLimit::max(LIMITE_CORPO))
        .layer(TraceLayer::new_for_http())
}

/// Fallback de rota inexistente, reaproveitado por testes.
pub async fn rota_nao_encontrada() -> ApiError {
    ApiError::rota_nao_encontrada()
}
