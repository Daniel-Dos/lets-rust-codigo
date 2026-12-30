//! Acesso ao banco — este é o único módulo com SQL.
//!
//! O repositório encapsula o `PgPool` e devolve erros estáveis ([`ErroRepositorio`])
//! para a camada HTTP traduzir em Problem Details.

use catalogo_core::{Item, NovoItem, Papel, Usuario};
use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection, PgPool};
use thiserror::Error;

/// Erros de acesso ao banco normalizados para a API.
#[derive(Debug, Error)]
pub enum ErroRepositorio {
    /// Violação de restrição única.
    #[error("registro duplicado")]
    Unico,
    /// Registro esperado não encontrado.
    #[error("registro não encontrado")]
    NaoEncontrado,
    /// Falha devolvida pelo Postgres.
    #[error("falha no banco de dados: {0}")]
    Banco(#[from] sqlx::Error),
}

fn mapear(erro: sqlx::Error) -> ErroRepositorio {
    match &erro {
        sqlx::Error::Database(db) if db.is_unique_violation() => ErroRepositorio::Unico,
        _ => ErroRepositorio::Banco(erro),
    }
}

#[derive(Debug, FromRow)]
struct ItemRow {
    id: i64,
    nome: String,
    preco_centavos: i64,
}

impl From<ItemRow> for Item {
    fn from(linha: ItemRow) -> Self {
        Self {
            id: linha.id,
            nome: linha.nome,
            preco_centavos: linha.preco_centavos,
        }
    }
}

/// Evento pendente no outbox aguardando publicação no broker.
#[derive(Debug, Clone, FromRow)]
pub struct OutboxEvento {
    /// Identificador do evento.
    pub id: i64,
    /// Tipo do evento (`item.criado`, `item.removido`).
    pub tipo: String,
    /// Corpo JSON com os dados do item.
    pub payload: Value,
    /// Correlação com a requisição original.
    pub correlation_id: String,
    /// Tentativas já realizadas.
    pub tentativas: i32,
}

/// Usuário lido do banco, incluindo o hash que nunca sai da camada de dados.
#[derive(Debug, Clone)]
pub struct UsuarioComHash {
    /// Identificador único.
    pub id: i64,
    /// Login.
    pub usuario: String,
    /// Hash PHC da senha.
    pub senha_hash: String,
    /// Papel em formato textual.
    pub papel: String,
}

/// Repositório do catálogo sobre Postgres.
#[derive(Clone)]
pub struct Repo {
    pool: PgPool,
}

impl Repo {
    /// Cria o repositório em torno de um pool já conectado.
    pub fn novo(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Lista todos os itens ordenados por identificador.
    pub async fn listar_itens(&self) -> Result<Vec<Item>, ErroRepositorio> {
        let linhas =
            sqlx::query_as::<_, ItemRow>("SELECT id, nome, preco_centavos FROM itens ORDER BY id")
                .fetch_all(&self.pool)
                .await
                .map_err(mapear)?;
        Ok(linhas.into_iter().map(Item::from).collect())
    }

    /// Busca um item por identificador.
    pub async fn buscar_item(&self, id: i64) -> Result<Option<Item>, ErroRepositorio> {
        let linha = sqlx::query_as::<_, ItemRow>(
            "SELECT id, nome, preco_centavos FROM itens WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(mapear)?;
        Ok(linha.map(Item::from))
    }

    /// Cria o item e grava o evento de outbox na mesma transação.
    pub async fn criar_item_com_evento(
        &self,
        novo: &NovoItem,
        correlation_id: &str,
    ) -> Result<Item, ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(mapear)?;

        let linha = sqlx::query_as::<_, ItemRow>(
            "INSERT INTO itens (nome, preco_centavos) VALUES ($1, $2) \
             RETURNING id, nome, preco_centavos",
        )
        .bind(novo.nome_normalizado())
        .bind(novo.preco_centavos)
        .fetch_one(&mut *transacao)
        .await
        .map_err(mapear)?;
        let item = Item::from(linha);

        let payload = json!({
            "item_id": item.id,
            "nome": item.nome,
        });
        inserir_outbox(
            &mut transacao,
            "item",
            item.id,
            "item.criado",
            &payload,
            correlation_id,
        )
        .await?;

        transacao.commit().await.map_err(mapear)?;
        Ok(item)
    }

    /// Atualiza um item existente e devolve `None` se ele não existir.
    pub async fn atualizar_item(
        &self,
        id: i64,
        novo: &NovoItem,
    ) -> Result<Option<Item>, ErroRepositorio> {
        let linha = sqlx::query_as::<_, ItemRow>(
            "UPDATE itens SET nome = $1, preco_centavos = $2 WHERE id = $3 \
             RETURNING id, nome, preco_centavos",
        )
        .bind(novo.nome_normalizado())
        .bind(novo.preco_centavos)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(mapear)?;
        Ok(linha.map(Item::from))
    }

    /// Remove o item e grava o evento de outbox na mesma transação.
    pub async fn remover_item_com_evento(
        &self,
        id: i64,
        correlation_id: &str,
    ) -> Result<Option<Item>, ErroRepositorio> {
        let mut transacao = self.pool.begin().await.map_err(mapear)?;

        let linha = sqlx::query_as::<_, ItemRow>(
            "DELETE FROM itens WHERE id = $1 RETURNING id, nome, preco_centavos",
        )
        .bind(id)
        .fetch_optional(&mut *transacao)
        .await
        .map_err(mapear)?;

        let Some(item) = linha.map(Item::from) else {
            transacao.commit().await.map_err(mapear)?;
            return Ok(None);
        };

        let payload = json!({
            "item_id": item.id,
            "nome": item.nome,
        });
        inserir_outbox(
            &mut transacao,
            "item",
            item.id,
            "item.removido",
            &payload,
            correlation_id,
        )
        .await?;

        transacao.commit().await.map_err(mapear)?;
        Ok(Some(item))
    }

    /// Busca um usuário pelo login, com o hash da senha.
    pub async fn buscar_usuario_por_login(
        &self,
        usuario: &str,
    ) -> Result<Option<UsuarioComHash>, ErroRepositorio> {
        let linha = sqlx::query_as::<_, (i64, String, String, String)>(
            "SELECT id, usuario, senha_hash, papel FROM usuarios WHERE usuario = $1",
        )
        .bind(usuario)
        .fetch_optional(&self.pool)
        .await
        .map_err(mapear)?;

        Ok(
            linha.map(|(id, usuario, senha_hash, papel)| UsuarioComHash {
                id,
                usuario,
                senha_hash,
                papel,
            }),
        )
    }

    /// Insere um usuário com hash já calculado.
    pub async fn inserir_usuario(
        &self,
        usuario: &str,
        senha_hash: &str,
        papel: Papel,
    ) -> Result<Usuario, ErroRepositorio> {
        let (id,): (i64,) = sqlx::query_as(
            "INSERT INTO usuarios (usuario, senha_hash, papel) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(usuario)
        .bind(senha_hash)
        .bind(papel.como_str())
        .fetch_one(&self.pool)
        .await
        .map_err(mapear)?;

        Ok(Usuario {
            id,
            usuario: usuario.to_owned(),
            papel,
        })
    }

    /// Conta usuários, usado pelo bootstrap do primeiro admin.
    pub async fn contar_usuarios(&self) -> Result<i64, ErroRepositorio> {
        sqlx::query_scalar("SELECT count(*) FROM usuarios")
            .fetch_one(&self.pool)
            .await
            .map_err(mapear)
    }
}

async fn inserir_outbox(
    conexao: &mut PgConnection,
    agregado_tipo: &str,
    agregado_id: i64,
    tipo: &str,
    payload: &Value,
    correlation_id: &str,
) -> Result<i64, ErroRepositorio> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO outbox_evento \
         (agregado_tipo, agregado_id, tipo, payload, correlation_id) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(agregado_tipo)
    .bind(agregado_id)
    .bind(tipo)
    .bind(payload)
    .bind(correlation_id)
    .fetch_one(&mut *conexao)
    .await
    .map_err(mapear)?;
    Ok(id)
}

/// Lista eventos pendentes do outbox usando `FOR UPDATE SKIP LOCKED`.
pub async fn outbox_pendentes(
    conexao: &mut PgConnection,
    limite: i64,
) -> Result<Vec<OutboxEvento>, ErroRepositorio> {
    sqlx::query_as::<_, OutboxEvento>(
        "SELECT id, tipo, payload, correlation_id, tentativas \
         FROM outbox_evento \
         WHERE publicado_em IS NULL AND proxima_tentativa_em <= now() \
         ORDER BY id \
         LIMIT $1 \
         FOR UPDATE SKIP LOCKED",
    )
    .bind(limite)
    .fetch_all(&mut *conexao)
    .await
    .map_err(mapear)
}

/// Marca um evento como publicado.
pub async fn marcar_outbox_publicado(
    conexao: &mut PgConnection,
    id: i64,
) -> Result<(), ErroRepositorio> {
    sqlx::query("UPDATE outbox_evento SET publicado_em = now(), ultimo_erro = NULL WHERE id = $1")
        .bind(id)
        .execute(&mut *conexao)
        .await
        .map_err(mapear)?;
    Ok(())
}

/// Marca uma falha e agenda nova tentativa com atraso em segundos.
pub async fn marcar_outbox_falha(
    conexao: &mut PgConnection,
    id: i64,
    motivo: &str,
    atraso_segundos: i64,
) -> Result<(), ErroRepositorio> {
    sqlx::query(
        "UPDATE outbox_evento \
         SET tentativas = tentativas + 1, \
             ultimo_erro = $2, \
             proxima_tentativa_em = now() + make_interval(secs => $3) \
         WHERE id = $1",
    )
    .bind(id)
    .bind(motivo)
    .bind(atraso_segundos as f64)
    .execute(&mut *conexao)
    .await
    .map_err(mapear)?;
    Ok(())
}

/// Registra o evento na inbox de forma idempotente.
///
/// Devolve `true` na primeira vez e `false` quando o evento já foi processado.
pub async fn registrar_inbox(
    conexao: &mut PgConnection,
    evento_id: &str,
    tipo: &str,
) -> Result<bool, ErroRepositorio> {
    let resultado = sqlx::query(
        "INSERT INTO inbox_evento (evento_id, tipo) VALUES ($1, $2) \
         ON CONFLICT (evento_id) DO NOTHING",
    )
    .bind(evento_id)
    .bind(tipo)
    .execute(&mut *conexao)
    .await
    .map_err(mapear)?;
    Ok(resultado.rows_affected() == 1)
}
