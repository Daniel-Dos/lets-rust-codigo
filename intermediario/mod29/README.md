# Módulo 29: Cache, Redis e resiliência

Códigos espelhados do site do curso: [Módulo 9 da trilha intermediária](https://daniel-dos.github.io/rust/rust-middle/rust-module-9/).

**Objetivo do módulo:** implementar cache-aside com TTL e invalidação, usar Redis com o crate `redis` (comandos, pipeline e Lua), montar chaves versionadas, proteger a API com timeout, circuit breaker, bulkhead e fallback, medir hits/misses/erros e testar contra um Redis real com chaves isoladas.

Os snippets foram copiados sem alteração de `Rust-curso-pt-br/static/code/mod29/`. A pasta `exemplos/` contém as aulas, `lab/` contém o laboratório opcional e `testes/redis-teste.rs` contém o teste de integração com Redis. Todos os binários compilam sem serviços externos; os iniciais do laboratório são stubs com `TODO` que apenas imprimem o passo pendente.

## Aulas

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `cache-aside.rs` | `exemplos/cache-aside.rs` | `aula-cache-aside` |
| `redis-comandos.rs` | `exemplos/redis-comandos.rs` | `aula-redis-comandos` |
| `redis-pipeline-lua.rs` | `exemplos/redis-pipeline-lua.rs` | `aula-redis-pipeline-lua` |
| `cache-distribuido.rs` | `exemplos/cache-distribuido.rs` | `aula-cache-distribuido` |
| `circuit-breaker.rs` | `exemplos/circuit-breaker.rs` | `aula-circuit-breaker` |
| `cache-metricas.rs` | `exemplos/cache-metricas.rs` | `aula-cache-metricas` |

## Laboratório

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `lab/passo-1-cache-memoria.rs` | `lab/passo-1-cache-memoria.rs` | `lab-passo-1-inicial` |
| `lab/passo-1-solucao.rs` | `lab/passo-1-solucao.rs` | `lab-passo-1-solucao` |
| `lab/passo-2-redis-cache.rs` | `lab/passo-2-redis-cache.rs` | `lab-passo-2-inicial` |
| `lab/passo-2-solucao.rs` | `lab/passo-2-solucao.rs` | `lab-passo-2-solucao` |
| `lab/passo-3-resiliencia.rs` | `lab/passo-3-resiliencia.rs` | `lab-passo-3-inicial` |
| `lab/passo-3-solucao.rs` | `lab/passo-3-solucao.rs` | `lab-passo-3-solucao` |
| `lab/passo-4-observabilidade.rs` | `lab/passo-4-observabilidade.rs` | `lab-passo-4-inicial` |
| `lab/passo-4-solucao.rs` | `lab/passo-4-solucao.rs` | `lab-passo-4-solucao` |

## Teste de integração

| Snippet original | Arquivo | Teste |
| --- | --- | --- |
| `redis-teste.rs` | `testes/redis-teste.rs` | `redis-teste` (feature `redis-integration`) |

## Comandos

Validar a compilação de todos os alvos sem serviços externos:

```bash
cargo check --all-targets
cargo test
```

Rodar o teste de integração com Redis real (feature `redis-integration`):

```bash
docker run --name catalogo-redis -d -p 6379:6379 redis:8-alpine
REDIS_URL=redis://127.0.0.1:6379/ cargo test --features redis-integration --test redis-teste
```

Executar as aulas e as soluções do laboratório (a compilação não exige serviços):

```bash
cargo run --bin aula-cache-aside
cargo run --bin aula-circuit-breaker
cargo run --bin lab-passo-1-solucao
cargo run --bin lab-passo-2-solucao
cargo run --bin lab-passo-3-solucao
cargo run --bin lab-passo-4-solucao
```

## Relação com o Módulo 10 do básico

Este módulo reúne exemplos isolados e o laboratório opcional; ele não depende do
workspace `basico/mod10` nem altera o `catalogo-api` que você construiu lá. A
evolução contínua do `catalogo-api` descrita no site é feita no seu próprio
projeto, seguindo a seção **Aplicando no `catalogo-api`** do laboratório. A
implementação integrada de referência da trilha intermediária, com Postgres,
JWT/Argon2id, mensageria, cache, resiliência e profiling, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
(domínio `biblioteca`), não neste diretório.

## Notas

- `aula-cache-aside` e `aula-circuit-breaker` rodam sem serviços.
- `aula-redis-comandos`, `aula-redis-pipeline-lua`, `aula-cache-distribuido`, `aula-cache-metricas` e os passos 2 e 4 do laboratório precisam de Redis em `REDIS_URL` (padrão `redis://127.0.0.1:6379/`).
- `aula-cache-metricas` e o passo 4 do laboratório testam o caminho de falha usando uma porta fechada (`redis://127.0.0.1:1/`), então precisam do Redis apenas para o caminho de hit.
- O teste `redis-teste` fica atrás da feature `redis-integration` para que `cargo check --all-targets` e `cargo test` continuem passando sem Redis; rode-o com `--features redis-integration --test redis-teste`.
- Dependências alinhadas ao restante da trilha (`redis` 1.8 com `tokio-comp` e `connection-manager`, `tokio` 1.54.1, `serde` 1.0.230, `serde_json` 1).
- Os avisos de código não usado (`dead_code`, `unused_imports`, `unused_variables`, `unused_mut`, `unused_assignments`) estão permitidos no `Cargo.toml` para manter os snippets idênticos ao site e a validação sem ruído.
