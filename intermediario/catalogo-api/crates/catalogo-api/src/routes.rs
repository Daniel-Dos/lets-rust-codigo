//! Handlers HTTP do catálogo, saúde, autenticação e métricas.

use std::str::FromStr;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use catalogo_core::{Item, NovoItem, NovoUsuario, Papel};

use crate::auth::{self, Autenticado};
use crate::db;
use crate::dto::{LoginRequest, LoginResponse, NovoUsuarioRequest, UsuarioResponse};
use crate::error::ApiError;
use crate::messaging;
use crate::state::AppState;
use crate::telemetry;

/// Assinatura única da listagem atual (sem filtros).
const ASSINATURA_LISTA: &str = "todos";

/// Monta o `Router` das rotas da API.
pub fn router(estado: AppState) -> Router {
    Router::new()
        .route("/health/live", get(vivo))
        .route("/health/ready", get(pronto))
        .route("/metrics", get(metricas))
        .route("/auth/login", post(login))
        .route("/usuarios", post(criar_usuario))
        .route("/itens", get(listar_itens).post(criar_item))
        .route(
            "/itens/{id}",
            get(buscar_item).put(atualizar_item).delete(remover_item),
        )
        .fallback(rota_nao_encontrada)
        .with_state(estado)
}

async fn vivo() -> &'static str {
    "ok"
}

async fn pronto(State(estado): State<AppState>) -> impl IntoResponse {
    let banco = db::disponivel(&estado.pool).await;
    let broker = messaging::rabbitmq_disponivel(estado.config.rabbitmq_url()).await;
    if banco && broker {
        (StatusCode::OK, "ok")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "indisponivel")
    }
}

async fn metricas(State(estado): State<AppState>, auth: Autenticado) -> Result<Response, ApiError> {
    auth.exigir_admin()?;
    let cabecalho = [(
        header::CONTENT_TYPE,
        "text/plain; version=0.0.4; charset=utf-8",
    )];
    Ok((cabecalho, estado.metricas.render()).into_response())
}

async fn listar_itens(State(estado): State<AppState>) -> Result<Json<Vec<Item>>, ApiError> {
    if let Some(itens) = estado.cache.obter_lista(ASSINATURA_LISTA).await {
        return Ok(Json(itens));
    }
    let itens = estado.repo.listar_itens().await?;
    estado.cache.guardar_lista(ASSINATURA_LISTA, &itens).await;
    Ok(Json(itens))
}

async fn buscar_item(
    State(estado): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Item>, ApiError> {
    if let Some(item) = estado.cache.obter_item(id).await {
        return Ok(Json(item));
    }
    let item = estado
        .repo
        .buscar_item(id)
        .await?
        .ok_or_else(|| ApiError::nao_encontrado("item"))?;
    estado.cache.guardar_item(&item).await;
    Ok(Json(item))
}

async fn criar_item(
    State(estado): State<AppState>,
    cabecalhos: HeaderMap,
    auth: Autenticado,
    payload: Result<Json<NovoItem>, JsonRejection>,
) -> Result<Response, ApiError> {
    auth.exigir_catalogo()?;
    let Json(novo) = payload?;
    novo.validar().map_err(ApiError::validacao)?;

    let correlacao = telemetry::request_id(&cabecalhos);
    let item = estado
        .repo
        .criar_item_com_evento(&novo, &correlacao)
        .await?;
    estado.cache.invalidar_item(item.id).await;
    estado.cache.invalidar_listas().await;

    let local = HeaderValue::from_str(&format!("/itens/{}", item.id)).map_err(ApiError::interno)?;
    Ok((StatusCode::CREATED, [(header::LOCATION, local)], Json(item)).into_response())
}

async fn atualizar_item(
    State(estado): State<AppState>,
    Path(id): Path<i64>,
    auth: Autenticado,
    payload: Result<Json<NovoItem>, JsonRejection>,
) -> Result<Json<Item>, ApiError> {
    auth.exigir_catalogo()?;
    let Json(novo) = payload?;
    novo.validar().map_err(ApiError::validacao)?;

    let item = estado
        .repo
        .atualizar_item(id, &novo)
        .await?
        .ok_or_else(|| ApiError::nao_encontrado("item"))?;
    estado.cache.invalidar_item(id).await;
    estado.cache.invalidar_listas().await;
    Ok(Json(item))
}

async fn remover_item(
    State(estado): State<AppState>,
    Path(id): Path<i64>,
    cabecalhos: HeaderMap,
    auth: Autenticado,
) -> Result<StatusCode, ApiError> {
    auth.exigir_catalogo()?;
    let correlacao = telemetry::request_id(&cabecalhos);
    let removido = estado.repo.remover_item_com_evento(id, &correlacao).await?;
    if removido.is_none() {
        return Err(ApiError::nao_encontrado("item"));
    }
    estado.cache.invalidar_item(id).await;
    estado.cache.invalidar_listas().await;
    Ok(StatusCode::NO_CONTENT)
}

async fn login(
    State(estado): State<AppState>,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Json<LoginResponse>, ApiError> {
    let Json(dados) = payload?;
    if dados.usuario.trim().is_empty() || dados.senha.is_empty() {
        return Err(ApiError::RequisicaoInvalida(
            "usuario e senha são obrigatórios".to_owned(),
        ));
    }

    let registro = estado
        .repo
        .buscar_usuario_por_login(dados.usuario.trim())
        .await?;

    let (papel, hash) = match registro {
        Some(usuario) => {
            let papel = Papel::from_str(&usuario.papel)
                .map_err(|_| ApiError::nao_autenticado("credenciais inválidas"))?;
            (papel, usuario.senha_hash)
        }
        None => {
            let senha = dados.senha.clone();
            let _ = tokio::task::spawn_blocking(move || {
                auth::verificar_senha(&senha, auth::hash_falso())
            })
            .await;
            return Err(ApiError::nao_autenticado("credenciais inválidas"));
        }
    };

    let senha = dados.senha.clone();
    let valido = tokio::task::spawn_blocking(move || auth::verificar_senha(&senha, &hash))
        .await
        .map_err(ApiError::interno)?;
    if !valido {
        return Err(ApiError::nao_autenticado("credenciais inválidas"));
    }

    let token = auth::emitir_token(&estado.config, dados.usuario.trim(), papel)?;
    Ok(Json(LoginResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in: estado.config.jwt_expiracao_segundos,
    }))
}

async fn criar_usuario(
    State(estado): State<AppState>,
    auth: Autenticado,
    payload: Result<Json<NovoUsuarioRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    auth.exigir_admin()?;
    let Json(dados) = payload?;
    let papel = Papel::from_str(dados.papel.trim()).map_err(ApiError::RequisicaoInvalida)?;
    let novo =
        NovoUsuario::novo(&dados.usuario, &dados.senha, papel).map_err(ApiError::validacao)?;

    let senha = novo.senha().to_owned();
    let hash = tokio::task::spawn_blocking(move || auth::gerar_hash(&senha))
        .await
        .map_err(ApiError::interno)??;
    let usuario = estado
        .repo
        .inserir_usuario(novo.usuario(), &hash, novo.papel())
        .await?;

    let corpo = UsuarioResponse {
        id: usuario.id,
        usuario: usuario.usuario.clone(),
        papel: usuario.papel.como_str().to_owned(),
    };
    let local =
        HeaderValue::from_str(&format!("/usuarios/{}", usuario.id)).map_err(ApiError::interno)?;
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, local)],
        Json(corpo),
    )
        .into_response())
}

async fn rota_nao_encontrada() -> ApiError {
    ApiError::rota_nao_encontrada()
}
