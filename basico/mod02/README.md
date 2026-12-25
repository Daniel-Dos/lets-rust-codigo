# Módulo 02: Controle de fluxo, coleções e modelagem de dados

Página do módulo no site: <https://daniel-dos.github.io/rust/rust-basic/rust-module-2/>

## Objetivo

Mostra como o programa decide, repete e guarda dados: `if` como expressão, `loop`, `while` e `for`, `Vec<T>`, `HashMap`, structs com métodos, enums, `Option<T>`, `match` e `if let`.

Este pacote reúne, em um projeto Cargo independente, os exemplos das aulas e os arquivos do laboratório do módulo. Os snippets foram copiados sem alterações de `static/code/mod2/` do site. Versão de referência: Rust 1.100, edition 2024.

## Estrutura

- `aulas/`: exemplos comentados usados nas aulas.
- `laboratorio/`: arquivos do laboratório (exercícios, desafio e versões com sufixo `-solucao.rs`).

O laboratório é opcional no curso: CRUD de produtos em memória com `Vec` e `HashMap`, incluindo estoque, status e práticas por tema.

## Como rodar

Execute os comandos a partir de `basico/mod02`. O `rust-toolchain.toml` na raiz do repositório fixa o toolchain 1.100.

| Arquivo | Comando |
| --- | --- |
| `aulas/controle-if.rs` | `cargo run --bin aula-controle-if` |
| `aulas/controle-loops.rs` | `cargo run --bin aula-controle-loops` |
| `aulas/controle-match.rs` | `cargo run --bin aula-controle-match` |
| `aulas/enum-impl.rs` | `cargo run --bin aula-enum-impl` |
| `aulas/enums-option.rs` | `cargo run --bin aula-enums-option` |
| `aulas/hashmap-entry.rs` | `cargo run --bin aula-hashmap-entry` |
| `aulas/hashmap.rs` | `cargo run --bin aula-hashmap` |
| `aulas/option.rs` | `cargo run --bin aula-option` |
| `aulas/structs-basico.rs` | `cargo run --bin aula-structs-basico` |
| `aulas/structs-metodos.rs` | `cargo run --bin aula-structs-metodos` |
| `aulas/structs-mut.rs` | `cargo run --bin aula-structs-mut` |
| `aulas/vec-get.rs` | `cargo run --bin aula-vec-get` |
| `aulas/vec-iteracao.rs` | `cargo run --bin aula-vec-iteracao` |
| `aulas/vec.rs` | `cargo run --bin aula-vec` |
| `laboratorio/crud_hashmap.rs` | `cargo run --bin lab-crud-hashmap` |
| `laboratorio/crud_vec.rs` | `cargo run --bin lab-crud-vec` |
| `laboratorio/desafio-solucao.rs` | `cargo run --bin lab-desafio-solucao` |
| `laboratorio/desafio.rs` | `cargo run --bin lab-desafio` |
| `laboratorio/pratica-controle-fluxo-solucao.rs` | `cargo run --bin lab-pratica-controle-fluxo-solucao` |
| `laboratorio/pratica-controle-fluxo.rs` | `cargo run --bin lab-pratica-controle-fluxo` |
| `laboratorio/pratica-formas-solucao.rs` | `cargo run --bin lab-pratica-formas-solucao` |
| `laboratorio/pratica-formas.rs` | `cargo run --bin lab-pratica-formas` |
| `laboratorio/pratica-mapas-solucao.rs` | `cargo run --bin lab-pratica-mapas-solucao` |
| `laboratorio/pratica-mapas.rs` | `cargo run --bin lab-pratica-mapas` |
| `laboratorio/pratica-structs-solucao.rs` | `cargo run --bin lab-pratica-structs-solucao` |
| `laboratorio/pratica-structs.rs` | `cargo run --bin lab-pratica-structs` |
| `laboratorio/pratica-vetores-solucao.rs` | `cargo run --bin lab-pratica-vetores-solucao` |
| `laboratorio/pratica-vetores.rs` | `cargo run --bin lab-pratica-vetores` |

Exemplo:

```bash
cd basico/mod02
cargo run --bin aula-controle-if
```

## Validação

```bash
cargo check --all-targets
cargo test
```

Todos os arquivos deste módulo compilam, inclusive os de laboratório. Nenhum exemplo precisa ser excluído do build. Os binários têm `fn main` próprio, então `cargo test` compila todos os alvos mas não executa os binários (0 testes).
