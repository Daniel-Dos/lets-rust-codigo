//! Mensageria: topologia RabbitMQ, outbox transacional e inbox idempotente.
//!
//! O evento é gravado na mesma transação da escrita do item. O relay publica
//! os eventos pendentes e o consumidor registra o `event_id` na inbox, o que
//! evita processar duas vezes a mesma entrega. O módulo compila sem broker;
//! as conexões só acontecem em tempo de execução.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use futures_lite::StreamExt;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicNackOptions, BasicPublishOptions, BasicQosOptions,
    ConfirmSelectOptions, ExchangeDeclareOptions, QueueBindOptions, QueueDeclareOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use lapin::{BasicProperties, Channel, Connection, ConnectionProperties, ExchangeKind};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::config::Config;
use crate::repo;

/// Exchange principal do catálogo.
pub const EXCHANGE: &str = "catalogo.eventos";
/// Exchange de dead-letter.
pub const EXCHANGE_DLX: &str = "catalogo.dlx";
/// Fila principal consumida pelo worker.
pub const FILA: &str = "catalogo.eventos";
/// Fila de mensagens mortas.
pub const FILA_DLQ: &str = "catalogo.eventos.dlq";
/// Routing key usada para a DLQ.
pub const ROUTING_FALHA: &str = "evento.falha";
/// Evento emitido quando um item é criado.
pub const TIPO_ITEM_CRIADO: &str = "item.criado";
/// Evento emitido quando um item é removido.
pub const TIPO_ITEM_REMOVIDO: &str = "item.removido";

/// Máximo de tentativas antes de enviar a mensagem para a DLQ.
const MAX_TENTATIVAS: u32 = 3;
/// Tamanho do lote lido do outbox por ciclo do relay.
const LOTE_OUTBOX: i64 = 20;

/// Mensagem publicada no RabbitMQ e consumida pelo worker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoItem {
    /// Identificador do evento (vem do outbox).
    pub event_id: String,
    /// Tipo do evento (`item.criado` ou `item.removido`).
    pub tipo: String,
    /// Item relacionado.
    pub item_id: i64,
    /// Nome do item no momento do evento.
    pub nome: String,
    /// Momento do evento.
    pub ocorrido_em: DateTime<Utc>,
    /// Correlação com a requisição que originou o evento.
    pub correlation_id: String,
}

/// Resultado do processamento de uma mensagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoProcessamento {
    /// Evento novo registrado na inbox.
    Processado,
    /// Evento já estava na inbox; nada foi duplicado.
    Duplicado,
}

/// Falha ao processar uma mensagem.
#[derive(Debug, Clone)]
pub enum ErroProcessamento {
    /// Mensagem inválida ou regra permanente: vai para a DLQ.
    Permanente(String),
    /// Falha transitória de banco: pode ser repetida.
    Transitorio(String),
}

/// Abre uma conexão AMQP com o nome de conexão da aplicação.
pub async fn conectar(url: &str) -> Result<Connection> {
    let propriedades = ConnectionProperties::default().with_connection_name("catalogo-api".into());
    Connection::connect(url, propriedades)
        .await
        .context("não foi possível conectar ao RabbitMQ")
}

/// Declara exchanges, filas duráveis, DLX/DLQ e bindings.
pub async fn declarar_topologia(canal: &Channel) -> Result<()> {
    canal
        .exchange_declare(
            EXCHANGE.into(),
            ExchangeKind::Direct,
            ExchangeDeclareOptions {
                durable: true,
                ..Default::default()
            },
            FieldTable::default(),
        )
        .await?;
    canal
        .exchange_declare(
            EXCHANGE_DLX.into(),
            ExchangeKind::Direct,
            ExchangeDeclareOptions {
                durable: true,
                ..Default::default()
            },
            FieldTable::default(),
        )
        .await?;

    let mut argumentos = FieldTable::default();
    argumentos.insert(
        "x-dead-letter-exchange".into(),
        AMQPValue::LongString(EXCHANGE_DLX.into()),
    );
    argumentos.insert(
        "x-dead-letter-routing-key".into(),
        AMQPValue::LongString(ROUTING_FALHA.into()),
    );

    canal
        .queue_declare(FILA.into(), QueueDeclareOptions::durable(), argumentos)
        .await?;
    canal
        .queue_declare(
            FILA_DLQ.into(),
            QueueDeclareOptions::durable(),
            FieldTable::default(),
        )
        .await?;

    for tipo in [TIPO_ITEM_CRIADO, TIPO_ITEM_REMOVIDO] {
        canal
            .queue_bind(
                FILA.into(),
                EXCHANGE.into(),
                tipo.into(),
                QueueBindOptions::default(),
                FieldTable::default(),
            )
            .await?;
    }
    canal
        .queue_bind(
            FILA_DLQ.into(),
            EXCHANGE_DLX.into(),
            ROUTING_FALHA.into(),
            QueueBindOptions::default(),
            FieldTable::default(),
        )
        .await?;

    Ok(())
}

