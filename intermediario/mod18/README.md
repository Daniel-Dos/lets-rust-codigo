# Módulo 18: Performance e profiling

Códigos espelhados do site do curso: [Módulo 8 da trilha intermediária](https://daniel-dos.github.io/rust/rust-middle/rust-module-8/).

**Objetivo do módulo:** medir antes de otimizar com `criterion` e `black_box`, diagnosticar com contadores de alocação, `dhat`, `pprof` e métricas do Tokio, reduzir alocações e clones, paralelizar CPU-bound com `rayon` e validar o perfil de release com LTO.

O diretório é um workspace Cargo com dois pacotes:

- `aulas/`: exemplos das aulas (`mod18-aulas`).
- `lab/`: crate `mod8-lab` do laboratório opcional, com os binários `passo-1` a `passo-4`, os stubs iniciais e os benchmarks.

Os snippets foram copiados sem alteração de `Rust-curso-pt-br/static/code/mod18/`. Nada aqui precisa de Docker, Postgres, RabbitMQ ou rede para compilar; os benchmarks e o `pprof` geram arquivos locais quando executados.

## Aulas (`aulas/`)

| Snippet original | Arquivo | Binário / bench |
| --- | --- | --- |
| `black-box.rs` | `aulas/exemplos/black-box.rs` | `aula-black-box` |
| `alvo-profiling.rs` | `aulas/exemplos/alvo-profiling.rs` | `aula-alvo-profiling` |
| `perfil-release.rs` | `aulas/exemplos/perfil-release.rs` | `aula-perfil-release` |
| `alocacoes-clones.rs` | `aulas/exemplos/alocacoes-clones.rs` | `aula-alocacoes-clones` |
| `async-bloqueio.rs` | `aulas/exemplos/async-bloqueio.rs` | `aula-async-bloqueio` |
| `rayon-paralelo.rs` | `aulas/exemplos/rayon-paralelo.rs` | `aula-rayon-paralelo` |
| `rayon-async.rs` | `aulas/exemplos/rayon-async.rs` | `aula-rayon-async` |
| `runtime-metricas.rs` | `aulas/exemplos/runtime-metricas.rs` | `aula-runtime-metricas` |
| `dhat-exemplo.rs` | `aulas/exemplos/dhat-exemplo.rs` | `aula-dhat-exemplo` |
| `pprof-exemplo.rs` | `aulas/exemplos/pprof-exemplo.rs` | `aula-pprof-exemplo` |
| `bench-criterio.rs` | `aulas/benches/bench-criterio.rs` | bench `bench_criterio` |

Exemplos de execução:

```bash
cargo run -p mod18-aulas --bin aula-black-box
cargo bench -p mod18-aulas --bench bench_criterio
cargo run -p mod18-aulas --profile profiling --bin aula-pprof-exemplo
cargo run -p mod18-aulas --bin aula-dhat-exemplo
```

## Laboratório (`lab/`, crate `mod8-lab`)

| Snippet original | Arquivo | Binário / bench |
| --- | --- | --- |
| `lab/passo-1-solucao.rs` | `lab/src/bin/passo-1.rs` | `passo-1` |
| `lab/passo-2-solucao.rs` | `lab/src/bin/passo-2.rs` | `passo-2` |
| `lab/passo-3-solucao.rs` | `lab/src/bin/passo-3.rs` | `passo-3` |
| `lab/passo-4-solucao.rs` | `lab/src/bin/passo-4.rs` | `passo-4` |
| `lab/passo-1-baseline.rs` | `lab/snippets/passo-1-baseline.rs` | `passo-1-inicial` |
| `lab/passo-2-diagnostico.rs` | `lab/snippets/passo-2-diagnostico.rs` | `passo-2-inicial` |
| `lab/passo-3-otimizacao.rs` | `lab/snippets/passo-3-otimizacao.rs` | `passo-3-inicial` |
| `lab/passo-4-release-validacao.rs` | `lab/snippets/passo-4-release-validacao.rs` | `passo-4-inicial` |
| `lab/bench-passo-1.rs` | `lab/benches/passo-1.rs` | bench `passo-1` |
| `lab/bench-passo-4.rs` | `lab/benches/passo-4.rs` | bench `passo-4` |

Assim como no site, `lab/src/bin/passo-1.rs` contém a solução de referência (o benchmark inclui esse arquivo por `#[path = "../src/bin/passo-1.rs"]`). Os códigos iniciais com `TODO` ficam em `lab/snippets/` e também compilam como bins `passo-N-inicial`.

```bash
cargo run --release -p mod8-lab --bin passo-1
cargo run --release -p mod8-lab --bin passo-4
cargo bench -p mod8-lab --bench passo-1 -- --save-baseline antes
cargo bench -p mod8-lab --bench passo-4 -- --baseline antes
```

## Validação

Executar a partir deste diretório (`intermediario/mod18`):

```bash
cargo check --all-targets --workspace
cargo test --workspace
cargo bench --no-run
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

- Rust edition 2024, `publish = false`, toolchain 1.100.
- Perfis no `Cargo.toml` raiz do workspace (obrigatório para serem aplicados): `release` com `lto = "thin"`, `codegen-units = 1` e `strip = true`; `profiling` herdando release com `debug = true` e `strip = false`; `bench` com `debug = true`. O perfil `bench` também herda o LTO do release, por isso `cargo bench --no-run` demora mais na primeira compilação.
- Dependências: `rayon` 1.12, `tokio` 1.55 (compatível com `1.54.1` do `desafio-final-rust`), `dhat` 0.3.3, `pprof` 0.15 com feature `flamegraph`, e `criterion` 0.8 como dev-dependency.
- `aula-dhat-exemplo` gera `dhat-heap.json` e `aula-pprof-exemplo` gera `flamegraph.svg` no diretório em que forem executados; ambos estão no `.gitignore`.
- O `#[global_allocator]` de `alocacoes-clones.rs`, `dhat-exemplo.rs` e dos binários do laboratório fica em cada binário, então não há conflito entre alvos.
- `aula-alvo-profiling` é pensado para ser perfilado com `perf`, `cargo flamegraph` ou `samply`, conforme a aula 2.
- Os avisos de código não usado (`dead_code`, `unused_imports`, `unused_variables`, `unused_mut`, `unused_assignments`) estão permitidos no workspace para manter os snippets idênticos ao site e a validação sem ruído.
- `criterion` é usado apenas pelos benchmarks; `[workspace.lints.cargo] unused_dependencies = "allow"` evita o aviso de dependência não usada quando só `cargo test`/`cargo check` rodam.
