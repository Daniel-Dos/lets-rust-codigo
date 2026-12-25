# Módulo 01: Introdução e fundamentos da linguagem Rust

Página do módulo no site: <https://daniel-dos.github.io/rust/rust-basic/rust-module-1/>

## Objetivo

Apresenta o Rust para quem já programa em outra linguagem: primeiro programa, `cargo`, variáveis e mutabilidade, shadowing, constantes, tipos primitivos, tuplas, arrays e operadores.

Este pacote reúne, em um projeto Cargo independente, os exemplos das aulas e os arquivos do laboratório do módulo. Os snippets foram copiados sem alterações de `static/code/mod1/` do site. Versão de referência: Rust 1.100, edition 2024.

## Estrutura

- `aulas/`: exemplos comentados usados nas aulas.
- `laboratorio/`: arquivos do laboratório (exercícios, desafio e versões com sufixo `-solucao.rs`).

O laboratório é opcional no curso: Hello world, manipulação de variáveis, tipos, tuplas e arrays.

## Como rodar

Execute os comandos a partir de `basico/mod01`. O `rust-toolchain.toml` na raiz do repositório fixa o toolchain 1.100.

| Arquivo | Comando |
| --- | --- |
| `aulas/constantes.rs` | `cargo run --bin aula-constantes` |
| `aulas/hello-world.rs` | `cargo run --bin aula-hello-world` |
| `aulas/operadores.rs` | `cargo run --bin aula-operadores` |
| `aulas/sombreamento.rs` | `cargo run --bin aula-sombreamento` |
| `aulas/tipos-primitivos.rs` | `cargo run --bin aula-tipos-primitivos` |
| `aulas/tuplas-arrays.rs` | `cargo run --bin aula-tuplas-arrays` |
| `aulas/variaveis.rs` | `cargo run --bin aula-variaveis` |
| `laboratorio/desafio-solucao.rs` | `cargo run --bin lab-desafio-solucao` |
| `laboratorio/desafio.rs` | `cargo run --bin lab-desafio` |
| `laboratorio/hello-world.rs` | `cargo run --bin lab-hello-world` |
| `laboratorio/shadowing-solucao.rs` | `cargo run --bin lab-shadowing-solucao` |
| `laboratorio/shadowing.rs` | `cargo run --bin lab-shadowing` |
| `laboratorio/tipos-solucao.rs` | `cargo run --bin lab-tipos-solucao` |
| `laboratorio/tipos.rs` | `cargo run --bin lab-tipos` |
| `laboratorio/tuplas-solucao.rs` | `cargo run --bin lab-tuplas-solucao` |
| `laboratorio/tuplas.rs` | `cargo run --bin lab-tuplas` |
| `laboratorio/variaveis-solucao.rs` | `cargo run --bin lab-variaveis-solucao` |
| `laboratorio/variaveis.rs` | `cargo run --bin lab-variaveis` |

Exemplo:

```bash
cd basico/mod01
cargo run --bin aula-constantes
```

## Validação

```bash
cargo check --all-targets
cargo test
```

Todos os arquivos deste módulo compilam, inclusive os de laboratório. Nenhum exemplo precisa ser excluído do build. Os binários têm `fn main` próprio, então `cargo test` compila todos os alvos mas não executa os binários (0 testes).