/// Publica um evento com publisher confirm e mensagem persistente.
pub async fn publicar(canal: &Channel, evento: &EventoItem) -> Result<()> {
    let corpo = serde_json::to_vec(evento).context("falha ao serializar evento")?;
    let propriedades = BasicProperties::default()
        .with_content_type("application/json".into())
        .with_delivery_mode(2)
        .with_message_id(evento.event_id.clone().into())
        .with_correlation_id(evento.correlation_id.clone().into());

    let confirmacao = canal
        .basic_publish(
            EXCHANGE.into(),
            evento.tipo.clone().into(),
            BasicPublishOptions::default(),
            &corpo,
            propriedades,
        )
        .await?
        .await?;

    if !confirmacao.is_ack() {
        bail!("broker recusou a publicação do evento {}", evento.event_id);
    }
    Ok(())
}

/// Executa um ciclo do relay: lê eventos pendentes, publica e marca.
pub async fn relay_um_ciclo(pool: &PgPool, canal: &Channel) -> Result<usize> {
    let mut transacao = pool.begin().await?;
    let eventos = repo::outbox_pendentes(&mut transacao, LOTE_OUTBOX).await?;
    let mut publicados = 0usize;

    for registro in eventos {
        let item_id = registro
            .payload
            .get("item_id")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or_default();
        let nome = registro
            .payload
            .get("nome")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let evento = EventoItem {
            event_id: registro.id.to_string(),
            tipo: registro.tipo.clone(),
            item_id,
            nome,
            ocorrido_em: Utc::now(),
            correlation_id: registro.correlation_id.clone(),
        };

        match publicar(canal, &evento).await {
            Ok(()) => {
                repo::marcar_outbox_publicado(&mut transacao, registro.id).await?;
                publicados += 1;
                metrics::counter!("outbox_publicados_total", "tipo" => registro.tipo).increment(1);
            }
            Err(erro) => {
                let atraso = 1i64 << (registro.tentativas.clamp(0, 5) as u32 + 1).min(30);
                repo::marcar_outbox_falha(&mut transacao, registro.id, &erro.to_string(), atraso)
                    .await?;
                metrics::counter!("outbox_falhas_total").increment(1);
                transacao.commit().await?;
                return Err(erro);
            }
        }
    }

    transacao.commit().await?;
    Ok(publicados)
}

/// Processa um evento de forma idempotente usando a inbox.
pub async fn processar_evento(
    pool: &PgPool,
    evento: &EventoItem,
) -> Result<ResultadoProcessamento, ErroProcessamento> {
    let mut transacao = pool
        .begin()
        .await
        .map_err(|erro| ErroProcessamento::Transitorio(erro.to_string()))?;

    let novo = repo::registrar_inbox(&mut transacao, &evento.event_id, &evento.tipo)
        .await
        .map_err(|erro| ErroProcessamento::Transitorio(erro.to_string()))?;

    transacao
        .commit()
        .await
        .map_err(|erro| ErroProcessamento::Transitorio(erro.to_string()))?;

    if !novo {
        metrics::counter!("consumidor_duplicados_total").increment(1);
        return Ok(ResultadoProcessamento::Duplicado);
    }

    tracing::info!(
        event_id = %evento.event_id,
        tipo = %evento.tipo,
        item_id = evento.item_id,
        "evento processado"
    );
    metrics::counter!("eventos_processados_total", "tipo" => evento.tipo.clone()).increment(1);
    Ok(ResultadoProcessamento::Processado)
}

/// Verifica se o RabbitMQ aceita uma conexão, usado pelo `/health/ready`.
pub async fn rabbitmq_disponivel(url: &str) -> bool {
    matches!(
        tokio::time::timeout(Duration::from_secs(2), conectar(url)).await,
        Ok(Ok(_))
    )
}

/// Inicia os workers de background coordenados pelo mesmo token.
pub fn iniciar_workers(
    pool: PgPool,
    config: Arc<Config>,
    token: CancellationToken,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let relay = laco_relay(pool.clone(), config.clone(), token.clone());
        let consumidor = laco_consumidor(pool, config, token.clone());
        tokio::join!(relay, consumidor);
        tracing::info!("workers de mensageria encerrados");
    })
}

