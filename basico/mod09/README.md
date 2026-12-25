# Módulo 09: Testes e qualidade de código

Códigos do [Módulo 09 do curso Let's Rust](https://daniel-dos.github.io/rust/rust-basic/rust-module-9/).

**Objetivo:** executar testes unitários, testes de integração, doc tests, fixtures e testes orientados a tabela usando o `crud-core` e crates de exemplo.

## Estrutura

- `crates/crud-core`: biblioteca do laboratório, com testes unitários em `dominio.rs` e `repositorio.rs`, helpers em `tests/common/mod.rs`, testes de integração em `tests/repositorio.rs` e os testes de integração e tabela das aulas em `tests/integracao.rs` e `tests/fixtures_tabela.rs`.
- `exemplos/calculadora`: crate `calculadora` com os doc tests de `doc-tests.rs`.
- `exemplos/desconto`: crate `desconto` com os testes unitários de `testes-unitarios.rs`.
- `exemplos/demos`: binários `asserts`, `clippy` e `fixtures-demo`.
- `Cargo.toml`: workspace virtual com `resolver = "3"`.

## Mapa arquivo/aula para comando

| Snippet do site | Destino | Como executar ou validar |
| --- | --- | --- |
| `mod9/asserts.rs` | `exemplos/demos/src/bin/asserts.rs` | `cargo run -p demos --bin asserts` |
| `mod9/clippy.rs` | `exemplos/demos/src/bin/clippy.rs` | `cargo run -p demos --bin clippy` |
| `mod9/fixtures-demo.rs` | `exemplos/demos/src/bin/fixtures-demo.rs` | `cargo run -p demos --bin fixtures-demo` |
| `mod9/testes-unitarios.rs` | `exemplos/desconto/src/lib.rs` | `cargo test -p desconto` |
| `mod9/doc-tests.rs` | `exemplos/calculadora/src/lib.rs` | `cargo test -p calculadora --doc` |
| `mod9/lab/doc-test-lib.rs` | `crates/crud-core/src/lib.rs` | `cargo test -p crud-core --doc` |
| `mod9/lab/dominio-testes.rs` | `crates/crud-core/src/dominio.rs` | `cargo test -p crud-core --lib` |
| `mod9/lab/repositorio-testes.rs` | `crates/crud-core/src/repositorio.rs` | `cargo test -p crud-core --lib` |
| `mod9/lab/integracao-testes.rs` | `crates/crud-core/tests/repositorio.rs` | `cargo test -p crud-core --test repositorio` |
| `mod9/lab/common-mod.rs` e `mod9/tests-common-mod.rs` | `crates/crud-core/tests/common/mod.rs` | usado por `--test repositorio` e `--test integracao` |
| `mod9/testes-integracao.rs` | `crates/crud-core/tests/integracao.rs` | `cargo test -p crud-core --test integracao` e `cargo test -p crud-core --test integracao -- --ignored` |
| `mod9/fixtures-tabela.rs` | `crates/crud-core/tests/fixtures_tabela.rs` | `cargo test -p crud-core --test fixtures_tabela` |

## Validação

```bash
cargo check --all-targets --workspace
cargo test --workspace
cargo build --workspace
```

Comandos úteis para reproduzir as aulas:

```bash
cargo test -p crud-core --lib
cargo test -p crud-core --test repositorio -- --test-threads=1
cargo test -p crud-core --test integracao -- --ignored
cargo test -p crud-core --doc
cargo test -p calculadora --doc
```

## Notas e adaptações

- Os dois snippets que representavam `tests/common/mod.rs` (o da aula de integração e o do laboratório) foram reunidos em `crates/crud-core/tests/common/mod.rs`, mantendo os helpers `repositorio_vazio` e `repositorio_com_produtos`. Sem a união, os dois arquivos colidiriam no mesmo caminho e um teste não enxergaria o helper do outro.
- Os snippets de testes de integração das aulas foram espelhados como `tests/integracao.rs` e `tests/fixtures_tabela.rs` para não colidirem com o alvo `tests/repositorio.rs` do laboratório. O conteúdo dos testes foi preservado.
- `crates/crud-core/Cargo.toml` e `exemplos/desconto/Cargo.toml` usam `[lints.rust] dead_code = "allow"`: os helpers de `tests/common/mod.rs` e a função privada `normalizar` são usados apenas por testes, e sem isso o Cargo emite avisos de código morto no build normal. Nenhum snippet foi alterado por causa disso.
- O teste `carga_grande` está marcado com `#[ignore]` no snippet e roda com `cargo test -p crud-core --test integracao -- --ignored`.
- Nenhum serviço externo ou banco de dados é necessário.
