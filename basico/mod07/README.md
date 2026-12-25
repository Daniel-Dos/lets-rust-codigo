# Módulo 07: Coleções e iteradores

Página do módulo no site: <https://daniel-dos.github.io/rust/rust-basic/rust-module-7/>

## Objetivo

Vai além do `Vec` e do `HashMap`: operações avançadas de `Vec` e slices, `HashSet`, `BTreeMap`, `BTreeSet`, closures, o trait `Iterator`, adaptadores, consumo com `collect`/`fold`/`partition` e iteradores customizados.

Este pacote reúne, em um projeto Cargo independente, os exemplos das aulas e os arquivos do laboratório do módulo. Os snippets foram copiados sem alterações de `static/code/mod7/` do site. Versão de referência: Rust 1.100, edition 2024.

## Estrutura

- `aulas/`: exemplos comentados usados nas aulas.
- `laboratorio/`: arquivos do laboratório (exercícios, desafio e versões com sufixo `-solucao.rs`).

O laboratório é opcional no curso: Pipeline de pedidos com coleções, closures e iteradores, sem repetir o CRUD do Módulo 02.

## Como rodar

Execute os comandos a partir de `basico/mod07`. O `rust-toolchain.toml` na raiz do repositório fixa o toolchain 1.100.

| Arquivo | Comando |
| --- | --- |
| `aulas/btreemap.rs` | `cargo run --bin aula-btreemap` |
| `aulas/btreeset.rs` | `cargo run --bin aula-btreeset` |
| `aulas/closures-colecoes.rs` | `cargo run --bin aula-closures-colecoes` |
| `aulas/closures-move.rs` | `cargo run --bin aula-closures-move` |
| `aulas/closures.rs` | `cargo run --bin aula-closures` |
| `aulas/collect.rs` | `cargo run --bin aula-collect` |
| `aulas/fold-partition.rs` | `cargo run --bin aula-fold-partition` |
| `aulas/hashset.rs` | `cargo run --bin aula-hashset` |
| `aulas/impl-iterator-retorno.rs` | `cargo run --bin aula-impl-iterator-retorno` |
| `aulas/iterator-adapters.rs` | `cargo run --bin aula-iterator-adapters` |
| `aulas/iterator-basico.rs` | `cargo run --bin aula-iterator-basico` |
| `aulas/iterator-custom.rs` | `cargo run --bin aula-iterator-custom` |
| `aulas/vec-capacidade.rs` | `cargo run --bin aula-vec-capacidade` |
| `aulas/vec-slices.rs` | `cargo run --bin aula-vec-slices` |
| `laboratorio/desafio-solucao.rs` | `cargo run --bin lab-desafio-solucao` |
| `laboratorio/desafio.rs` | `cargo run --bin lab-desafio` |
| `laboratorio/passo-1-colecoes-solucao.rs` | `cargo run --bin lab-passo-1-colecoes-solucao` |
| `laboratorio/passo-1-colecoes.rs` | `cargo run --bin lab-passo-1-colecoes` |
| `laboratorio/passo-2-closures-solucao.rs` | `cargo run --bin lab-passo-2-closures-solucao` |
| `laboratorio/passo-2-closures.rs` | `cargo run --bin lab-passo-2-closures` |
| `laboratorio/passo-3-iteradores-solucao.rs` | `cargo run --bin lab-passo-3-iteradores-solucao` |
| `laboratorio/passo-3-iteradores.rs` | `cargo run --bin lab-passo-3-iteradores` |
| `laboratorio/passo-4-collect-solucao.rs` | `cargo run --bin lab-passo-4-collect-solucao` |
| `laboratorio/passo-4-collect.rs` | `cargo run --bin lab-passo-4-collect` |
| `laboratorio/passo-5-fold-solucao.rs` | `cargo run --bin lab-passo-5-fold-solucao` |
| `laboratorio/passo-5-fold.rs` | `cargo run --bin lab-passo-5-fold` |

Exemplo:

```bash
cd basico/mod07
cargo run --bin aula-btreemap
```

## Validação

```bash
cargo check --all-targets
cargo test
```

Todos os arquivos deste módulo compilam, inclusive os de laboratório. Nenhum exemplo precisa ser excluído do build. Os binários têm `fn main` próprio, então `cargo test` compila todos os alvos mas não executa os binários (0 testes).
