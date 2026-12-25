# Módulo 03: Funções, métodos e pattern matching

Página do módulo no site: <https://daniel-dos.github.io/rust/rust-basic/rust-module-3/>

## Objetivo

Organiza o comportamento do programa: funções, retorno e expressões, métodos e funções associadas, os três receptores (`self`, `&self`, `&mut self`), pattern matching, `if let`, `while let`, `let else` e design idiomático com tipos.

Este pacote reúne, em um projeto Cargo independente, os exemplos das aulas e os arquivos do laboratório do módulo. Os snippets foram copiados sem alterações de `static/code/mod3/` do site. Versão de referência: Rust 1.100, edition 2024.

## Estrutura

- `aulas/`: exemplos comentados usados nas aulas.
- `laboratorio/`: arquivos do laboratório (exercícios, desafio e versões com sufixo `-solucao.rs`).

O laboratório é opcional no curso: Refatoração do CRUD em funções e métodos, com validação no construtor, newtype para id e enum de categoria.

## Como rodar

Execute os comandos a partir de `basico/mod03`. O `rust-toolchain.toml` na raiz do repositório fixa o toolchain 1.100.

| Arquivo | Comando |
| --- | --- |
| `aulas/design-estados.rs` | `cargo run --bin aula-design-estados` |
| `aulas/design-newtype.rs` | `cargo run --bin aula-design-newtype` |
| `aulas/funcoes-expressao.rs` | `cargo run --bin aula-funcoes-expressao` |
| `aulas/funcoes-retorno.rs` | `cargo run --bin aula-funcoes-retorno` |
| `aulas/funcoes.rs` | `cargo run --bin aula-funcoes` |
| `aulas/if-let.rs` | `cargo run --bin aula-if-let` |
| `aulas/let-else.rs` | `cargo run --bin aula-let-else` |
| `aulas/metodos-associados.rs` | `cargo run --bin aula-metodos-associados` |
| `aulas/metodos-self.rs` | `cargo run --bin aula-metodos-self` |
| `aulas/metodos.rs` | `cargo run --bin aula-metodos` |
| `aulas/patterns-binding.rs` | `cargo run --bin aula-patterns-binding` |
| `aulas/patterns-estruturas.rs` | `cargo run --bin aula-patterns-estruturas` |
| `aulas/patterns-guards.rs` | `cargo run --bin aula-patterns-guards` |
| `aulas/while-let.rs` | `cargo run --bin aula-while-let` |
| `laboratorio/desafio-solucao.rs` | `cargo run --bin lab-desafio-solucao` |
| `laboratorio/desafio.rs` | `cargo run --bin lab-desafio` |
| `laboratorio/passo-1-funcoes-solucao.rs` | `cargo run --bin lab-passo-1-funcoes-solucao` |
| `laboratorio/passo-1-funcoes.rs` | `cargo run --bin lab-passo-1-funcoes` |
| `laboratorio/passo-2-retorno-solucao.rs` | `cargo run --bin lab-passo-2-retorno-solucao` |
| `laboratorio/passo-2-retorno.rs` | `cargo run --bin lab-passo-2-retorno` |
| `laboratorio/passo-3-metodos-solucao.rs` | `cargo run --bin lab-passo-3-metodos-solucao` |
| `laboratorio/passo-3-metodos.rs` | `cargo run --bin lab-passo-3-metodos` |
| `laboratorio/passo-4-match-solucao.rs` | `cargo run --bin lab-passo-4-match-solucao` |
| `laboratorio/passo-4-match.rs` | `cargo run --bin lab-passo-4-match` |
| `laboratorio/passo-5-if-let-solucao.rs` | `cargo run --bin lab-passo-5-if-let-solucao` |
| `laboratorio/passo-5-if-let.rs` | `cargo run --bin lab-passo-5-if-let` |
| `laboratorio/passo-6-crud-refatorado-solucao.rs` | `cargo run --bin lab-passo-6-crud-refatorado-solucao` |
| `laboratorio/passo-6-crud-refatorado.rs` | `cargo run --bin lab-passo-6-crud-refatorado` |

Exemplo:

```bash
cd basico/mod03
cargo run --bin aula-design-estados
```

## Validação

```bash
cargo check --all-targets
cargo test
```

Todos os arquivos deste módulo compilam, inclusive os de laboratório. Nenhum exemplo precisa ser excluído do build. Os binários têm `fn main` próprio, então `cargo test` compila todos os alvos mas não executa os binários (0 testes).
