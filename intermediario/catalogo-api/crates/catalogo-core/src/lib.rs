//! Tipos de domínio, papéis e validação do catálogo.
//!
//! O crate não depende de HTTP, banco de dados, runtime async nem `serde`
//! além dos atributos dos DTOs de entrada e saída do contrato JSON.

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod validacao;

/// Tamanho máximo aceito para o nome de um item.
pub const TAMANHO_MAXIMO_NOME: usize = 120;
/// Tamanho mínimo do login de um usuário.
pub const TAMANHO_MINIMO_USUARIO: usize = 3;
/// Tamanho máximo do login de um usuário.
pub const TAMANHO_MAXIMO_USUARIO: usize = 60;
/// Tamanho mínimo da senha em texto puro.
pub const TAMANHO_MINIMO_SENHA: usize = 12;
/// Tamanho máximo da senha em texto puro.
pub const TAMANHO_MAXIMO_SENHA: usize = 128;

/// Item já persistido, com identificador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// Identificador único.
    pub id: i64,
    /// Nome do item.
    pub nome: String,
    /// Preço em centavos, sempre maior que zero.
    pub preco_centavos: i64,
}

/// Corpo aceito na criação e na atualização de um item.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NovoItem {
    /// Nome do item.
    pub nome: String,
    /// Preço em centavos.
    pub preco_centavos: i64,
}

/// Erro de validação de um campo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErroValidacao {
    /// Nome do campo no contrato JSON.
    pub campo: String,
    /// Mensagem legível para o cliente.
    pub mensagem: String,
}

/// Códigos de erro de validação usados nos testes e na documentação.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErroValidacaoItem {
    /// Nome vazio depois do trim.
    #[error("nome não pode ser vazio")]
    NomeVazio,
    /// Nome acima do limite.
    #[error("nome deve ter no máximo 120 caracteres")]
    NomeLongo,
    /// Preço menor ou igual a zero.
    #[error("preço deve ser maior que zero")]
    PrecoInvalido,
}

impl NovoItem {
    /// Cria um novo item com os campos informados.
    pub fn novo(nome: impl Into<String>, preco_centavos: i64) -> Self {
        Self {
            nome: nome.into(),
            preco_centavos,
        }
    }

    /// Valida todos os campos e devolve a lista completa de erros.
    pub fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
        crate::validar_campos! {
            "nome" => validar_nome(&self.nome),
            "precoCentavos" => validar_preco(self.preco_centavos),
        }
    }

    /// Remove espaços nas pontas antes de persistir.
    pub fn nome_normalizado(&self) -> String {
        self.nome.trim().to_owned()
    }
}

fn validar_nome(nome: &str) -> Result<(), String> {
    let limpo = nome.trim();
    if limpo.is_empty() {
        return Err(ErroValidacaoItem::NomeVazio.to_string());
    }
    if limpo.chars().count() > TAMANHO_MAXIMO_NOME {
        return Err(ErroValidacaoItem::NomeLongo.to_string());
    }
    Ok(())
}

fn validar_preco(preco_centavos: i64) -> Result<(), String> {
    if preco_centavos <= 0 {
        return Err(ErroValidacaoItem::PrecoInvalido.to_string());
    }
    Ok(())
}

/// Papel de um usuário na API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Papel {
    /// Administra usuários e pode gerenciar todo o catálogo.
    Admin,
    /// Gerencia o catálogo.
    Bibliotecario,
    /// Apenas consulta o catálogo.
    Leitor,
}

impl Papel {
    /// Representação textual estável usada no banco e no JWT.
    pub fn como_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Bibliotecario => "bibliotecario",
            Self::Leitor => "leitor",
        }
    }

    /// Indica se o papel pode criar, alterar ou remover itens.
    pub fn gerencia_catalogo(self) -> bool {
        matches!(self, Self::Admin | Self::Bibliotecario)
    }

    /// Indica se o papel pode gerenciar usuários e ler métricas.
    pub fn administra(self) -> bool {
        matches!(self, Self::Admin)
    }
}

impl std::fmt::Display for Papel {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.como_str())
    }
}

impl std::str::FromStr for Papel {
    type Err = String;

