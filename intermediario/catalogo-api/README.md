# catalogo-api: fio condutor acumulativo da trilha intermediária

Workspace Cargo que reúne, no estado final, a evolução estrutural do
`catalogo-api` criado no Módulo 10 do básico ao longo dos dez módulos da
trilha intermediária. É um projeto executável de referência para acompanhar a
mudança de arquitetura módulo a módulo, sem marcos em commits ou tags: o
histórico está em [`docs/evolucao.md`](docs/evolucao.md).

O domínio é o mesmo do laboratório do Módulo 10 do básico: itens com
`id`, `nome` e `precoCentavos`, expostos em `/itens`. O contrato HTTP e as
mensagens de validação foram preservados; o que muda é a infraestrutura ao
redor (Postgres, camadas, mensageria, segurança, performance, cache,
testes e CI).

## Dois papéis na trilha

- **`lets-rust-codigo/intermediario/catalogo-api` (este workspace):** fio
  condutor estrutural e acumulativo. Cobre os marcos dos Módulos 01 a 10 de
  forma enxuta, compila sem serviços externos e serve para consultar como as
  peças se encaixam.
- **`desafio-final-rust/intermediario`:** solução de referência completa do
  projeto final, com o domínio `biblioteca` (autores, livros, empréstimos,
  auditoria, importação CSV) e testes de integração mais amplos.

Os snippets isolados de cada módulo continuam em `intermediario/mod11` a
`mod18`, `mod29` e `mod30`; eles explicam conceitos específicos e não são
substituídos por este workspace.

## Estrutura

- `crates/catalogo-core`: domínio puro (`Item`, `NovoItem`, `Usuario`,
  `NovoUsuario`, `Papel`), validação com a macro `validar_campos!` e testes de
  propriedade com `proptest`. Não depende de `axum`, `sqlx`, `tokio` ou `redis`.
- `crates/catalogo-api`: binário e biblioteca da API, com:
  - `config`: configuração tipada e segredos em `SecretBox`;
  - `db`: pool Postgres e migrations embutidas (`migrations/`);
  - `repo`: único módulo com SQL, incluindo outbox e inbox;
  - `auth`: Argon2id, JWT HS256 e extractor `Autenticado`;
  - `cache`: cache Redis opcional com timeout, circuit breaker, bulkhead,
    fallback e métricas;
  - `messaging`: topologia RabbitMQ, relay do outbox e consumidor idempotente;
  - `routes`, `app`, `state`, `dto`, `error` e `telemetry`: HTTP, Problem
    Details, DTOs serde, estado, logs, métricas e cabeçalhos de segurança;
  - `benches/catalogo.rs`: benchmark com `criterion`.
- `compose.yaml`, `.env.example`, `Dockerfile`, `.dockerignore`, `deny.toml` e
  `.github/workflows/ci.yml`: infraestrutura e CI de exemplo do workspace.

## Como rodar

Requisitos: Rust 1.100 com `rustfmt` e `clippy`, e Docker para os serviços.

```bash
docker compose up --build -d
docker compose ps
curl http://127.0.0.1:8080/health/live
```

O `compose.yaml` sobe Postgres 17, RabbitMQ 4 com management UI em
`http://127.0.0.1:15672` e Redis 8, além da API na porta `8080`. Para rodar só
a infraestrutura e a API local:

```bash
docker compose up -d postgres rabbitmq redis
cp .env.example .env
set -a && . ./.env && set +a
cargo run -p catalogo-api
```

O primeiro administrador é criado no startup quando `usuarios` está vazia,
usando `ADMIN_USER` e `ADMIN_PASSWORD`. Depois disso, os demais usuários são
criados em `POST /usuarios` com token de admin.

## Variáveis de ambiente

| Variável | Padrão | Descrição |
| --- | --- | --- |
| `APP_ADDR` | `0.0.0.0:8080` | Endereço TCP da API |
| `APP_ENV` | `development` | `production` emite logs JSON |
| `APP_MAX_CONEXOES` | `10` | Tamanho máximo do pool |
| `DATABASE_URL` | `postgres://catalogo:catalogo@localhost:5432/catalogo` | Pool da API |
| `MIGRATE_DATABASE_URL` | vazio | Opcional; role separada para migrations |
| `RABBITMQ_URL` | `amqp://guest:guest@localhost:5672/%2f` | Broker AMQP |
| `OUTBOX_INTERVALO_MS` | `500` | Intervalo mínimo entre ciclos do relay |
| `REDIS_URL` | vazio (desativado) | Opcional; URL do cache Redis |
| `CACHE_PREFIXO` | `catalogo:v1` | Prefixo das chaves do cache |
| `JWT_SECRET` | obrigatório | Segredo HMAC-SHA256 com pelo menos 32 bytes |
| `JWT_ISS` / `JWT_AUD` | `catalogo-api` / `catalogo-web` | `iss` e `aud` dos tokens |
| `JWT_EXPIRATION_SECONDS` | `3600` | Validade do token (1 a 86400 s) |
| `CORS_ALLOWED_ORIGINS` | vazio | Origens separadas por vírgula; vazio = mesma origem |
| `ADMIN_USER` / `ADMIN_PASSWORD` | vazio | Bootstrap do primeiro admin |
| `RUST_LOG` | `info` | Filtro do `tracing` |

