# Módulo 08: Módulos, crates e Cargo

Códigos do [Módulo 08 do curso Let's Rust](https://daniel-dos.github.io/rust/rust-basic/rust-module-8/).

**Objetivo:** mostrar módulos e visibilidade, separação entre biblioteca e binário, `Cargo.toml` com dependências, features e um workspace com o CRUD dividido em `crud-core` e `crud-cli`.

## Estrutura

- `crates/crud-core`: biblioteca do laboratório (`dominio`, `repositorio` e `store` opcional via feature).
- `crates/crud-cli`: binário do laboratório e binário auxiliar `semente`.
- `exemplos/crud`: pacote das aulas com a biblioteca `crud` e os binários de exemplo.
- `Cargo.toml`: workspace virtual com `resolver = "3"`.

## Mapa arquivo/aula para comando

| Snippet do site | Destino | Como executar ou validar |
| --- | --- | --- |
| `mod8/lib-exemplo.rs` | `exemplos/crud/src/lib.rs` | `cargo check -p crud` |
| `mod8/main-exemplo.rs` | `exemplos/crud/src/main.rs` | `cargo run -p crud` |
| `mod8/bin-export-exemplo.rs` | `exemplos/crud/src/bin/export.rs` | `cargo run -p crud --bin export` |
| `mod8/features.rs` | `exemplos/crud/src/bin/features.rs` | `cargo run -p crud --bin features` (com feature: `--features crud/relatorios`) |
| `mod8/modulos.rs` | `exemplos/crud/src/bin/modulos.rs` | `cargo run -p crud --bin modulos` |
| `mod8/use-reexport.rs` | `exemplos/crud/src/bin/use-reexport.rs` | `cargo run -p crud --bin use-reexport` |
| `mod8/lab/crud-core-dominio.rs` | `crates/crud-core/src/dominio.rs` | `cargo test -p crud-core` |
| `mod8/lab/crud-core-repositorio.rs` | `crates/crud-core/src/repositorio.rs` | `cargo test -p crud-core` |
| `mod8/lab/crud-core-lib.rs` | `crates/crud-core/src/lib.rs` | `cargo check -p crud-core` |
| `mod8/lab/crud-store.rs` | `crates/crud-core/src/store.rs` | `cargo check -p crud-core --features store` |
| `mod8/lab/crud-cli-main.rs` | `crates/crud-cli/src/main.rs` | `cargo run -p crud-cli` |
| `mod8/lab/semente.rs` | `crates/crud-cli/src/bin/semente.rs` | `cargo run -p crud-cli --bin semente` |

## Validação

```bash
cargo check --all-targets --workspace --all-features
cargo test --workspace --all-features
cargo build --workspace --all-features
```

Validação com todas as features inclui o módulo `store` do laboratório. Para conferir sem a feature:

```bash
cargo check --all-targets --workspace
```

## Notas e adaptações

- O `crates/crud-core/src/lib.rs` recebeu no final as linhas `#[cfg(feature = "store")] pub mod store;`, conforme o passo 4 do laboratório, para que `store.rs` seja compilado sob a feature opcional. O restante do snippet foi preservado.
- O `Cargo.toml` da raiz acrescenta `exemplos/*` aos membros e `rust-version = "1.100"`.
- `exemplos/crud/Cargo.toml` declara as features `relatorios` e `extra` usadas por `features.rs`.
- O laboratório do site também pede um `src/relatorio.rs` como exercício, mas não há snippet correspondente em `static/code/mod8`; apenas os arquivos fornecidos foram espelhados.
- Nenhum serviço externo ou banco de dados é necessário.
- Os comandos `cargo run` acima usam as portas e caminhos padrão do Cargo e não abrem portas de rede.
