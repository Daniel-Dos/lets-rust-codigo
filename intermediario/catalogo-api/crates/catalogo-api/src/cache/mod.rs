//! Cache Redis opcional do catálogo com fallback e resiliência.
//!
//! Sem `REDIS_URL`, ou quando o Redis falha, as operações devolvem `None` e o
//! serviço segue para o Postgres. Timeout curto, circuit breaker, bulkhead e
//! fallback garantem que o Redis nunca derrube a API.

mod breaker;

use std::fmt::Write as _;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use catalogo_core::Item;
use redis::AsyncCommands;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::sync::Semaphore;

use breaker::CircuitBreaker;

/// Prefixo padrão das chaves do cache.
pub const PREFIXO_PADRAO: &str = "catalogo:v1";
/// TTL padrão de itens por identificador.
pub const TTL_DETALHE_PADRAO: Duration = Duration::from_secs(300);
/// Jitter máximo somado ao TTL padrão.
pub const JITTER_PADRAO: Duration = Duration::from_secs(30);
/// TTL padrão de listagens.
pub const TTL_LISTA_PADRAO: Duration = Duration::from_secs(5);
/// Timeout padrão de cada operação no Redis.
pub const TIMEOUT_PADRAO: Duration = Duration::from_millis(200);
/// Número máximo de operações simultâneas no Redis (bulkhead).
pub const BULKHEAD_PADRAO: usize = 32;
/// Falhas consecutivas que abrem o circuit breaker.
pub const LIMITE_FALHAS_PADRAO: u32 = 3;
/// Tempo que o circuit breaker fica aberto antes de sondar.
pub const ESPERA_BREAKER_PADRAO: Duration = Duration::from_secs(5);

/// Prazos e limites do cache, ajustáveis em testes.
#[derive(Debug, Clone, Copy)]
pub struct PrazosCache {
    /// TTL base de leituras por identificador.
    pub ttl_detalhe: Duration,
    /// Jitter máximo somado ao TTL de detalhe.
    pub jitter: Duration,
    /// TTL das listagens.
    pub ttl_lista: Duration,
    /// Timeout de cada operação.
    pub timeout: Duration,
    /// Vagas simultâneas no bulkhead.
    pub bulkhead: usize,
    /// Falhas consecutivas para abrir o circuito.
    pub limite_falhas: u32,
    /// Tempo de espera antes da sondagem em meio aberto.
    pub espera_breaker: Duration,
}

impl Default for PrazosCache {
    fn default() -> Self {
        Self {
            ttl_detalhe: TTL_DETALHE_PADRAO,
            jitter: JITTER_PADRAO,
            ttl_lista: TTL_LISTA_PADRAO,
            timeout: TIMEOUT_PADRAO,
            bulkhead: BULKHEAD_PADRAO,
            limite_falhas: LIMITE_FALHAS_PADRAO,
            espera_breaker: ESPERA_BREAKER_PADRAO,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum MotivoFallback {
    Desativado,
    CircuitoAberto,
    Bulkhead,
    Timeout,
    Erro,
}

impl MotivoFallback {
    fn rotulo(self) -> &'static str {
        match self {
            Self::Desativado => "desativado",
            Self::CircuitoAberto => "circuito_aberto",
            Self::Bulkhead => "bulkhead",
            Self::Timeout => "timeout",
            Self::Erro => "erro",
        }
    }
}

/// Cache Redis clonável e barato de compartilhar no `AppState`.
#[derive(Clone)]
pub struct Cache {
    conexao: Option<ConnectionManager>,
    breaker: Arc<CircuitBreaker>,
    bulkhead: Arc<Semaphore>,
    prefixo: String,
    prazos: PrazosCache,
}

impl std::fmt::Debug for Cache {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Cache")
            .field("ativo", &self.ativo())
            .field("prefixo", &self.prefixo)
            .finish()
    }
}

impl Cache {
    /// Cria o cache com os prazos padrão.
    ///
    /// Sem URL (ou com URL inválida), o cache fica desativado. A URL nunca é
    /// registrada em log.
    pub fn novo(url: Option<&str>, prefixo: &str) -> Self {
        Self::com_prazos(url, prefixo, PrazosCache::default())
    }

