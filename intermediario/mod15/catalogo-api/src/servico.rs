use std::fmt;
use std::sync::Arc;

use crate::dominio::{
    ErroRepositorio, ErroValidacao, NovoProduto, Produto, ProdutoRepository,
};

#[derive(Debug)]
pub enum ErroAplicacao {
    Validacao(Vec<ErroValidacao>),
    NaoEncontrado(String),
    Conflito(String),
    Infraestrutura(String),
}

impl fmt::Display for ErroAplicacao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Validacao(erros) => {
                write!(f, "validação falhou ({} erros)", erros.len())
            }
            Self::NaoEncontrado(sku) => write!(f, "produto {sku} não encontrado"),
            Self::Conflito(motivo) => write!(f, "conflito: {motivo}"),
            Self::Infraestrutura(mensagem) => write!(f, "infraestrutura: {mensagem}"),
        }
    }
}

impl std::error::Error for ErroAplicacao {}

fn traduzir(erro: ErroRepositorio) -> ErroAplicacao {
    match erro {
        ErroRepositorio::Duplicado(_) => ErroAplicacao::Conflito("sku já cadastrado".to_owned()),
        ErroRepositorio::Falha(mensagem) => ErroAplicacao::Infraestrutura(mensagem),
    }
}

pub struct ServicoProdutos {
    repo: Arc<dyn ProdutoRepository>,
}

impl ServicoProdutos {
    pub fn new(repo: Arc<dyn ProdutoRepository>) -> Self {
        Self { repo }
    }

    pub async fn listar(&self) -> Result<Vec<Produto>, ErroAplicacao> {
        self.repo.listar().await.map_err(traduzir)
    }

    pub async fn cadastrar(&self, novo: NovoProduto) -> Result<Produto, ErroAplicacao> {
        let produto = novo.em_produto().map_err(ErroAplicacao::Validacao)?;
        self.repo
            .inserir(produto.clone())
            .await
            .map_err(traduzir)?;
        Ok(produto)
    }
}
