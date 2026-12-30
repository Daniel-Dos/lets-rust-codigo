# Evolução do `catalogo-api` por módulo

Este workspace existe para mostrar o estado final acumulado do `catalogo-api`
da trilha intermediária. Ele não tem marcos em commits, branches ou tags: a
leitura é feita por este documento e pelo código atual. Cada seção indica o
que mudou estruturalmente, os arquivos principais, o que ficou apenas nos
snippets isolados de `lets-rust-codigo` e o que foi deliberadamente
simplificado em relação à solução completa de `desafio-final-rust/intermediario`.

O domínio continua sendo o do Módulo 10 do básico: `Item { id, nome,
preco_centavos }`, o payload JSON `{ "nome", "precoCentavos" }` e as rotas
`/itens`. O crate `catalogo-core` é puro; `catalogo-api` reúne infraestrutura.

## Tabela de marcos

| Módulo | Mudança estrutural | Arquivos principais | O que ficou nos snippets isolados |
| --- | --- | --- | --- |
| 01: Threads, canais e atomics | A API já nasce sobre Tokio e `axum`; a concorrência aparece no runtime async, no worker de mensageria e no `spawn_blocking` do hash de senha. Não foi criado código artificial de threads. | `main.rs`, `auth.rs`, `messaging.rs` | Canais, `Arc<Mutex<_>>`, `AtomicUsize` e escopo em `intermediario/mod11`. |
| 02: Async e Tokio | Runtime `#[tokio::main]`, `spawn_blocking` para Argon2id, `tokio::time::timeout` no health check e no cache, `CancellationToken` nos workers e `tokio::select!` no encerramento. | `main.rs`, `auth.rs`, `cache/`, `messaging.rs`, `telemetry.rs` | `select!`, `JoinSet`, `spawn_blocking`, `Interval` e backpressure em `intermediario/mod12`. |
| 03: Macros | A macro `validar_campos!` acumula erros de campos do domínio e é usada por `NovoItem` e `NovoUsuario`. | `crates/catalogo-core/src/validacao.rs`, `crates/catalogo-core/src/lib.rs` | Macros de declaração e proc-macros em `intermediario/mod13`; aqui só a macro de validação necessária ao domínio. |
| 04: Postgres e `sqlx` | SQLite do Módulo 10 do básico é substituído por Postgres: pool, migrations `0001` a `0003` e SQL com `$1`. A role de runtime pode ser a mesma do banco local; `MIGRATE_DATABASE_URL` já permite separar a role de migrations. | `db.rs`, `repo.rs`, `migrations/`, `compose.yaml` | Queries offline, transações, `sqlx::query_as` e testes de repositório em `intermediario/mod14`. |
| 05: Camadas e `serde` | `catalogo-core` deixa de depender de HTTP e banco; entram `config` tipada com `SecretBox`, `dto` com `serde`, `repo` como único módulo com SQL, `state` e composição em `main.rs`. | `config.rs`, `dto.rs`, `state.rs`, `app.rs`, `main.rs` | Composition root com traits, `serde` avançado e `flatten` em `intermediario/mod15`; aqui a composição é direta, sem trait extra. |
| 06: RabbitMQ, outbox e inbox | Entram as tabelas `outbox_evento` e `inbox_evento`, o registro transacional do evento ao criar/remover item, a topologia RabbitMQ com DLQ, o relay e o consumidor idempotente. Sem broker, tudo compila e os workers apenas falham ao conectar. | `messaging.rs`, `repo.rs`, `migrations/0003_outbox_inbox.sql`, `main.rs` | SQS/Floci, DLQ detalhada e testes com broker real em `intermediario/mod16`. Aqui não há tabela de notificações nem payload de empréstimo. |
| 07: Segurança | Entram Argon2id, JWT HS256 com `iss`/`aud`/`exp`, extractor `Autenticado`, papéis `admin`, `bibliotecario` e `leitor`, CORS, cabeçalhos de segurança, request id e logs sem segredos; `SecretBox` protege URLs e segredos. | `auth.rs`, `config.rs`, `app.rs`, `telemetry.rs`, `routes.rs` | Rate limit, CSRF, criptografia e auditoria detalhada em `intermediario/mod17`. `/metrics` exige admin. |
| 08: Performance e profiling | Perfil `release` com `lto = "thin"`, `codegen-units = 1` e `strip`; perfil `profiling` com debug; benchmark `criterion` de validação e serialização. | `Cargo.toml` (raiz), `crates/catalogo-api/benches/catalogo.rs` | `rayon`, `pprof`, otimizações de alocação e benchmarks dos snippets em `intermediario/mod18`. |
| 09: Cache, Redis e resiliência | Entra o módulo `cache` com cliente Redis lazy, TTL com jitter, listagens versionadas, invalidação após escrita, timeout, bulkhead, circuit breaker com testes de tempo pausado, fallback e métricas de baixa cardinalidade. `REDIS_URL` é opcional. | `cache/mod.rs`, `cache/breaker.rs`, `routes.rs`, `repo.rs`, `config.rs` | Cache genérico, breaker isolado e laboratório Redis em `intermediario/mod29`; a solução completa de produção fica em `desafio-final-rust/intermediario`. |
| 10: Testes avançados e entrega contínua | Entram `proptest` no core, teste de integração atrás de variáveis de ambiente, teste de tempo pausado do breaker, workflow de CI com fmt, clippy, testes, release, `cargo deny` e cobertura. | `crates/catalogo-core/tests/propriedades.rs`, `crates/catalogo-api/tests/`, `.github/workflows/ci.yml`, `deny.toml` | Workflow de release com GHCR, deploy, smoke test e rollback em `intermediario/mod30` e em `desafio-final-rust`. |