    /// Cria o cache com prazos explícitos (usado pelos testes).
    pub fn com_prazos(url: Option<&str>, prefixo: &str, prazos: PrazosCache) -> Self {
        let conexao = url.and_then(|url| conectar(url, prazos.timeout));
        Self {
            conexao,
            breaker: Arc::new(CircuitBreaker::novo(
                prazos.limite_falhas,
                prazos.espera_breaker,
            )),
            bulkhead: Arc::new(Semaphore::new(prazos.bulkhead.max(1))),
            prefixo: prefixo.to_owned(),
            prazos,
        }
    }

    /// Indica se o cache está configurado para usar Redis.
    pub fn ativo(&self) -> bool {
        self.conexao.is_some()
    }

    /// Prefixo configurado para as chaves.
    pub fn prefixo(&self) -> &str {
        &self.prefixo
    }

    /// Chave de um item por identificador.
    pub fn chave_item(&self, id: i64) -> String {
        format!("{}:item:{id}", self.prefixo)
    }

    /// Chave da versão atual do catálogo.
    pub fn chave_versao(&self) -> String {
        format!("{}:itens:versao", self.prefixo)
    }

    /// Chave de uma listagem versionada por assinatura de filtros.
    pub fn chave_lista(&self, versao: &str, assinatura: &str) -> String {
        format!(
            "{}:itens:v{versao}:{}",
            self.prefixo,
            codificar_assinatura(assinatura)
        )
    }

    /// Lê um item do cache, ou `None` em miss, cache desativado ou falha.
    pub async fn obter_item(&self, id: i64) -> Option<Item> {
        self.obter_json(&self.chave_item(id), "item", "leitura")
            .await
    }

    /// Grava um item no cache com TTL base mais jitter.
    pub async fn guardar_item(&self, item: &Item) {
        let chave = self.chave_item(item.id);
        let ttl = self.ttl_detalhe_com_jitter();
        self.guardar_json(&chave, item, ttl, "escrita").await;
    }

    /// Remove o item do cache e incrementa a versão das listagens.
    pub async fn invalidar_item(&self, id: i64) {
        self.invalidar_chaves(vec![self.chave_item(id)]).await;
    }

    /// Incrementa a versão do catálogo, invalidando listagens cacheadas.
    pub async fn invalidar_listas(&self) {
        self.invalidar_chaves(Vec::new()).await;
    }

    /// Lê a listagem de itens com a assinatura informada.
    pub async fn obter_lista(&self, assinatura: &str) -> Option<Vec<Item>> {
        let versao = self.obter_versao().await.ok()?;
        let chave = self.chave_lista(&versao, assinatura);
        self.obter_json(&chave, "itens", "leitura").await
    }

    /// Grava a listagem de itens com TTL curto.
    pub async fn guardar_lista(&self, assinatura: &str, itens: &[Item]) {
        let Ok(versao) = self.obter_versao().await else {
            return;
        };
        let chave = self.chave_lista(&versao, assinatura);
        let ttl = self.prazos.ttl_lista.as_secs().max(1);
        self.guardar_json(&chave, &itens, ttl, "escrita").await;
    }

    async fn obter_versao(&self) -> Result<String, MotivoFallback> {
        let chave = self.chave_versao();
        self.executar("leitura", move |mut conexao| async move {
            let valor: Option<String> = conexao.get(&chave).await?;
            Ok(valor.unwrap_or_else(|| "0".to_owned()))
        })
        .await
    }

