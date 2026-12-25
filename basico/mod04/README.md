# Módulo 04: Ownership, borrowing e lifetimes

Página do módulo no site: <https://daniel-dos.github.io/rust/rust-basic/rust-module-4/>

## Objetivo

Explica o modelo de memória do Rust: stack e heap, ownership, `move`, `Copy`, `clone`, `drop`, referências, empréstimos mutáveis, NLL, slices, lifetimes em funções e structs, `'static` e temporários na edition 2024.

Este pacote reúne, em um projeto Cargo independente, os exemplos das aulas e os arquivos do laboratório do módulo. Os snippets foram copiados sem alterações de `static/code/mod4/` do site. Versão de referência: Rust 1.100, edition 2024.

## Estrutura

- `aulas/`: exemplos comentados usados nas aulas.
- `laboratorio/`: arquivos do laboratório (exercícios, desafio e versões com sufixo `-solucao.rs`).

O laboratório é opcional no curso: Transforma o CRUD em APIs com empréstimo (`&Produto`, `&mut [Produto]`, `&str`, retorno de referência com lifetime e `Vitrine<'a>`).

## Como rodar

Execute os comandos a partir de `basico/mod04`. O `rust-toolchain.toml` na raiz do repositório fixa o toolchain 1.100.

| Arquivo | Comando |
| --- | --- |
| `aulas/clone-copy.rs` | `cargo run --bin aula-clone-copy` |
| `aulas/drop-ordem.rs` | `cargo run --bin aula-drop-ordem` |
| `aulas/lifetime-elision.rs` | `cargo run --bin aula-lifetime-elision` |
| `aulas/lifetime-longest.rs` | `cargo run --bin aula-lifetime-longest` |
| `aulas/lifetime-static.rs` | `cargo run --bin aula-lifetime-static` |
| `aulas/lifetime-struct.rs` | `cargo run --bin aula-lifetime-struct` |
| `aulas/memoria-valores.rs` | `cargo run --bin aula-memoria-valores` |
| `aulas/move.rs` | `cargo run --bin aula-move` |
| `aulas/nll.rs` | `cargo run --bin aula-nll` |
| `aulas/primeira-palavra.rs` | `cargo run --bin aula-primeira-palavra` |
| `aulas/reborrow.rs` | `cargo run --bin aula-reborrow` |
| `aulas/referencias.rs` | `cargo run --bin aula-referencias` |
| `aulas/slices-ranges.rs` | `cargo run --bin aula-slices-ranges` |
| `aulas/slices-vetor.rs` | `cargo run --bin aula-slices-vetor` |
| `aulas/string-capacidade.rs` | `cargo run --bin aula-string-capacidade` |
| `aulas/temporarios-2024.rs` | `cargo run --bin aula-temporarios-2024` |
| `laboratorio/desafio-solucao.rs` | `cargo run --bin lab-desafio-solucao` |
| `laboratorio/desafio.rs` | `cargo run --bin lab-desafio` |
| `laboratorio/passo-1-emprestar-solucao.rs` | `cargo run --bin lab-passo-1-emprestar-solucao` |
| `laboratorio/passo-1-emprestar.rs` | `cargo run --bin lab-passo-1-emprestar` |
| `laboratorio/passo-2-mut-solucao.rs` | `cargo run --bin lab-passo-2-mut-solucao` |
| `laboratorio/passo-2-mut.rs` | `cargo run --bin lab-passo-2-mut` |
| `laboratorio/passo-3-str-solucao.rs` | `cargo run --bin lab-passo-3-str-solucao` |
| `laboratorio/passo-3-str.rs` | `cargo run --bin lab-passo-3-str` |
| `laboratorio/passo-4-slices-solucao.rs` | `cargo run --bin lab-passo-4-slices-solucao` |
| `laboratorio/passo-4-slices.rs` | `cargo run --bin lab-passo-4-slices` |
| `laboratorio/passo-5-lifetimes-solucao.rs` | `cargo run --bin lab-passo-5-lifetimes-solucao` |
| `laboratorio/passo-5-lifetimes.rs` | `cargo run --bin lab-passo-5-lifetimes` |

Exemplo:

```bash
cd basico/mod04
cargo run --bin aula-clone-copy
```

## Validação

```bash
cargo check --all-targets
cargo test
```

Todos os arquivos deste módulo compilam, inclusive os de laboratório. Nenhum exemplo precisa ser excluído do build. Os binários têm `fn main` próprio, então `cargo test` compila todos os alvos mas não executa os binários (0 testes).