## Endpoints

| Método | Rota | Acesso | Sucesso | Descrição |
| --- | --- | --- | --- | --- |
| `GET` | `/health/live` | público | 200 | Liveness |
| `GET` | `/health/ready` | público | 200/503 | Verifica Postgres e RabbitMQ; Redis é opcional |
| `GET` | `/metrics` | admin | 200 | Métricas Prometheus |
| `POST` | `/auth/login` | público | 200 | Emite JWT (`access_token`, `token_type`, `expires_in`) |
| `POST` | `/usuarios` | admin | 201 + `Location` | Cria usuário com Argon2id |
| `GET` | `/itens` | público | 200 | Lista itens (cache de lista com versão) |
| `POST` | `/itens` | admin ou bibliotecário | 201 + `Location` | Cria item e grava evento no outbox |
| `GET` | `/itens/{id}` | público | 200 | Busca item (cache-aside) |
| `PUT` | `/itens/{id}` | admin ou bibliotecário | 200 | Atualiza item |
| `DELETE` | `/itens/{id}` | admin ou bibliotecário | 204 | Remove item e grava evento no outbox |

Erros seguem Problem Details (RFC 9457) com `type`, `title`, `status` e
`detail`. Rotas inexistentes devolvem 404 no mesmo formato.

## Cache, mensageria e resiliência

- **Cache Redis opcional:** sem `REDIS_URL` o cache fica desativado. Com a URL,
  itens usam TTL de 300 s com jitter de até 30 s, listagens usam versão
  (`catalogo:v1:itens:versao`) e TTL curto de 5 s. Escritas removem a chave do
  item e incrementam a versão das listagens.
- **Resiliência:** timeout de 200 ms por operação, bulkhead de 32 operações,
  circuit breaker (3 falhas abrem, 5 s até sondar) e fallback silencioso para o
  Postgres. O Redis nunca derruba a API nem o `/health/ready`.
- **Métricas:** `cache_hits_total`, `cache_misses_total`, `cache_erros_total`,
  `cache_fallbacks_total` e `cache_circuit_breaker_estado`.
- **Outbox/inbox:** criar ou remover item grava o evento na mesma transação.
  `messaging` publica eventos pendentes no RabbitMQ e o consumidor registra o
  `event_id` na inbox, ignorando duplicatas. Sem broker, o binário compila e
  inicia; os workers apenas registram avisos de conexão.

## Testes e CI

```bash
cargo check --all-targets
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo build --release
```

Sem serviços externos, `cargo test --workspace` executa os testes unitários,
os `proptest` do core, os testes de tempo pausado do circuit breaker e os
testes de rota que usam pool lazy. Os testes de integração com Redis ficam em
`tests/cache.rs` e são ignorados sem `TEST_REDIS_URL`; o fluxo completo em
`tests/integracao.rs` só roda com `TEST_DATABASE_URL` (e usa RabbitMQ quando
`TEST_RABBITMQ_URL` está definido).

Para rodar a integração de ponta a ponta, suba os serviços e exporte:

```bash
export TEST_DATABASE_URL='postgres://catalogo:catalogo@127.0.0.1:5432/catalogo'
export TEST_RABBITMQ_URL='amqp://guest:guest@127.0.0.1:5672/%2f'
export TEST_REDIS_URL='redis://127.0.0.1:6379/'
cargo test -p catalogo-api --test integracao --test cache
```

O workflow `.github/workflows/ci.yml` é o CI de exemplo do projeto: formatação,
clippy, testes sem serviços, build de release, `cargo deny`, cobertura com
`cargo llvm-cov` e um job de integração com serviços Postgres, RabbitMQ e
Redis. Quando o projeto é a raiz do repositório, esse arquivo roda
diretamente; dentro de `lets-rust-codigo`, o workflow raiz valida o workspace
como um dos projetos.

## Escopo e diferenças em relação à solução completa

Este workspace é intencionalmente enxuto: não tem auditoria, importação CSV,
autores, empréstimos nem role separada obrigatória para runtime. Também não
tem deploy real nem workflow de release. Para a solução completa do projeto
final, com esses itens, consulte `desafio-final-rust/intermediario`. As
decisões de escopo por módulo estão em [`docs/evolucao.md`](docs/evolucao.md).