    async fn obter_json<T: DeserializeOwned>(
        &self,
        chave: &str,
        recurso: &'static str,
        operacao: &'static str,
    ) -> Option<T> {
        let chave = chave.to_owned();
        let resultado = self
            .executar(operacao, move |mut conexao| async move {
                let valor: Option<String> = conexao.get(&chave).await?;
                Ok(valor)
            })
            .await;

        match resultado {
            Ok(Some(texto)) => match serde_json::from_str::<T>(&texto) {
                Ok(valor) => {
                    metrics::counter!("cache_hits_total", "recurso" => recurso).increment(1);
                    Some(valor)
                }
                Err(_) => {
                    metrics::counter!("cache_erros_total", "operacao" => "desserializacao")
                        .increment(1);
                    metrics::counter!("cache_misses_total", "recurso" => recurso).increment(1);
                    tracing::warn!(recurso, "valor inválido no cache; usando fallback");
                    None
                }
            },
            Ok(None) => {
                metrics::counter!("cache_misses_total", "recurso" => recurso).increment(1);
                None
            }
            Err(MotivoFallback::Desativado) | Err(_) => None,
        }
    }

    async fn guardar_json<T: Serialize>(
        &self,
        chave: &str,
        valor: &T,
        ttl_segundos: u64,
        operacao: &'static str,
    ) {
        if !self.ativo() {
            return;
        }
        let Ok(payload) = serde_json::to_string(valor) else {
            metrics::counter!("cache_erros_total", "operacao" => "serializacao").increment(1);
            return;
        };
        let chave = chave.to_owned();
        let _ = self
            .executar(operacao, move |mut conexao| async move {
                let _: () = conexao.set_ex(&chave, payload, ttl_segundos.max(1)).await?;
                Ok(())
            })
            .await;
    }

    async fn invalidar_chaves(&self, chaves: Vec<String>) {
        if !self.ativo() {
            return;
        }
        let chave_versao = self.chave_versao();
        let _ = self
            .executar("invalidacao", move |mut conexao| async move {
                for chave in chaves {
                    let _: usize = conexao.del(&chave).await?;
                }
                let _: i64 = conexao.incr(&chave_versao, 1_i64).await?;
                Ok(())
            })
            .await;
    }

    async fn executar<T, F, Fut>(
        &self,
        operacao: &'static str,
        funcao: F,
    ) -> Result<T, MotivoFallback>
    where
        F: FnOnce(ConnectionManager) -> Fut,
        Fut: Future<Output = redis::RedisResult<T>>,
    {
        let Some(conexao) = self.conexao.clone() else {
            return Err(MotivoFallback::Desativado);
        };

        let _vaga = match self.bulkhead.clone().try_acquire_owned() {
            Ok(vaga) => vaga,
            Err(_) => {
                self.registrar_fallback(operacao, MotivoFallback::Bulkhead);
                return Err(MotivoFallback::Bulkhead);
            }
        };

        let meio_aberto = match self.breaker.permitir() {
            Some(flag) => flag,
            None => {
                self.registrar_fallback(operacao, MotivoFallback::CircuitoAberto);
                return Err(MotivoFallback::CircuitoAberto);
            }
        };

        match tokio::time::timeout(self.prazos.timeout, funcao(conexao)).await {
            Ok(Ok(valor)) => {
                self.breaker.registrar_sucesso();
                Ok(valor)
            }
            Ok(Err(erro)) => {
                self.breaker.registrar_falha(meio_aberto);
                metrics::counter!("cache_erros_total", "operacao" => operacao).increment(1);
                self.registrar_fallback(operacao, MotivoFallback::Erro);
                tracing::warn!(
                    tipo = ?erro.kind(),
                    operacao,
                    "falha no Redis; usando fallback"
                );
                Err(MotivoFallback::Erro)
            }
            Err(_) => {
                self.breaker.registrar_falha(meio_aberto);
                metrics::counter!("cache_erros_total", "operacao" => operacao).increment(1);
                self.registrar_fallback(operacao, MotivoFallback::Timeout);
                tracing::warn!(operacao, "timeout no Redis; usando fallback");
                Err(MotivoFallback::Timeout)
            }
        }
    }

    fn registrar_fallback(&self, operacao: &'static str, motivo: MotivoFallback) {
        metrics::counter!(
            "cache_fallbacks_total",
            "operacao" => operacao,
            "motivo" => motivo.rotulo()
        )
        .increment(1);
    }

