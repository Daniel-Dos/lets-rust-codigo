//! DTOs serde da API, separados dos tipos de domínio onde faz sentido.

use serde::{Deserialize, Serialize};

/// Corpo aceito em `POST /auth/login`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    /// Login do usuário.
    pub usuario: String,
    /// Senha em texto puro.
    pub senha: String,
}

/// Resposta de `POST /auth/login`.
#[derive(Debug, Clone, Serialize)]
pub struct LoginResponse {
    /// Token JWT assinado com HS256.
    pub access_token: String,
    /// Esquema do header `Authorization`.
    pub token_type: &'static str,
    /// Validade do token em segundos.
    pub expires_in: u64,
}

/// Corpo aceito em `POST /usuarios`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NovoUsuarioRequest {
    /// Login desejado.
    pub usuario: String,
    /// Senha em texto puro.
    pub senha: String,
    /// Papel: `admin`, `bibliotecario` ou `leitor`.
    pub papel: String,
}

/// Usuário devolvido pela API, sem hash de senha.
#[derive(Debug, Clone, Serialize)]
pub struct UsuarioResponse {
    /// Identificador único.
    pub id: i64,
    /// Login.
    pub usuario: String,
    /// Papel textual.
    pub papel: String,
}