    fn from_str(valor: &str) -> Result<Self, Self::Err> {
        match valor {
            "admin" => Ok(Self::Admin),
            "bibliotecario" => Ok(Self::Bibliotecario),
            "leitor" => Ok(Self::Leitor),
            outro => Err(format!(
                "papel inválido: {outro}; use admin, bibliotecario ou leitor"
            )),
        }
    }
}

/// Usuário já persistido, sem dados de credencial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usuario {
    /// Identificador único.
    pub id: i64,
    /// Login usado no `POST /auth/login`.
    pub usuario: String,
    /// Papel que define o que o usuário pode fazer.
    pub papel: Papel,
}

/// Dados aceitos para criar um usuário.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NovoUsuario {
    usuario: String,
    senha: String,
    papel: Papel,
}

impl NovoUsuario {
    /// Valida login e senha de um novo usuário.
    pub fn novo(usuario: &str, senha: &str, papel: Papel) -> Result<Self, Vec<ErroValidacao>> {
        let usuario = usuario.trim();
        crate::validar_campos! {
            "usuario" => validar_usuario(usuario),
            "senha" => validar_senha(senha),
        }?;

        Ok(Self {
            usuario: usuario.to_owned(),
            senha: senha.to_owned(),
            papel,
        })
    }

    /// Login validado.
    pub fn usuario(&self) -> &str {
        &self.usuario
    }

    /// Senha em texto puro, usada apenas para gerar o hash.
    pub fn senha(&self) -> &str {
        &self.senha
    }

    /// Papel atribuído ao usuário.
    pub fn papel(&self) -> Papel {
        self.papel
    }
}

fn validar_usuario(usuario: &str) -> Result<(), String> {
    let tamanho = usuario.chars().count();
    if !(TAMANHO_MINIMO_USUARIO..=TAMANHO_MAXIMO_USUARIO).contains(&tamanho) {
        return Err(format!(
            "deve ter entre {TAMANHO_MINIMO_USUARIO} e {TAMANHO_MAXIMO_USUARIO} caracteres"
        ));
    }
    if !usuario.chars().all(|caractere| {
        caractere.is_ascii_lowercase()
            || caractere.is_ascii_digit()
            || matches!(caractere, '.' | '_' | '-')
    }) {
        return Err(
            "deve conter apenas letras minúsculas, dígitos, ponto, hífen ou sublinhado".to_owned(),
        );
    }
    Ok(())
}

fn validar_senha(senha: &str) -> Result<(), String> {
    let tamanho = senha.chars().count();
    if !(TAMANHO_MINIMO_SENHA..=TAMANHO_MAXIMO_SENHA).contains(&tamanho) {
        return Err(format!(
            "deve ter entre {TAMANHO_MINIMO_SENHA} e {TAMANHO_MAXIMO_SENHA} caracteres"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{ErroValidacaoItem, NovoItem, NovoUsuario, Papel};

    #[test]
    fn item_aceita_campos_validos() {
        assert!(NovoItem::novo("Café", 1090).validar().is_ok());
    }

    #[test]
    fn item_acumula_erros() {
        let erros = NovoItem::novo("   ", 0).validar().expect_err("inválido");
        assert_eq!(erros.len(), 2);
        assert_eq!(erros[0].campo, "nome");
        assert_eq!(erros[1].campo, "precoCentavos");
    }

    #[test]
    fn nome_longo_usa_variante_estavel() {
        let nome = "a".repeat(121);
        let erro = super::validar_nome(&nome).expect_err("longo");
        assert_eq!(erro, ErroValidacaoItem::NomeLongo.to_string());
    }

    #[test]
    fn papel_converte_ida_e_volta() {
        for papel in [Papel::Admin, Papel::Bibliotecario, Papel::Leitor] {
            assert_eq!(papel.como_str().parse::<Papel>(), Ok(papel));
        }
        assert!(Papel::Admin.administra());
        assert!(Papel::Bibliotecario.gerencia_catalogo());
        assert!(!Papel::Leitor.gerencia_catalogo());
    }

    #[test]
    fn usuario_valida_login_e_senha() {
        let novo = NovoUsuario::novo("ana.silva", "senha-forte-123", Papel::Leitor)
            .expect("usuário válido");
        assert_eq!(novo.usuario(), "ana.silva");
        assert!(NovoUsuario::novo("A", "curta", Papel::Admin).is_err());
    }
}
