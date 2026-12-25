# Trilha intermediária, Módulo 01: threads, escopo, canais, estado compartilhado e atomics

Página do módulo no site:
<https://daniel-dos.github.io/rust/rust-middle/rust-module-1/>

Este projeto reúne, como binários Cargo independentes, os exemplos de código das
aulas do Módulo 01 da trilha intermediária do curso Let's Rust e o estado
inicial do laboratório opcional. Os arquivos em `aulas/`, `laboratorio/` e
`nao-compila/` são cópia fiel dos snippets de `static/code/mod11/` do site.

## Objetivo do módulo

Praticar threads do sistema operacional em Rust: `spawn` e `join`,
`thread::scope`, canais `mpsc`, estado compartilhado com `Arc` e `Mutex`,
`RwLock` e coordenação com `AtomicUsize` e `AtomicBool`.

## Estrutura

```text
mod11/
├── Cargo.toml
├── aulas/
├── laboratorio/
└── nao-compila/
```

## Arquivo para binário

| Arquivo do site | Arquivo local | Binário | Tema |
| --- | --- | --- | --- |
| `static/code/mod11/spawn-join.rs` | `aulas/spawn-join.rs` | `aula-spawn-join` | `thread::spawn` e `join` |
| `static/code/mod11/spawn-join-panic.rs` | `aulas/spawn-join-panic.rs` | `aula-spawn-join-panic` | panic em thread e `join` devolvendo `Err` |
| `static/code/mod11/threads-scope.rs` | `aulas/threads-scope.rs` | `aula-threads-scope` | `thread::scope` e empréstimo entre threads |
| `static/code/mod11/canais.rs` | `aulas/canais.rs` | `aula-canais` | `mpsc::channel`, `sync_channel` e backpressure |
| `static/code/mod11/estado-compartilhado.rs` | `aulas/estado-compartilhado.rs` | `aula-estado-compartilhado` | `Arc`, `Mutex` e `RwLock` |
| `static/code/mod11/atomics.rs` | `aulas/atomics.rs` | `aula-atomics` | `AtomicUsize`, `AtomicBool` e `Ordering` |
| `static/code/mod11/importador-inicial.rs` | `laboratorio/importador-inicial.rs` | `lab-importador-inicial` | estado inicial com TODO do laboratório opcional `importador-produtos` |
| `static/code/mod11/erro-e0373.rs` | `nao-compila/erro-e0373.rs` | não entra no build | erro E0373 proposital para explicar `move` em `thread::spawn` |

## Comandos

Dentro de `intermediario/mod11/`:

```bash
cargo check --all-targets
cargo test
cargo run --bin aula-spawn-join
cargo run --bin aula-canais
cargo run --bin lab-importador-inicial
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
- Nenhuma dependência externa: todos os bins usam apenas `std`.
- `nao-compila/erro-e0373.rs` está fora do build de propósito. Para reproduzir
  o erro `E0373` sem buildar o projeto:
  `rustc --edition 2024 --crate-type bin nao-compila/erro-e0373.rs`.
- `laboratorio/importador-inicial.rs` é o ponto de partida do laboratório
  opcional; o site não publica solução para esse módulo, só o arquivo inicial
  com os TODOs.
- Os arquivos mantêm a formatação original do site, sem `rustfmt`.
