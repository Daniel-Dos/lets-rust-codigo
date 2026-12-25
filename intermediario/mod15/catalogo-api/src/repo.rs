use async_trait::async_trait;
use sqlx::{FromRow, PgPool};

use crate::dominio::{ErroRepositorio, Produto, ProdutoRepository};

#[derive(FromRow)]
struct ProdutoRow {
    sku: String,
    nome: String,
    preco_centavos: i64,
}

pub struct PostgresProdutoRepository {
    pool: PgPool,
}

impl PostgresProdutoRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn mapear_erro(erro: sqlx::Error) -> ErroRepositorio {
        let Some(db) = erro.as_database_error() else {
            return ErroRepositorio::Falha(erro.to_string());
        };
        if db.code().as_deref() == Some("23505") {
            ErroRepositorio::Duplicado(db.constraint().unwrap_or("sku").to_owned())
        } else {
            ErroRepositorio::Falha(erro.to_string())
        }
    }
}

#[async_trait]
impl ProdutoRepository for PostgresProdutoRepository {
    async fn listar(&self) -> Result<Vec<Produto>, ErroRepositorio> {
        let linhas = sqlx::query_as::<_, ProdutoRow>(
            "SELECT sku, nome, preco_centavos FROM produtos ORDER BY sku",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Self::mapear_erro)?;
        Ok(linhas
            .into_iter()
            .map(|linha| Produto {
                sku: linha.sku,
                nome: linha.nome,
                preco_centavos: linha.preco_centavos,
            })
            .collect())
    }

    async fn inserir(&self, produto: Produto) -> Result<(), ErroRepositorio> {
        sqlx::query(
            "INSERT INTO produtos (sku, nome, preco_centavos) VALUES ($1, $2, $3)",
        )
        .bind(&produto.sku)
        .bind(&produto.nome)
        .bind(produto.preco_centavos)
        .execute(&self.pool)
        .await
        .map_err(Self::mapear_erro)?;
        Ok(())
    }
}
