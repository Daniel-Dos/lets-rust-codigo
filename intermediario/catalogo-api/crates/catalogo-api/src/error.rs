//! Conversão de erros em respostas HTTP no formato Problem Details (RFC 9457).

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use catalogo_core::ErroValidacao;
use serde::Serialize;
use thiserror::Error;
use tracing::error;

use crate::repo::ErroRepositorio;

/// Prefixo dos tipos de problema publicados pela API.
const BASE_PROBLEMA: &str = "https://lets-rust.dev/problemas";

/// Corpo de erro no formato Problem Details (RFC 9457).
#[derive(Debug, Serialize)]
pub struct ProblemDetails {
    /// URI que identifica o tipo do problema.
    #[serde(rename = "type")]
    pub tipo: String,
    /// Título curto legível.
    pub title: String,
    /// Código HTTP.
    pub status: u16,
    /// Detalhe legível sem dados sensíveis.
    pub detail: String,
}

/// Erros que a camada HTTP sabe traduzir para respostas Problem Details.
#[derive(Debug, Error)]
pub enum ApiError {
    /// Recurso inexistente (404).
    #[error("recurso não encontrado")]
    NaoEncontrado {
        /// Nome do recurso consultado.
        recurso: &'static str,
    },
    /// Conflito com o estado atual (409).
    #[error("conflito: {0}")]
    Conflito(String),
    /// Regra de negócio violada (422).
    #[error("dados inválidos")]
    Validacao(Vec<ErroValidacao>),
    /// Requisição malformada (400).
    #[error("requisição inválida: {0}")]
    RequisicaoInvalida(String),
    /// Token ausente ou inválido (401).
    #[error("não autenticado: {0}")]
    NaoAutenticado(String),
    /// Papel insuficiente (403).
    #[error("acesso negado")]
    Proibido,
    /// JSON recusado pelo `axum` (400/415/422).
    #[error(transparent)]
    Json(#[from] JsonRejection),
    /// Falha de banco (500, 404, 409 ou 503).
    #[error(transparent)]
    Banco(ErroRepositorio),
    /// Falha interna já registrada em log (500).
    #[error("erro interno")]
    Interno,
}

impl ApiError {
    /// Erro de validação a partir de uma lista de campos.
    pub fn validacao(erros: Vec<ErroValidacao>) -> Self {
        Self::Validacao(erros)
    }

    /// Recurso não encontrado.
    pub fn nao_encontrado(recurso: &'static str) -> Self {
        Self::NaoEncontrado { recurso }
    }

    /// Token ausente ou inválido.
    pub fn nao_autenticado(detalhe: impl Into<String>) -> Self {
        Self::NaoAutenticado(detalhe.into())
    }

    /// Papel insuficiente.
    pub fn proibido() -> Self {
        Self::Proibido
    }

    /// Rota inexistente.
    pub fn rota_nao_encontrada() -> Self {
        Self::NaoEncontrado { recurso: "rota" }
    }

    /// Falha interna: registra o motivo em log e devolve a mensagem genérica.
    pub fn interno(motivo: impl std::fmt::Display) -> Self {
        error!(%motivo, "erro interno");
        Self::Interno
    }

    /// Converte um erro de banco em `ApiError` sem expor detalhes.
    fn do_banco(erro: ErroRepositorio) -> Self {
        match &erro {
            ErroRepositorio::Unico => Self::Conflito("registro já existe".to_owned()),
            ErroRepositorio::NaoEncontrado => Self::nao_encontrado("registro"),
            ErroRepositorio::Banco(sqlx::Error::RowNotFound) => Self::nao_encontrado("registro"),
            ErroRepositorio::Banco(sqlx::Error::PoolTimedOut) => {
                error!(%erro, "tempo esgotado ao obter conexão do pool");
                Self::Interno
            }
            _ => Self::interno(erro),
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            Self::NaoEncontrado { .. } => StatusCode::NOT_FOUND,
            Self::Conflito(_) => StatusCode::CONFLICT,
            Self::Validacao(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::RequisicaoInvalida(_) => StatusCode::BAD_REQUEST,
            Self::NaoAutenticado(_) => StatusCode::UNAUTHORIZED,
            Self::Proibido => StatusCode::FORBIDDEN,
            Self::Json(rejeicao) => rejeicao.status(),
            Self::Banco(erro) => match erro {
                ErroRepositorio::Unico => StatusCode::CONFLICT,
                ErroRepositorio::NaoEncontrado => StatusCode::NOT_FOUND,
                ErroRepositorio::Banco(sqlx::Error::RowNotFound) => StatusCode::NOT_FOUND,
                ErroRepositorio::Banco(sqlx::Error::PoolTimedOut) => {
                    StatusCode::SERVICE_UNAVAILABLE
                }
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            Self::Interno => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn title(&self) -> &'static str {
        match self.status() {
            StatusCode::BAD_REQUEST => "Requisição inválida",
            StatusCode::UNAUTHORIZED => "Não autenticado",
            StatusCode::FORBIDDEN => "Acesso negado",
            StatusCode::NOT_FOUND => "Não encontrado",
            StatusCode::CONFLICT => "Conflito",
            StatusCode::UNSUPPORTED_MEDIA_TYPE => "Mídia não suportada",
            StatusCode::UNPROCESSABLE_ENTITY => "Validação falhou",
            StatusCode::SERVICE_UNAVAILABLE => "Serviço indisponível",
            _ => "Erro interno",
        }
    }

    fn detail(&self) -> String {
        match self {
            Self::NaoEncontrado { recurso } => format!("{recurso} não encontrado"),
            Self::Conflito(mensagem) => mensagem.clone(),
            Self::Validacao(erros) => erros
                .iter()
                .map(|erro| format!("{}: {}", erro.campo, erro.mensagem))
                .collect::<Vec<_>>()
                .join("; "),
            Self::RequisicaoInvalida(mensagem) => mensagem.clone(),
            Self::NaoAutenticado(mensagem) => mensagem.clone(),
            Self::Proibido => "papel insuficiente para esta operação".to_owned(),
            Self::Json(rejeicao) => rejeicao.body_text(),
            Self::Banco(erro) => match erro {
                ErroRepositorio::Unico => "já existe um registro com esse valor".to_owned(),
                ErroRepositorio::NaoEncontrado => "registro não encontrado".to_owned(),
                ErroRepositorio::Banco(sqlx::Error::RowNotFound) => {
                    "registro não encontrado".to_owned()
                }
                ErroRepositorio::Banco(sqlx::Error::PoolTimedOut) => {
                    "tempo esgotado ao obter conexão do pool".to_owned()
                }
                ErroRepositorio::Banco(_) => {
                    "erro interno; consulte os logs do servidor".to_owned()
                }
            },
            Self::Interno => "erro interno; consulte os logs do servidor".to_owned(),
        }
    }
}

impl From<ErroRepositorio> for ApiError {
    fn from(erro: ErroRepositorio) -> Self {
        Self::do_banco(erro)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        let problema = ProblemDetails {
            tipo: format!("{BASE_PROBLEMA}/{}", status.as_u16()),
            title: self.title().to_owned(),
            status: status.as_u16(),
            detail: self.detail(),
        };

        (
            status,
            [(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/problem+json"),
            )],
            Json(problema),
        )
            .into_response()
    }
}
