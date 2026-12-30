# Módulo 30: Testes avançados e entrega contínua

Códigos espelhados do site do curso: [Módulo 10 da trilha intermediária](https://daniel-dos.github.io/rust/rust-middle/rust-module-10/).

**Objetivo do módulo:** escrever testes determinísticos e isolados, integrar com Postgres e Redis reais, usar `proptest` e tempo pausado do Tokio, montar um pipeline de qualidade com cobertura e auditoria, e entregar com imagem por digest, OIDC, smoke test, rollback e migração operacional com `sqlx`.

Os snippets foram copiados sem alteração de `Rust-curso-pt-br/static/code/mod30/`. A pasta `testes/` contém os arquivos das aulas (testes de integração), `exemplos/` contém o smoke test e `lab/` contém o laboratório opcional. Todos os alvos compilam sem serviços externos; os iniciais do laboratório são stubs com `TODO` que apenas imprimem o passo pendente.

## Aulas

| Snippet original | Arquivo | Alvo |
| --- | --- | --- |
| `estrategia-testes.rs` | `testes/estrategia-testes.rs` | teste `estrategia-testes` |
| `integracao-infra.rs` | `testes/integracao-infra.rs` | teste `integracao-infra` (feature `integration`) |
| `property-based.rs` | `testes/property-based.rs` | teste `property-based` |
| `tempo-pausado.rs` | `testes/tempo-pausado.rs` | teste `tempo-pausado` |
| `smoke-test.rs` | `exemplos/smoke-test.rs` | binário `aula-smoke-test` |

## Laboratório

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `lab/passo-1-testes.rs` | `lab/passo-1-testes.rs` | `lab-passo-1-inicial` |
| `lab/passo-1-solucao.rs` | `lab/passo-1-solucao.rs` | `lab-passo-1-solucao` |
| `lab/passo-2-propriedades.rs` | `lab/passo-2-propriedades.rs` | `lab-passo-2-inicial` |
| `lab/passo-2-solucao.rs` | `lab/passo-2-solucao.rs` | `lab-passo-2-solucao` |
| `lab/passo-3-tempo-pausado.rs` | `lab/passo-3-tempo-pausado.rs` | `lab-passo-3-inicial` |
| `lab/passo-3-solucao.rs` | `lab/passo-3-solucao.rs` | `lab-passo-3-solucao` |
| `lab/passo-4-integracao.rs` | `lab/passo-4-integracao.rs` | `lab-passo-4-inicial` (feature `integration`) |
| `lab/passo-4-solucao.rs` | `lab/passo-4-solucao.rs` | `lab-passo-4-solucao` (feature `integration`) |

## Comandos

Validar a compilação e os testes sem serviços externos:

```bash
cargo check --all-targets
cargo test
```

Rodar testes e passos que usam Postgres e Redis reais:

```bash
docker run --name curso-pg -d \
  -e POSTGRES_USER=catalogo -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo -p 5432:5432 postgres:17-alpine
docker run --name curso-redis -d -p 6379:6379 redis:8-alpine

export DATABASE_URL=postgres://catalogo:catalogo@127.0.0.1:5432/catalogo
export REDIS_URL=redis://127.0.0.1:6379/

cargo test --features integration --test integracao-infra
cargo run --features integration --bin lab-passo-4-solucao
```

Executar as soluções do laboratório e o smoke test:

```bash
cargo run --bin lab-passo-1-solucao
cargo run --bin lab-passo-2-solucao
cargo run --bin lab-passo-3-solucao
cargo run --bin aula-smoke-test -- http://127.0.0.1:8080
```

## Relação com o Módulo 10 do básico

Este módulo reúne exemplos isolados e o laboratório opcional; ele não depende do
workspace `basico/mod10` nem altera o `catalogo-api` que você construiu lá. A
evolução contínua do `catalogo-api` descrita no site é feita no seu próprio
projeto, seguindo a seção **Aplicando no `catalogo-api`** do laboratório. A
implementação integrada de referência da trilha intermediária, com Postgres,
JWT/Argon2id, mensageria, cache, resiliência, profiling e testes, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
(domínio `biblioteca`), não neste diretório.

## Notas

- Os testes `estrategia-testes`, `property-based` e `tempo-pausado` e os passos 1 a 3 do laboratório rodam sem serviços externos.
- O teste `integracao-infra`, os passos 4 inicial e solução exigem Postgres e Redis de pé e a feature `integration`; `required-features` no `Cargo.toml` mantém o build padrão livre de Docker.
- `aula-smoke-test` faz uma requisição HTTP simples com a biblioteca padrão e precisa de um destino respondendo `200` em `/health`; não usa serviço externo para compilar.
- Dependências alinhadas ao restante da trilha (`tokio` 1.54.1 com `test-util`, `proptest` 1, `serde` 1.0.230, `serde_json` 1, `sqlx` 0.9.1 e `redis` 1.8 opcionais via feature `integration`).
- Os avisos de código não usado (`dead_code`, `unused_imports`, `unused_variables`, `unused_mut`, `unused_assignments`) estão permitidos no `Cargo.toml` para manter os snippets idênticos ao site e a validação sem ruído.
