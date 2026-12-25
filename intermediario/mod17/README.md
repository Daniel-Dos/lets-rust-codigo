# Módulo 17: Segurança

Códigos espelhados do site do curso: [Módulo 7 da trilha intermediária](https://daniel-dos.github.io/rust/rust-middle/rust-module-7/).

**Objetivo do módulo:** validar a entrada com whitelist, esconder segredos, restringir CORS e headers de segurança, autenticar com Argon2id e JWT, distinguir 401 de 403, e registrar logs e auditoria sem vazar senha, token ou PII.

Os snippets foram copiados sem alteração de `Rust-curso-pt-br/static/code/mod17/`. A pasta `exemplos/` contém as aulas e `lab/` contém o laboratório opcional. Todos os binários compilam; os iniciais do laboratório são stubs com `TODO` que apenas imprimem o passo pendente, e as soluções só precisam de Postgres para executar.

## Aulas

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `entrada-validada.rs` | `exemplos/entrada-validada.rs` | `aula-entrada-validada` |
| `segredos-cors.rs` | `exemplos/segredos-cors.rs` | `aula-segredos-cors` |
| `auth-senha.rs` | `exemplos/auth-senha.rs` | `aula-auth-senha` |
| `auth-extractor.rs` | `exemplos/auth-extractor.rs` | `aula-auth-extractor` |
| `logs-redacao.rs` | `exemplos/logs-redacao.rs` | `aula-logs-redacao` |

## Laboratório

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `lab/passo-1-fronteira.rs` | `lab/passo-1-fronteira.rs` | `lab-passo-1-inicial` |
| `lab/passo-1-solucao.rs` | `lab/passo-1-solucao.rs` | `lab-passo-1-solucao` |
| `lab/passo-2-segredos-headers.rs` | `lab/passo-2-segredos-headers.rs` | `lab-passo-2-inicial` |
| `lab/passo-2-solucao.rs` | `lab/passo-2-solucao.rs` | `lab-passo-2-solucao` |
| `lab/passo-3-auth.rs` | `lab/passo-3-auth.rs` | `lab-passo-3-inicial` |
| `lab/passo-3-solucao.rs` | `lab/passo-3-solucao.rs` | `lab-passo-3-solucao` |
| `lab/passo-4-auditoria.rs` | `lab/passo-4-auditoria.rs` | `lab-passo-4-inicial` |
| `lab/passo-4-solucao.rs` | `lab/passo-4-solucao.rs` | `lab-passo-4-solucao` |

## Comandos

Validar a compilação de todos os alvos sem serviços externos:

```bash
cargo check --all-targets
cargo test
```

Executar as soluções do laboratório (apenas compilação não exige serviços):

```bash
cargo run --bin lab-passo-1-solucao
cargo run --bin lab-passo-2-solucao
cargo run --bin lab-passo-3-solucao
cargo run --bin lab-passo-4-solucao
```

## Relação com o Módulo 10 do básico

Este módulo reúne exemplos isolados e o laboratório opcional; ele não depende do
workspace `basico/mod10` nem altera o `catalogo-api` que você construiu lá. O
Argon2id e o JWT estão nos exemplos executáveis `aula-auth-senha` e
`aula-auth-extractor` (sem banco) e na solução `lab-passo-3-solucao`, que usa um
schema `lab_seg` próprio em Postgres. A evolução contínua do `catalogo-api`
descrita no site é feita no seu próprio projeto, seguindo a seção **Aplicando no
`catalogo-api`** do laboratório. A implementação integrada de referência da
trilha intermediária, com JWT/Argon2id, Postgres, mensageria e profiling, fica
em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
(domínio `biblioteca`), não neste diretório.

## Notas

- `aula-entrada-validada`, `aula-segredos-cors`, `aula-auth-senha`, `aula-auth-extractor` e `aula-logs-redacao` rodam sem serviços.
- As soluções dos passos 1, 3 e 4 do laboratório precisam de Postgres em `DATABASE_URL` (padrão `postgres://catalogo:catalogo@localhost:5432/catalogo`); o passo 1 também usa o role restrito `lab_app` em `LAB_DATABASE_URL` (padrão `postgres://lab_app:lab_app@localhost:5432/catalogo`).
- O passo 2 do laboratório roda sem banco.
- Dependências alinhadas ao workspace `desafio-final-rust/intermediario` (`axum` 0.8.9, `argon2` 0.6, `jsonwebtoken` 12 com `rust_crypto`, `secrecy` 0.10, `sqlx` 0.9.1, `tower` 0.5, `tower-http` 0.7.1, `tokio` 1.54.1, `tracing` 0.1.44 e `tracing-subscriber` 0.3.23).
- Os avisos de código não usado (`dead_code`, `unused_imports`, `unused_variables`, `unused_mut`, `unused_assignments`) estão permitidos no `Cargo.toml` para manter os snippets idênticos ao site e a validação sem ruído.
