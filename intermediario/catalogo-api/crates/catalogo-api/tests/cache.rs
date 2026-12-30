//! Testes de integração do cache Redis.
//!
//! Sem `TEST_REDIS_URL`, os testes são ignorados para que `cargo test` passe
//! sem infraestrutura. Com a variável definida, usam prefixo único e limpam
//! apenas as chaves criadas (`SCAN` + `DEL`, nunca `FLUSHDB`).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use catalogo_api::cache::{Cache, PrazosCache};
use catalogo_core::Item;
use redis::AsyncCommands;

fn prefixo_unico(nome: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracao| duracao.as_nanos())
        .unwrap_or(0);
    format!("catalogo:teste:{nome}:{}:{nanos}", std::process::id())
}

async fn limpar_prefixo(url: &str, prefixo: &str) {
    let Ok(cliente) = redis::Client::open(url) else {
        return;
    };
    let Ok(mut conexao) = cliente.get_multiplexed_async_connection().await else {
        return;
    };
    let padrao = format!("{prefixo}:*");
    let mut cursor: u64 = 0;
    loop {
        let resposta: redis::RedisResult<(u64, Vec<String>)> = redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(&padrao)
            .arg("COUNT")
            .arg(100)
            .query_async(&mut conexao)
            .await;
        let Ok((proximo, chaves)) = resposta else {
            break;
        };
        for chave in chaves {
            let _: redis::RedisResult<usize> = conexao.del(chave).await;
        }
        if proximo == 0 {
            break;
        }
        cursor = proximo;
    }
}

fn item(id: i64) -> Item {
    Item {
        id,
        nome: "Café".to_owned(),
        preco_centavos: 1090,
    }
}

#[tokio::test]
async fn redis_real_cobre_hit_miss_ttl_e_invalidacao() {
    let Ok(url) = std::env::var("TEST_REDIS_URL") else {
        eprintln!("TEST_REDIS_URL ausente; teste de cache ignorado");
        return;
    };
    let prefixo = prefixo_unico("cache");
    let prazos = PrazosCache {
        ttl_detalhe: Duration::from_secs(60),
        jitter: Duration::from_secs(5),
        ttl_lista: Duration::from_secs(30),
        timeout: Duration::from_millis(200),
        bulkhead: 8,
        limite_falhas: 2,
        espera_breaker: Duration::from_secs(5),
    };
    let cache = Cache::com_prazos(Some(&url), &prefixo, prazos);
    let cafe = item(42);

    assert!(cache.ativo());
    assert_eq!(cache.obter_item(42).await, None);
    assert_eq!(cache.obter_lista("todos").await, None);

    cache.guardar_item(&cafe).await;
    assert_eq!(cache.obter_item(42).await, Some(cafe.clone()));

    let cliente = redis::Client::open(url.as_str()).expect("url válida");
    let mut conexao = cliente
        .get_multiplexed_async_connection()
        .await
        .expect("conexão Redis");
    let ttl: i64 = redis::cmd("TTL")
        .arg(cache.chave_item(42))
        .query_async(&mut conexao)
        .await
        .expect("TTL");
    assert!((55..=66).contains(&ttl), "TTL inesperado: {ttl}");

    cache
        .guardar_lista("todos", std::slice::from_ref(&cafe))
        .await;
    assert_eq!(cache.obter_lista("todos").await, Some(vec![cafe.clone()]));

    cache.invalidar_item(42).await;
    assert_eq!(cache.obter_item(42).await, None);
    assert_eq!(cache.obter_lista("todos").await, None);

    limpar_prefixo(&url, &prefixo).await;
}

#[tokio::test]
async fn redis_indisponivel_usa_fallback_sem_erro() {
    let prazos = PrazosCache {
        timeout: Duration::from_millis(50),
        limite_falhas: 2,
        espera_breaker: Duration::from_secs(30),
        ..PrazosCache::default()
    };
    let cache = Cache::com_prazos(Some("redis://127.0.0.1:1/"), "catalogo:teste:falha", prazos);

    assert!(cache.obter_item(1).await.is_none());
    cache.guardar_item(&item(1)).await;
    assert!(cache.obter_item(1).await.is_none());
    assert!(cache.obter_lista("todos").await.is_none());
    cache.invalidar_item(1).await;
}
