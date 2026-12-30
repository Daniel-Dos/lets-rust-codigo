//! Testes de integração da API.
//!
//! O teste de saúde/rota inexistente roda sem banco (pool lazy). O fluxo
//! completo só roda com `TEST_DATABASE_URL` e, para login e escrita, com
//! `TEST_RABBITMQ_URL` não vazio; sem essas variáveis ele é ignorado.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use catalogo_api::cache::Cache;
use catalogo_api::config::Config;
use catalogo_api::repo::Repo;
use catalogo_api::state::AppState;
use catalogo_api::telemetry::Metricas;
use catalogo_api::{app, auth, db};
use serde_json::{Value, json};
use tower::ServiceExt;

fn segredo_teste() -> &'static str {
    "segredo-de-teste-com-mais-de-32-bytes"
}

fn config_teste(db_url: &str, rabbit_url: &str, redis_url: Option<&str>) -> Config {
    Config::com_valores(
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
        db_url,
        None,
        rabbit_url,
        5,
        segredo_teste(),
        "catalogo-api",
        "catalogo-web",
        3600,
        Vec::new(),
        Some("admin".to_owned()),
        Some("senha-admin-forte".to_owned()),
        Duration::from_millis(100),
    )
    .com_cache(redis_url.map(str::to_owned), "catalogo:teste:integracao")
}

async fn chamar(
    app: &Router,
    metodo: Method,
    uri: &str,
    token: Option<&str>,
    corpo: Option<Value>,
) -> (StatusCode, Value, String) {
    let mut construtor = Request::builder().method(metodo).uri(uri);
    if let Some(token) = token {
        construtor = construtor.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let corpo = match corpo {
        Some(valor) => {
            construtor = construtor.header(header::CONTENT_TYPE, "application/json");
            Body::from(valor.to_string())
        }
        None => Body::empty(),
    };
    let requisicao = construtor.body(corpo).expect("requisição válida");
    let resposta = app.clone().oneshot(requisicao).await.expect("resposta");
    let status = resposta.status();
    let bytes = to_bytes(resposta.into_body(), usize::MAX)
        .await
        .expect("corpo");
    let texto = String::from_utf8_lossy(&bytes).to_string();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json, texto)
}

#[tokio::test]
async fn saude_e_rota_inexistente_funcionam_sem_banco() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://catalogo:catalogo@127.0.0.1:1/catalogo")
        .expect("pool lazy");
    let config = Arc::new(config_teste(
        "postgres://catalogo:catalogo@127.0.0.1:1/catalogo",
        "amqp://guest:guest@127.0.0.1:1/%2f",
        None,
    ));
    let estado = AppState::novo(
        Repo::novo(pool.clone()),
        pool,
        Cache::novo(None, "catalogo:teste"),
        Arc::clone(&config),
        Metricas::para_teste(),
    );
    let app = app::router(estado);

    let (status, _, texto) = chamar(&app, Method::GET, "/health/live", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(texto, "ok");

    let (status, json, _) = chamar(&app, Method::GET, "/rota-que-nao-existe", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json["title"], "Não encontrado");
    assert!(status.is_client_error());
}

#[tokio::test]
async fn fluxo_autenticacao_e_catalogo_com_postgres_real() {
    let Ok(db_url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("TEST_DATABASE_URL ausente; teste de integração ignorado");
        return;
    };
    let rabbit_url = std::env::var("TEST_RABBITMQ_URL")
        .unwrap_or_else(|_| "amqp://guest:guest@127.0.0.1:1/%2f".to_owned());
    let redis_url = std::env::var("TEST_REDIS_URL").ok();

    let config = Arc::new(config_teste(&db_url, &rabbit_url, redis_url.as_deref()));
    let pool = db::conectar(&config).await.expect("Postgres disponível");

    // Começa de um estado limpo quando o banco de teste permite.
    sqlx::query("TRUNCATE itens, usuarios, outbox_evento, inbox_evento RESTART IDENTITY CASCADE")
        .execute(&pool)
        .await
        .expect("limpeza do banco de teste");

    let repo = Repo::novo(pool.clone());
    let hash = auth::gerar_hash("senha-admin-forte").expect("hash");
    repo.inserir_usuario("admin", &hash, catalogo_core::Papel::Admin)
        .await
        .expect("admin criado");

    let estado = AppState::novo(
        repo,
        pool.clone(),
        Cache::novo(None, "catalogo:teste"),
        Arc::clone(&config),
        Metricas::para_teste(),
    );
    let app = app::router(estado);

    let (status, json, _) = chamar(
        &app,
        Method::POST,
        "/auth/login",
        None,
        Some(json!({ "usuario": "admin", "senha": "senha-admin-forte" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let token = json["access_token"]
        .as_str()
        .expect("token presente")
        .to_owned();

    let (status, item, _) = chamar(
        &app,
        Method::POST,
        "/itens",
        Some(&token),
        Some(json!({ "nome": "Café", "precoCentavos": 1090 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(item["nome"], "Café");
    let id = item["id"].as_i64().expect("id");

    let (status, lista, _) = chamar(&app, Method::GET, "/itens", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(lista.as_array().map(Vec::len), Some(1));

    let (status, atualizado, _) = chamar(
        &app,
        Method::PUT,
        &format!("/itens/{id}"),
        Some(&token),
        Some(json!({ "nome": "Café especial", "precoCentavos": 1490 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(atualizado["precoCentavos"], 1490);

    let (status, _, _) = chamar(
        &app,
        Method::DELETE,
        &format!("/itens/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, _) = chamar(&app, Method::GET, &format!("/itens/{id}"), None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    if std::env::var("TEST_RABBITMQ_URL").is_ok() {
        let (status, _, _) = chamar(&app, Method::GET, "/health/ready", None, None).await;
        assert_eq!(status, StatusCode::OK);
    }
}