## Decisões de escopo

- **Módulos 01 e 02:** não viraram código isolado no workspace. A arquitetura
  já é assíncrona e usa `tokio` em `main.rs`, no cache, no health check e no
  hash de senha. Criar exemplos artificiais de threads ou canais aqui só
  aumentaria a superfície sem refletir o serviço; eles continuam nos snippets
  de `mod11` e `mod12`.
- **Sem marcos em Git:** você pode ler o estado final e comparar com o seu
  próprio `catalogo-api` usando a tabela acima. As seções "Aplicando no
  `catalogo-api`" dos laboratórios no site descrevem a ordem didática.
- **Domínio preservado:** os nomes `Item`, `NovoItem`, `precoCentavos` e as
  rotas `/itens` são os do Módulo 10 do básico. A solução `biblioteca` do
  desafio final é outro projeto, com autores, livros e empréstimos.
- **Segurança enxuta:** autenticação e autorização cobrem o serviço, mas não há
  auditoria, importação CSV nem gestão completa de usuários. `/metrics` exige
  admin; o bootstrap do primeiro admin usa `ADMIN_USER` e `ADMIN_PASSWORD`.
- **Mensageria enxuta:** o outbox registra `item.criado` e `item.removido`; a
  inbox garante idempotência e o consumidor registra log e métrica. Não há
  tabela de notificações nem envio externo.
- **Integração sob demanda:** os testes que precisam de Postgres, RabbitMQ ou
  Redis são pulados quando as variáveis `TEST_*` não existem. Assim
  `cargo test --workspace` passa sem infraestrutura, como nos snippets dos
  módulos 09 e 10.
- **CI de exemplo:** o workflow em `.github/workflows/ci.yml` é o CI do
  projeto quando ele está na raiz de um repositório. Dentro de
  `lets-rust-codigo`, o workflow raiz valida o workspace junto com os módulos.
  Não há deploy real nem publicação de imagem neste workspace.
- **Sem `serde` no core:** o core usa `serde` apenas nos tipos do contrato
  JSON (`Item`, `NovoItem`, `ErroValidacao`), sem depender de HTTP ou banco.
- **Sem role obrigatória no compose:** o compose usa a mesma role `catalogo`
  para simplificar. Em produção ou no desafio final, `MIGRATE_DATABASE_URL`
  separa a role de DDL da role de runtime.

## O que ainda está nos snippets ou no desafio final

- Exemplos de `select!`, canais, atomics e `JoinSet`: `intermediario/mod11` e
  `mod12`.
- Queries offline e migrações com role separada: `intermediario/mod14` e
  `desafio-final-rust/intermediario`.
- Trait de repositório e composition root genérico: `intermediario/mod15`.
- SQS, DLQ, idempotência com notificações e testes com broker: `mod16` e o
  desafio final.
- Rate limit, criptografia, auditoria e hardening completo: `mod17` e o
  desafio final.
- `rayon`, `pprof` e tuning fino: `mod18`.
- Cache genérico, breaker isolado e laboratório completo de Redis: `mod29` e o
  desafio final.
- Workflow de release, GHCR, deploy, smoke test e rollback: `mod30` e
  `desafio-final-rust/.github/workflows/release.yml`.
