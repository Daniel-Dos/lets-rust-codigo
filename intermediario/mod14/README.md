# Módulo 14: Postgres e `sqlx`

Códigos das aulas e do laboratório opcional do módulo 4 da trilha intermediária:
[/rust-middle/rust-module-4/](https://daniel-dos.github.io/rust/rust-middle/rust-module-4/).

## Objetivo

Levar o `catalogo-api` de SQLite para PostgreSQL com `sqlx` 0.9: pool de
conexões, migrations versionadas, queries verificadas em compilação,
transações com isolamento e mapeamento de erros do banco. Os exemplos usam um
Postgres real e não rodam no Playground.

## Estrutura

Cada arquivo `.rs` é um binário independente, registrado no `Cargo.toml`. Os
snippets foram copiados do site sem passar por `rustfmt`.

| Origem | Binário | Tema |
| --- | --- | --- |
| `aulas/postgres-pool.rs` | `aula-postgres-pool` | conexão com `PgPool` e `query_as` |
| `aulas/pool-migrations.rs` | `aula-pool-migrations` | opções do pool e `sqlx::migrate!` |
| `aulas/queries-compile-time.rs` | `aula-queries-compile-time` | `query!`, `query_as!`, `query_scalar!` |
| `aulas/filtro-dinamico.rs` | `aula-filtro-dinamico` | `QueryBuilder` e allowlist |
| `aulas/transacao-estoque.rs` | `aula-transacao-estoque` | transação, `RETURNING` e rollback no drop |
| `aulas/isolamento-serializavel.rs` | `aula-isolamento-serializavel` | `begin_with` e `SERIALIZABLE` |
| `aulas/upsert-erros.rs` | `aula-upsert-erros` | `ON CONFLICT` e SQLSTATE |
| `laboratorio/passo-1-pool-migrations.rs` | `lab-passo-1-pool-migrations` | exercício: pool e migrations |
| `laboratorio/passo-1-pool-migrations-solucao.rs` | `lab-passo-1-pool-migrations-solucao` | solução do passo 1 |
| `laboratorio/passo-2-repositorio.rs` | `lab-passo-2-repositorio` | exercício: repositório com `query_as!` |
| `laboratorio/passo-2-repositorio-solucao.rs` | `lab-passo-2-repositorio-solucao` | solução do passo 2 |
| `laboratorio/passo-3-transacao.rs` | `lab-passo-3-transacao` | exercício: transação do pedido |
| `laboratorio/passo-3-transacao-solucao.rs` | `lab-passo-3-transacao-solucao` | solução do passo 3 |
| `laboratorio/passo-4-upsert-erros.rs` | `lab-passo-4-upsert-erros` | exercício: upsert e erros |
| `laboratorio/passo-4-upsert-erros-solucao.rs` | `lab-passo-4-upsert-erros-solucao` | solução do passo 4 |

Diretórios de apoio:

- `migrations/0001_criar_produtos.sql` e `migrations/0002_criar_pedidos.sql`:
  schema usado por `sqlx::migrate!("./migrations")` e para gerar o cache.
- `.sqlx/`: cache offline das queries das macros, gerado com
  `cargo sqlx prepare` contra o schema das migrations.

## Validação

Sem banco e sem `DATABASE_URL` (o `.sqlx/` versionado é usado no build):

```bash
cargo check --all-targets
cargo test
```

## Executando os exemplos

Os binários precisam de um PostgreSQL e de `DATABASE_URL`, por exemplo:

```bash
docker run --name catalogo-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

export DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
cargo run --bin aula-pool-migrations
```

Notas:

- `aula-pool-migrations` e `lab-passo-1-pool-migrations-solucao` aplicam as
  migrations ao rodar. O exercício `lab-passo-1-pool-migrations` ainda não
  aplica; rode-o depois de migrar o banco.
- Os demais exemplos e passos assumem o schema criado e os três produtos de
  exemplo descritos na aula (SKU-001, SKU-002 e SKU-003). Os passos do
  laboratório têm uma função `preparar` que recria o cenário.
- O caminho de `sqlx::migrate!("./migrations")` é relativo à raiz deste crate
  (`intermediario/mod14`).
- `cargo check` e `cargo test` não abrem conexão com o banco. Se editar as
  queries nas macros ou as migrations, regenere o cache com
  `DATABASE_URL=... cargo sqlx prepare` e versione `.sqlx/` junto.

## Relação com o Módulo 10 do básico

Este módulo reúne exemplos isolados e o laboratório opcional; ele não depende do
workspace `basico/mod10` nem altera o `catalogo-api` que você construiu lá. A
evolução contínua do `catalogo-api` descrita no site é feita no seu próprio
projeto, seguindo a seção **Aplicando no `catalogo-api`** do respectivo
laboratório. A implementação integrada de referência da trilha intermediária,
com Postgres, JWT/Argon2id, mensageria e profiling, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
(domínio `biblioteca`), não neste diretório.
