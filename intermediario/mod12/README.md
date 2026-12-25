# Trilha intermediária, Módulo 02: async e Tokio avançados

Página do módulo no site:
<https://daniel-dos.github.io/rust/rust-middle/rust-module-2/>

Este projeto reúne, como binários Cargo independentes, os exemplos das aulas do
Módulo 02 da trilha intermediária do curso Let's Rust e todos os passos e
soluções do laboratório opcional `importador-async`. Os arquivos em `aulas/` e
`laboratorio/` são cópia fiel dos snippets de `static/code/mod12/` do site.

## Objetivo do módulo

Praticar Tokio além do básico: runtime `multi_thread` e `current_thread`,
`JoinSet`, `spawn_blocking`, cancelamento com `abort` e `select!`, timeout,
retry e backoff, canais `mpsc`, `watch`, `Notify`, `Semaphore`, futures `!Send`
com `LocalSet`/`spawn_local` e runtime manual com `block_on`.

## Estrutura

```text
mod12/
├── Cargo.toml
├── aulas/
└── laboratorio/
```

## Arquivo para binário

| Arquivo do site | Arquivo local | Binário | Tema |
| --- | --- | --- | --- |
| `static/code/mod12/runtime-tasks.rs` | `aulas/runtime-tasks.rs` | `aula-runtime-tasks` | `current_thread`, `JoinSet` e `spawn_blocking` |
| `static/code/mod12/cancelamento.rs` | `aulas/cancelamento.rs` | `aula-cancelamento` | `abort` e `select!` |
| `static/code/mod12/retry-backoff.rs` | `aulas/retry-backoff.rs` | `aula-retry-backoff` | retry com backoff exponencial e teto |
| `static/code/mod12/canais-tokio.rs` | `aulas/canais-tokio.rs` | `aula-canais-tokio` | `mpsc`, `watch`, `Notify` e `Semaphore` |
| `static/code/mod12/local-futures.rs` | `aulas/local-futures.rs` | `aula-local-futures` | `LocalSet` e `spawn_local` |
| `static/code/mod12/runtime-manual.rs` | `aulas/runtime-manual.rs` | `aula-runtime-manual` | `Builder::new_current_thread` e `block_on` |
| `static/code/mod12/lab/passo-1-fila.rs` | `laboratorio/passo-1-fila.rs` | `lab-passo-1-fila` | laboratório, passo 1 (TODO) |
| `static/code/mod12/lab/passo-1-fila-solucao.rs` | `laboratorio/passo-1-fila-solucao.rs` | `lab-passo-1-fila-solucao` | laboratório, passo 1 (solução) |
| `static/code/mod12/lab/passo-2-workers.rs` | `laboratorio/passo-2-workers.rs` | `lab-passo-2-workers` | laboratório, passo 2 (TODO) |
| `static/code/mod12/lab/passo-2-workers-solucao.rs` | `laboratorio/passo-2-workers-solucao.rs` | `lab-passo-2-workers-solucao` | laboratório, passo 2 (solução) |
| `static/code/mod12/lab/passo-3-timeout-retry.rs` | `laboratorio/passo-3-timeout-retry.rs` | `lab-passo-3-timeout-retry` | laboratório, passo 3 (TODO) |
| `static/code/mod12/lab/passo-3-timeout-retry-solucao.rs` | `laboratorio/passo-3-timeout-retry-solucao.rs` | `lab-passo-3-timeout-retry-solucao` | laboratório, passo 3 (solução) |
| `static/code/mod12/lab/passo-4-semaphore.rs` | `laboratorio/passo-4-semaphore.rs` | `lab-passo-4-semaphore` | laboratório, passo 4 (TODO) |
| `static/code/mod12/lab/passo-4-semaphore-solucao.rs` | `laboratorio/passo-4-semaphore-solucao.rs` | `lab-passo-4-semaphore-solucao` | laboratório, passo 4 (solução) |
| `static/code/mod12/lab/passo-5-shutdown.rs` | `laboratorio/passo-5-shutdown.rs` | `lab-passo-5-shutdown` | laboratório, passo 5 (TODO) |
| `static/code/mod12/lab/passo-5-shutdown-solucao.rs` | `laboratorio/passo-5-shutdown-solucao.rs` | `lab-passo-5-shutdown-solucao` | laboratório, passo 5 (solução) |

## Comandos

Dentro de `intermediario/mod12/`:

```bash
cargo check --all-targets
cargo test
cargo run --bin aula-runtime-tasks
cargo run --bin lab-passo-1-fila-solucao
cargo run --bin lab-passo-5-shutdown-solucao
```

## Relação com o Módulo 10 do básico

Este módulo reúne exemplos isolados e o laboratório opcional; ele não depende do
workspace `basico/mod10` nem altera o `catalogo-api` que você construiu lá. A
evolução contínua do `catalogo-api` descrita no site é feita no seu próprio
projeto, seguindo a seção **Aplicando no `catalogo-api`** do respectivo
laboratório. A implementação integrada de referência da trilha intermediária,
com Postgres, JWT/Argon2id, mensageria e profiling, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
(domínio `biblioteca`), não neste diretório.

## Notas

- Toolchain: Rust 1.100 (arquivo `rust-toolchain.toml` na raiz do repositório),
  edition 2024, `publish = false`.
- Dependência única: `tokio = "1.54.1"`, alinhada a
  `desafio-final-rust/intermediario/Cargo.toml`, com as features usadas pelos
  snippets: `macros`, `rt`, `rt-multi-thread`, `time` e `sync`. Nenhum
  snippet usa `signal`, `io-util`, `tokio-util` ou `futures`.
- `[lints.rust] dead_code = "allow"` no `Cargo.toml` mantém o build sem
  warnings. Os passos iniciais do laboratório são incompletos de propósito e
  alguns `Bruto` mantêm campos do enunciado que a solução ainda não lê; a
  alternativa seria editar os snippets, o que quebraria o espelhamento fiel do
  site.
- Os passos 1 a 4 são cumulativos: a solução de um passo é o ponto de partida
  do próximo, como na página do laboratório.
- Os arquivos mantêm a formatação original do site, sem `rustfmt`.