    fn ttl_detalhe_com_jitter(&self) -> u64 {
        let base = self.prazos.ttl_detalhe.as_secs().max(1);
        let jitter = self.prazos.jitter.as_secs();
        if jitter == 0 {
            return base;
        }
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duracao| u64::from(duracao.subsec_nanos()))
            .unwrap_or(0);
        base + (nanos % (jitter + 1))
    }
}

fn conectar(url: &str, timeout: Duration) -> Option<ConnectionManager> {
    let cliente = match redis::Client::open(url) {
        Ok(cliente) => cliente,
        Err(erro) => {
            tracing::warn!(tipo = ?erro.kind(), "REDIS_URL inválida; cache desativado");
            return None;
        }
    };
    let configuracao = ConnectionManagerConfig::new()
        .set_connection_timeout(Some(timeout))
        .set_response_timeout(Some(timeout))
        .set_number_of_retries(1)
        .set_min_delay(Duration::from_millis(20));
    match cliente.get_connection_manager_lazy(configuracao) {
        Ok(conexao) => Some(conexao),
        Err(erro) => {
            tracing::warn!(
                tipo = ?erro.kind(),
                "não foi possível preparar o cliente Redis; cache desativado"
            );
            None
        }
    }
}

fn codificar_assinatura(assinatura: &str) -> String {
    let mut saida = String::with_capacity(assinatura.len() * 2);
    for byte in assinatura.as_bytes() {
        let _ = write!(saida, "{byte:02x}");
    }
    saida
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Cache, PrazosCache, codificar_assinatura};
    use crate::cache::breaker::Estado;
    use catalogo_core::Item;

    fn item(id: i64) -> Item {
        Item {
            id,
            nome: "Café".to_owned(),
            preco_centavos: 1090,
        }
    }

    #[test]
    fn chaves_usam_prefixo_e_versao() {
        let cache = Cache::novo(None, "teste:v1");

        assert_eq!(cache.chave_item(7), "teste:v1:item:7");
        assert_eq!(cache.chave_versao(), "teste:v1:itens:versao");
        assert_eq!(
            cache.chave_lista("4", "todos"),
            format!("teste:v1:itens:v4:{}", codificar_assinatura("todos"))
        );
        assert!(!cache.ativo());
    }

    #[test]
    fn ttl_de_detalhe_respeita_base_e_jitter() {
        let prazos = PrazosCache {
            ttl_detalhe: Duration::from_secs(10),
            jitter: Duration::from_secs(3),
            ..PrazosCache::default()
        };
        let cache = Cache::com_prazos(None, "teste", prazos);

        for _ in 0..20 {
            let ttl = cache.ttl_detalhe_com_jitter();
            assert!((10..=13).contains(&ttl), "ttl fora do intervalo: {ttl}");
        }
    }

    #[tokio::test]
    async fn cache_desativado_devolve_none_sem_tocar_no_redis() {
        let cache = Cache::novo(None, "teste");

        assert!(cache.obter_item(1).await.is_none());
        assert!(cache.obter_lista("todos").await.is_none());
        cache.guardar_item(&item(1)).await;
        cache.invalidar_item(1).await;
        cache.invalidar_listas().await;
        assert_eq!(cache.breaker.estado(), Estado::Fechado);
    }

    #[tokio::test]
    async fn redis_indisponivel_cai_no_fallback_sem_panico() {
        let prazos = PrazosCache {
            timeout: Duration::from_millis(50),
            limite_falhas: 2,
            espera_breaker: Duration::from_secs(30),
            ..PrazosCache::default()
        };
        let cache = Cache::com_prazos(Some("redis://127.0.0.1:1/"), "teste", prazos);

        assert!(cache.ativo());
        assert!(cache.obter_item(1).await.is_none());
        cache.guardar_item(&item(1)).await;
        assert!(cache.obter_item(1).await.is_none());
        assert!(cache.obter_lista("todos").await.is_none());
        cache.invalidar_item(1).await;
        assert_eq!(cache.breaker.estado(), Estado::Aberto);
    }
}
