# Módulo 10: Web, async e deploy

Códigos do [Módulo 10 do curso Let's Rust](https://daniel-dos.github.io/rust/rust-basic/rust-module-10/).

**Objetivo:** validar os exemplos de `async`/Tokio, `axum`, JSON, `sqlx` e observabilidade junto com o workspace do laboratório `catalogo`, formado por `catalogo-core` (domínio e validação) e `catalogo-api` (HTTP, SQLite, logs e métricas), além dos arquivos de Docker e CI.

## Estrutura

- `crates/catalogo-core`: biblioteca de domínio (`Item`, `NovoItem`, `ErroValidacao`), sem `axum`, `sqlx` ou `tokio`.
- `crates/catalogo-api`: binário da API com `db`, `error`, `repo`, `routes`, `state` e `telemetry`; migrations em `crates/catalogo-api/migrations/`.
- `exemplos`: pacote com os binários dos exemplos das aulas em `exemplos/src/bin/` e migrations em `exemplos/migrations/`.
- `Cargo.toml`: workspace com `resolver = "3"`, members `crates/catalogo-core`, `crates/catalogo-api` e `exemplos`.
- Infraestrutura espelhada no lugar do laboratório: `.github/workflows/ci.yml`, `compose.yaml`, `.dockerignore` e `crates/catalogo-api/Dockerfile`.

## Mapa arquivo/aula para comando

Laboratório:

| Snippet do site | Destino | Como executar ou validar |
| --- | --- | --- |
| `mod10/lab/workspace-Cargo.toml` | `Cargo.toml` | `cargo metadata --no-deps` |
| `mod10/lab/catalogo-core-lib.rs` | `crates/catalogo-core/src/lib.rs` | `cargo check -p catalogo-core` |
| `mod10/lab/catalogo-api-main.rs` | `crates/catalogo-api/src/main.rs` | `cargo run -p catalogo-api` |
| `mod10/lab/catalogo-api-db.rs` | `crates/catalogo-api/src/db.rs` | `cargo check -p catalogo-api` |
| `mod10/lab/catalogo-api-error.rs` | `crates/catalogo-api/src/error.rs` | `cargo check -p catalogo-api` |
| `mod10/lab/catalogo-api-repo.rs` | `crates/catalogo-api/src/repo.rs` | `cargo check -p catalogo-api` |
| `mod10/lab/catalogo-api-routes.rs` | `crates/catalogo-api/src/routes.rs` | `cargo check -p catalogo-api` |
| `mod10/lab/catalogo-api-state.rs` | `crates/catalogo-api/src/state.rs` | `cargo check -p catalogo-api` |
| `mod10/lab/catalogo-api-telemetry.rs` | `crates/catalogo-api/src/telemetry.rs` | `cargo check -p catalogo-api` |
| `mod10/lab/migrations-0001.sql` | `crates/catalogo-api/migrations/0001_criar_itens.sql` | aplicada no startup da API |
| `mod10/lab/Dockerfile` | `crates/catalogo-api/Dockerfile` | `docker build -f crates/catalogo-api/Dockerfile .` |
| `mod10/lab/compose.yaml` | `compose.yaml` | `docker compose config` |
| `mod10/lab/dockerignore.txt` | `.dockerignore` | usado pelo build Docker |
| `mod10/lab/ci.yml` | `.github/workflows/ci.yml` | workflow de CI |

Exemplos das aulas:

| Snippet do site | Destino | Como executar |
| --- | --- | --- |
| `mod10/axum-hello.rs` | `exemplos/src/bin/axum-hello.rs` | `cargo run -p exemplos --bin axum-hello` |
| `mod10/axum-estado.rs` | `exemplos/src/bin/axum-estado.rs` | `cargo run -p exemplos --bin axum-estado` |
| `mod10/axum-criar.rs` | `exemplos/src/bin/axum-criar.rs` | `cargo run -p exemplos --bin axum-criar` |
| `mod10/axum-crud.rs` | `exemplos/src/bin/axum-crud.rs` | `cargo run -p exemplos --bin axum-crud` |
| `mod10/axum-erros.rs` | `exemplos/src/bin/axum-erros.rs` | `cargo run -p exemplos --bin axum-erros` |
| `mod10/axum-middleware.rs` | `exemplos/src/bin/axum-middleware.rs` | `cargo run -p exemplos --bin axum-middleware` |
| `mod10/serde-json.rs` | `exemplos/src/bin/serde-json.rs` | `cargo run -p exemplos --bin serde-json` |
| `mod10/sqlx-pool.rs` | `exemplos/src/bin/sqlx-pool.rs` | `cargo run -p exemplos --bin sqlx-pool` |
| `mod10/sqlx-repo.rs` | `exemplos/src/bin/sqlx-repo.rs` | `cargo run -p exemplos --bin sqlx-repo` |
| `mod10/tokio-basico.rs` | `exemplos/src/bin/tokio-basico.rs` | `cargo run -p exemplos --bin tokio-basico` |
| `mod10/tracing-basico.rs` | `exemplos/src/bin/tracing-basico.rs` | `cargo run -p exemplos --bin tracing-basico` |
| `mod10/tracing-json.rs` | `exemplos/src/bin/tracing-json.rs` | `cargo run -p exemplos --bin tracing-json` |
| `mod10/observabilidade.rs` | `exemplos/src/bin/observabilidade.rs` | `cargo run -p exemplos --bin observabilidade` |

## Validação

```bash
cargo check --all-targets --workspace
cargo test --workspace
cargo build --workspace
```

## Serviços, portas e banco

- Os comandos de build, check e test não exigem Docker, Postgres nem SQLite rodando.
- Os binários HTTP de exemplo escutam em `127.0.0.1:8080` ou `127.0.0.1:3000`, conforme o snippet; `observabilidade.rs` escuta em `0.0.0.0:8080`.
- `catalogo-api` escuta em `0.0.0.0:8080` por padrão e aceita `APP_ADDR`, `DATABASE_URL`, `APP_ENV` e `RUST_LOG`.
- A API usa o arquivo SQLite `catalogo.db` (padrão `sqlite://catalogo.db`), ignorado por `.gitignore`; a migration é aplicada no startup.
- `sqlx-pool.rs` usa `sqlx::migrate!("./migrations")`, que resolve a pasta `exemplos/migrations/` a partir do `Cargo.toml` de `exemplos`, e cria `catalogo.db` no diretório atual ao rodar.
- `sqlx-repo.rs` usa apenas `sqlite::memory:`.
- O `compose.yaml` publica a API na porta `8080` e define um serviço Postgres opcional no profile `postgres` (sem porta publicada no host).
- O Dockerfile não foi validado com `docker build` neste repositório.

## Notas e adaptações

- O workspace original do laboratório tinha apenas os dois membros do catálogo. Para validar tudo com um comando só, `Cargo.toml` acrescenta o membro `exemplos` e a dependência de workspace `serde_json = "1"`.
- O `crates/catalogo-api/Dockerfile` recebeu duas adaptações mínimas por causa do membro extra `exemplos`: `COPY exemplos/Cargo.toml exemplos/Cargo.toml` e a criação de um alvo vazio em `exemplos/src/bin/placeholder.rs` na camada de cache. O restante do Dockerfile e os caminhos do laboratório foram preservados.
- `exemplos/Cargo.toml` usa `[lints.rust] dead_code = "allow"` porque os binários de aula derivam `Debug`/`FromRow` em structs cujos campos existem para demonstrar o mapeamento, mas nem todos são lidos no `main` didático. Nenhum snippet foi alterado por causa disso.
- `exemplos/migrations/0001_criar_itens.sql` foi copiado da migration do laboratório para satisfazer o `sqlx::migrate!("./migrations")` de `sqlx-pool.rs`.
- Os nomes de arquivo dos exemplos foram preservados em `exemplos/src/bin/`.
- Nenhum serviço externo é necessário para `cargo check` ou `cargo test`.