async fn laco_relay(pool: PgPool, config: Arc<Config>, token: CancellationToken) {
    let mut conexao: Option<Connection> = None;
    let mut canal: Option<Channel> = None;

    loop {
        if token.is_cancelled() {
            break;
        }

        if canal.is_none() {
            match preparar_canal(&config).await {
                Ok((nova_conexao, novo_canal)) => {
                    conexao = Some(nova_conexao);
                    canal = Some(novo_canal);
                }
                Err(erro) => tracing::warn!(erro = %erro, "relay sem conexão com o RabbitMQ"),
            }
        }

        if let Some(canal_atual) = canal.as_ref()
            && let Err(erro) = relay_um_ciclo(&pool, canal_atual).await
        {
            tracing::warn!(erro = %erro, "falha no ciclo do relay");
        }

        tokio::select! {
            () = token.cancelled() => break,
            () = tokio::time::sleep(config.outbox_intervalo) => {}
        }
    }

    if let Some(canal) = canal.take() {
        let _ = canal.close(200, "encerrando".into()).await;
    }
    if let Some(conexao) = conexao.take() {
        let _ = conexao.close(200, "encerrando".into()).await;
    }
}

async fn preparar_canal(config: &Config) -> Result<(Connection, Channel)> {
    let conexao = conectar(config.rabbitmq_url()).await?;
    let canal = conexao.create_channel().await?;
    declarar_topologia(&canal).await?;
    canal
        .confirm_select(ConfirmSelectOptions::default())
        .await?;
    Ok((conexao, canal))
}

async fn laco_consumidor(pool: PgPool, config: Arc<Config>, token: CancellationToken) {
    let mut atraso_reconexao = Duration::from_millis(200);

    while !token.is_cancelled() {
        match consumir_uma_conexao(&pool, &config, &token).await {
            Ok(()) => atraso_reconexao = Duration::from_millis(200),
            Err(erro) => tracing::warn!(erro = %erro, "consumidor desconectado do RabbitMQ"),
        }
        if token.is_cancelled() {
            break;
        }
        tokio::select! {
            () = token.cancelled() => break,
            () = tokio::time::sleep(atraso_reconexao) => {}
        }
        atraso_reconexao = (atraso_reconexao * 2).min(Duration::from_secs(5));
    }
}

async fn consumir_uma_conexao(
    pool: &PgPool,
    config: &Config,
    token: &CancellationToken,
) -> Result<()> {
    let conexao = conectar(config.rabbitmq_url()).await?;
    let canal = conexao.create_channel().await?;
    declarar_topologia(&canal).await?;
    canal
        .basic_qos(10, BasicQosOptions { global: false })
        .await?;

    let mut consumidor = canal
        .basic_consume(
            FILA.into(),
            "catalogo-worker".into(),
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await?;

    loop {
        tokio::select! {
            biased;
            () = token.cancelled() => break,
            entrega = consumidor.next() => {
                let Some(resultado) = entrega else {
                    bail!("consumer cancelado pelo broker");
                };
                let entrega = resultado?;
                processar_entrega(pool, &entrega).await?;
            }
        }
    }

    let _ = canal.close(200, "encerrando".into()).await;
    let _ = conexao.close(200, "encerrando".into()).await;
    Ok(())
}

async fn processar_entrega(pool: &PgPool, entrega: &lapin::message::Delivery) -> Result<()> {
    let evento: EventoItem = match serde_json::from_slice(&entrega.data) {
        Ok(evento) => evento,
        Err(erro) => {
            tracing::warn!(erro = %erro, "mensagem inválida enviada para a DLQ");
            entrega
                .nack(BasicNackOptions {
                    multiple: false,
                    requeue: false,
                })
                .await?;
            metrics::counter!("consumidor_dlq_total", "motivo" => "payload-invalido").increment(1);
            return Ok(());
        }
    };

    for tentativa in 1..=MAX_TENTATIVAS {
        match processar_evento(pool, &evento).await {
            Ok(_) => {
                entrega.ack(BasicAckOptions::default()).await?;
                return Ok(());
            }
            Err(ErroProcessamento::Permanente(motivo)) => {
                tracing::warn!(event_id = %evento.event_id, %motivo, "erro permanente; DLQ");
                entrega
                    .nack(BasicNackOptions {
                        multiple: false,
                        requeue: false,
                    })
                    .await?;
                metrics::counter!("consumidor_dlq_total", "motivo" => "permanente").increment(1);
                return Ok(());
            }
            Err(ErroProcessamento::Transitorio(motivo)) => {
                if tentativa == MAX_TENTATIVAS {
                    tracing::error!(event_id = %evento.event_id, %motivo, "tentativas esgotadas; DLQ");
                    entrega
                        .nack(BasicNackOptions {
                            multiple: false,
                            requeue: false,
                        })
                        .await?;
                    metrics::counter!("consumidor_dlq_total", "motivo" => "transitorio")
                        .increment(1);
                    return Ok(());
                }
                let espera = Duration::from_millis(100u64 << (tentativa - 1));
                tracing::warn!(event_id = %evento.event_id, tentativa, %motivo, "repetindo");
                tokio::time::sleep(espera).await;
            }
        }
    }
    Ok(())
}
