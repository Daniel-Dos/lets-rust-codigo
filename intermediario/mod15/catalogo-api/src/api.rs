use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;

use crate::dominio::{ErroValidacao, Produto};
use crate::servico::{ErroAplicacao, ServicoProdutos};

#[derive(Clone)]
pub struct AppState {
    pub servico: Arc<ServicoProdutos>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProdutoResposta {
    pub sku: String,
    pub nome: String,
    pub preco_centavos: i64,
}

impl From<Produto> for ProdutoResposta {
    fn from(produto: Produto) -> Self {
        Self {
            sku: produto.sku,
            nome: produto.nome,
            preco_centavos: produto.preco_centavos,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CampoInvalido {
    pub campo: &'static str,
    pub mensagem: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProblemDetails {
    #[serde(rename = "type")]
    pub tipo: &'static str,
    pub title: &'static str,
    pub status: u16,
    pub detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub erros: Vec<CampoInvalido>,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("dados inválidos")]
    Validacao(Vec<ErroValidacao>),
    #[error("produto não encontrado")]
    NaoEncontrado,
    #[error("conflito: {0}")]
    Conflito(String),
    #[error("erro interno")]
    Interno(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl From<ErroAplicacao> for ApiError {
    fn from(erro: ErroAplicacao) -> Self {
        match erro {
            ErroAplicacao::Validacao(erros) => Self::Validacao(erros),
            ErroAplicacao::NaoEncontrado(_) => Self::NaoEncontrado,
            ErroAplicacao::Conflito(motivo) => Self::Conflito(motivo),
            ErroAplicacao::Infraestrutura(mensagem) => {
                Self::Interno(Box::new(std::io::Error::other(mensagem)))
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, tipo, title, detail, erros) = match self {
            Self::Validacao(lista) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "https://lets-rust.dev/problems/validacao",
                "Dados inválidos",
                "um ou mais campos são inválidos".to_owned(),
                lista
                    .iter()
                    .map(|erro| CampoInvalido {
                        campo: erro.campo(),
                        mensagem: erro.to_string(),
                    })
                    .collect(),
            ),
            Self::NaoEncontrado => (
                StatusCode::NOT_FOUND,
                "https://lets-rust.dev/problems/nao-encontrado",
                "Não encontrado",
                "produto não existe".to_owned(),
                Vec::new(),
            ),
            Self::Conflito(motivo) => (
                StatusCode::CONFLICT,
                "https://lets-rust.dev/problems/conflito",
                "Conflito",
                motivo,
                Vec::new(),
            ),
            Self::Interno(erro) => {
                // A causa completa fica no log do servidor, nunca no corpo.
                tracing::error!(error = ?erro, "falha interna na API");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "https://lets-rust.dev/problems/interno",
                    "Erro interno",
                    "erro interno".to_owned(),
                    Vec::new(),
                )
            }
        };

        let corpo = ProblemDetails {
            tipo,
            title,
            status: status.as_u16(),
            detail,
            erros,
        };
        // RFC 9457 define o media type application/problem+json.
        let mut resposta = (status, Json(corpo)).into_response();
        resposta.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/problem+json"),
        );
        resposta
    }
}

pub async fn listar_produtos(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProdutoResposta>>, ApiError> {
    let produtos = state.servico.listar().await?;
    Ok(Json(
        produtos.into_iter().map(ProdutoResposta::from).collect(),
    ))
}
