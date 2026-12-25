# Módulo 06: Tratamento de erros

Página do módulo no site: <https://daniel-dos.github.io/rust/rust-basic/rust-module-6/>

## Objetivo

Ensina a lidar com falhas sem exceções: `panic!`, `Result` e `Option`, o operador `?`, erros customizados com `Display`, `Error` e `source`, `thiserror`, `anyhow`, `tracing` e `Box<dyn Error>`.

Este pacote reúne, em um projeto Cargo independente, os exemplos das aulas e os arquivos do laboratório do módulo. Os snippets foram copiados sem alterações de `static/code/mod6/` do site. Versão de referência: Rust 1.100, edition 2024.

## Estrutura

- `aulas/`: exemplos comentados usados nas aulas.
- `laboratorio/`: arquivos do laboratório (exercícios, desafio e versões com sufixo `-solucao.rs`).

O laboratório é opcional no curso: Transforma o CRUD em uma API falível: funções retornam `Result`, erro de domínio com `thiserror`, `main` com `anyhow` e eventos com `tracing`.

## Dependências

Os exemplos de `thiserror`, `anyhow` e `tracing` usam crates externas, já declaradas em `Cargo.toml`:

```toml
[dependencies]
anyhow = "1"
thiserror = "2"
tracing = "0.1"
tracing-subscriber = "0.3"
```

`tracing-subscriber` é necessário para inicializar a saída de logs nos exemplos de `tracing`.

## Como rodar

Execute os comandos a partir de `basico/mod06`. O `rust-toolchain.toml` na raiz do repositório fixa o toolchain 1.100.

| Arquivo | Comando |
| --- | --- |
| `aulas/anyhow-exemplo.rs` | `cargo run --bin aula-anyhow-exemplo` |
| `aulas/erro-api.rs` | `cargo run --bin aula-erro-api` |
| `aulas/erro-customizado.rs` | `cargo run --bin aula-erro-customizado` |
| `aulas/erro-source.rs` | `cargo run --bin aula-erro-source` |
| `aulas/option-vs-result.rs` | `cargo run --bin aula-option-vs-result` |
| `aulas/question-mark.rs` | `cargo run --bin aula-question-mark` |
| `aulas/question-option.rs` | `cargo run --bin aula-question-option` |
| `aulas/result-basico.rs` | `cargo run --bin aula-result-basico` |
| `aulas/thiserror-exemplo.rs` | `cargo run --bin aula-thiserror-exemplo` |
| `aulas/tracing-exemplo.rs` | `cargo run --bin aula-tracing-exemplo` |
| `laboratorio/desafio-solucao.rs` | `cargo run --bin lab-desafio-solucao` |
| `laboratorio/desafio.rs` | `cargo run --bin lab-desafio` |
| `laboratorio/passo-1-question-mark-solucao.rs` | `cargo run --bin lab-passo-1-question-mark-solucao` |
| `laboratorio/passo-1-question-mark.rs` | `cargo run --bin lab-passo-1-question-mark` |
| `laboratorio/passo-2-erro-customizado-solucao.rs` | `cargo run --bin lab-passo-2-erro-customizado-solucao` |
| `laboratorio/passo-2-erro-customizado.rs` | `cargo run --bin lab-passo-2-erro-customizado` |
| `laboratorio/passo-3-thiserror-solucao.rs` | `cargo run --bin lab-passo-3-thiserror-solucao` |
| `laboratorio/passo-3-thiserror.rs` | `cargo run --bin lab-passo-3-thiserror` |
| `laboratorio/passo-4-anyhow-solucao.rs` | `cargo run --bin lab-passo-4-anyhow-solucao` |
| `laboratorio/passo-4-anyhow.rs` | `cargo run --bin lab-passo-4-anyhow` |
| `laboratorio/passo-5-tracing-solucao.rs` | `cargo run --bin lab-passo-5-tracing-solucao` |
| `laboratorio/passo-5-tracing.rs` | `cargo run --bin lab-passo-5-tracing` |

Exemplo:

```bash
cd basico/mod06
cargo run --bin aula-anyhow-exemplo
```

## Validação

```bash
cargo check --all-targets
cargo test
```

Todos os arquivos deste módulo compilam, inclusive os de laboratório. Nenhum exemplo precisa ser excluído do build. Os binários têm `fn main` próprio, então `cargo test` compila todos os alvos mas não executa os binários (0 testes).

