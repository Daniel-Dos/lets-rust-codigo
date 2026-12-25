//! Núcleo de domínio: não importa `axum`, `sqlx`, `serde` nem `config`.

use std::fmt;

use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Produto {
    pub sku: String,
    pub nome: String,
    pub preco_centavos: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroValidacao {
    SkuVazio,
    NomeVazio,
    PrecoInvalido,
}

impl ErroValidacao {
    pub fn campo(&self) -> &'static str {
        match self {
            Self::SkuVazio => "sku",
            Self::NomeVazio => "nome",
            Self::PrecoInvalido => "precoCentavos",
        }
    }
}

impl fmt::Display for ErroValidacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SkuVazio => write!(f, "sku não pode ser vazio"),
            Self::NomeVazio => write!(f, "nome não pode ser vazio"),
            Self::PrecoInvalido => write!(f, "preço deve ser maior que zero"),
        }
    }
}

impl std::error::Error for ErroValidacao {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NovoProduto {
    pub sku: String,
    pub nome: String,
    pub preco_centavos: i64,
}

impl NovoProduto {
    pub fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
        let mut erros = Vec::new();
        if self.sku.trim().is_empty() {
            erros.push(ErroValidacao::SkuVazio);
        }
        if self.nome.trim().is_empty() {
            erros.push(ErroValidacao::NomeVazio);
        }
        if self.preco_centavos <= 0 {
            erros.push(ErroValidacao::PrecoInvalido);
        }
        if erros.is_empty() { Ok(()) } else { Err(erros) }
    }

    pub fn em_produto(self) -> Result<Produto, Vec<ErroValidacao>> {
        self.validar()?;
        Ok(Produto {
            sku: self.sku,
            nome: self.nome,
            preco_centavos: self.preco_centavos,
        })
    }
}

#[derive(Debug)]
pub enum ErroRepositorio {
    Duplicado(String),
    Falha(String),
}

impl fmt::Display for ErroRepositorio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicado(sku) => write!(f, "sku duplicado: {sku}"),
            Self::Falha(mensagem) => write!(f, "falha no repositório: {mensagem}"),
        }
    }
}

impl std::error::Error for ErroRepositorio {}

/// Porta que o caso de uso conhece; o adapter concreto fica em `repo`.
#[async_trait]
pub trait ProdutoRepository: Send + Sync {
    async fn listar(&self) -> Result<Vec<Produto>, ErroRepositorio>;
    async fn inserir(&self, produto: Produto) -> Result<(), ErroRepositorio>;
}
