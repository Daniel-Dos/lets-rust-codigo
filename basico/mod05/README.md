# Módulo 05: Traits e generics

Página do módulo no site: <https://daniel-dos.github.io/rust/rust-basic/rust-module-5/>

## Objetivo

Generaliza comportamento: funções, structs e enums genéricos, monomorphization, traits com métodos obrigatórios e default, trait bounds, `impl Trait`, traits da biblioteca padrão, `&dyn`, `Box<dyn>` e associated types.

Este pacote reúne, em um projeto Cargo independente, os exemplos das aulas e os arquivos do laboratório do módulo. Os snippets foram copiados sem alterações de `static/code/mod5/` do site. Versão de referência: Rust 1.100, edition 2024.

## Estrutura

- `aulas/`: exemplos comentados usados nas aulas.
- `laboratorio/`: arquivos do laboratório (exercícios, desafio e versões com sufixo `-solucao.rs`).

O laboratório é opcional no curso: Transforma o CRUD em um repositório genérico com traits, bounds, trait objects e relatório heterogêneo.

## Como rodar

Execute os comandos a partir de `basico/mod05`. O `rust-toolchain.toml` na raiz do repositório fixa o toolchain 1.100.

| Arquivo | Comando |
| --- | --- |
| `aulas/associated-type.rs` | `cargo run --bin aula-associated-type` |
| `aulas/bounds.rs` | `cargo run --bin aula-bounds` |
| `aulas/dyn-associated.rs` | `cargo run --bin aula-dyn-associated` |
| `aulas/dyn-box.rs` | `cargo run --bin aula-dyn-box` |
| `aulas/dyn-param.rs` | `cargo run --bin aula-dyn-param` |
| `aulas/from-into.rs` | `cargo run --bin aula-from-into` |
| `aulas/generics-funcao.rs` | `cargo run --bin aula-generics-funcao` |
| `aulas/generics-monomorphization.rs` | `cargo run --bin aula-generics-monomorphization` |
| `aulas/generics-struct.rs` | `cargo run --bin aula-generics-struct` |
| `aulas/impl-trait-retorno.rs` | `cargo run --bin aula-impl-trait-retorno` |
| `aulas/traits-default.rs` | `cargo run --bin aula-traits-default` |
| `aulas/traits-resumo.rs` | `cargo run --bin aula-traits-resumo` |
| `aulas/traits-std.rs` | `cargo run --bin aula-traits-std` |
| `laboratorio/desafio-solucao.rs` | `cargo run --bin lab-desafio-solucao` |
| `laboratorio/desafio.rs` | `cargo run --bin lab-desafio` |
| `laboratorio/passo-1-traits-solucao.rs` | `cargo run --bin lab-passo-1-traits-solucao` |
| `laboratorio/passo-1-traits.rs` | `cargo run --bin lab-passo-1-traits` |
| `laboratorio/passo-2-generico-solucao.rs` | `cargo run --bin lab-passo-2-generico-solucao` |
| `laboratorio/passo-2-generico.rs` | `cargo run --bin lab-passo-2-generico` |
| `laboratorio/passo-3-default-solucao.rs` | `cargo run --bin lab-passo-3-default-solucao` |
| `laboratorio/passo-3-default.rs` | `cargo run --bin lab-passo-3-default` |
| `laboratorio/passo-4-dyn-solucao.rs` | `cargo run --bin lab-passo-4-dyn-solucao` |
| `laboratorio/passo-4-dyn.rs` | `cargo run --bin lab-passo-4-dyn` |
| `laboratorio/passo-5-generica-solucao.rs` | `cargo run --bin lab-passo-5-generica-solucao` |
| `laboratorio/passo-5-generica.rs` | `cargo run --bin lab-passo-5-generica` |

Exemplo:

```bash
cd basico/mod05
cargo run --bin aula-associated-type
```

## Validação

```bash
cargo check --all-targets
cargo test
```

Todos os arquivos deste módulo compilam, inclusive os de laboratório. Nenhum exemplo precisa ser excluído do build. Os binários têm `fn main` próprio, então `cargo test` compila todos os alvos mas não executa os binários (0 testes).
