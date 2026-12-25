# Módulo 15: Arquitetura em camadas e `serde`

Códigos das aulas e do laboratório opcional do módulo 5 da trilha intermediária:
[/rust-middle/rust-module-5/](https://daniel-dos.github.io/rust/rust-middle/rust-module-5/).

## Objetivo

Organizar o `catalogo-api` em camadas (domínio, aplicação, infraestrutura e
apresentação), inverter dependências com uma porta e um composition root,
controlar o contrato JSON com `serde` avançado, carregar configuração tipada e
mapear erros por camada em Problem Details.

## Estrutura

Cada arquivo `.rs` é um binário independente, registrado no `Cargo.toml` do
módulo. Os snippets foram copiados do site sem passar por `rustfmt`.

| Origem | Binário | Tema |
| --- | --- | --- |
| `aulas/camadas-dominio.rs` | `aula-camadas-dominio` | domínio puro e validação acumulada |
| `aulas/injecao-manual.rs` | `aula-injecao-manual` | porta, adapter e injeção explícita |
| `aulas/main-catalogo-api.rs` | `aula-main-catalogo-api` | composition root do `catalogo-api` |
| `aulas/serde-flatten.rs` | `aula-serde-flatten` | `rename_all`, `alias`, `flatten` |
| `aulas/serde-try-from.rs` | `aula-serde-try-from` | validação com `try_from`/`into` |
| `aulas/serde-formatos.rs` | `aula-serde-formatos` | mesmo contrato em JSON e TOML |
| `aulas/config-tipada.rs` | `aula-config-tipada` | configuração em camadas com segredo mascarado |
| `aulas/erros-camada.rs` | `aula-erros-camada` | erros por camada e Problem Details |
| `aulas/api-error.rs` | `aula-api-error` | `IntoResponse` para `ApiError` em `axum` |
| `laboratorio/passo-1-dominio.rs` | `lab-passo-1-dominio` | exercício: validação acumulada |
| `laboratorio/passo-1-dominio-solucao.rs` | `lab-passo-1-dominio-solucao` | solução do passo 1 |
| `laboratorio/passo-2-dto-serde.rs` | `lab-passo-2-dto-serde` | exercício: DTO com `serde` |
| `laboratorio/passo-2-dto-serde-solucao.rs` | `lab-passo-2-dto-serde-solucao` | solução do passo 2 |
| `laboratorio/passo-3-config.rs` | `lab-passo-3-config` | exercício: configuração em camadas |
| `laboratorio/passo-3-config-solucao.rs` | `lab-passo-3-config-solucao` | solução do passo 3 |
| `laboratorio/passo-4-composicao.rs` | `lab-passo-4-composicao` | exercício: composition root |
| `laboratorio/passo-4-composicao-solucao.rs` | `lab-passo-4-composicao-solucao` | solução do passo 4 |

Diretórios de apoio:

- `catalogo-api/`: crate de biblioteca de apoio mínimo com os módulos
  `api`, `config`, `dominio`, `repo` e `servico` importados pelo snippet
  `aulas/main-catalogo-api.rs`. Ele reproduz nas camadas o que as aulas
  mostram (domínio validado, porta `ProdutoRepository`, serviço, adapter
  Postgres e `AppConfig`), para que o composition root compile de verdade.
- `config/`: arquivos de exemplo (`default.toml`, `desenvolvimento.toml`,
  `teste.toml` e `producao.toml`) lidos por `AppConfig::carregar()` quando os
  binários são executados a partir da raiz deste módulo.

## Validação

```bash
cargo check --all-targets --workspace
cargo test --workspace
```

Nenhum dos binários precisa de serviço externo para compilar ou rodar os
testes.

## Executando os exemplos

- Os passos do laboratório e os exemplos de domínio, `serde` e erros usam
  apenas `std`, `serde` e `serde_json` (ou `thiserror`/`axum` nos exemplos de
  erro) e podem ser executados diretamente, por exemplo:
  `cargo run --bin lab-passo-4-composicao-solucao`.
- `aula-config-tipada` lê `config/default.toml` e o arquivo do ambiente em
  relação ao diretório atual; rode-o a partir da raiz deste módulo. Se não
  houver `config/desenvolvimento.toml` com `database_url`, defina
  `CATALOGO__DATABASE_URL`.
- `aula-main-catalogo-api` é o composition root ilustrativo: ao executar,
  conecta ao Postgres indicado em `config/desenvolvimento.toml` (ou em
  `CATALOGO__DATABASE_URL`) e sobe o servidor `axum`. Para executá-lo, aplique
  antes as migrations do módulo 14 (`intermediario/mod14/migrations/`) no banco
  e ajuste `DATABASE_URL`/`CATALOGO__DATABASE_URL`. Para apenas compilar, não é
  necessário banco.
- O crate `catalogo-api` usa queries em runtime (`sqlx::query`, `query_as`),
  sem macros verificadas em compilação; por isso não precisa de `.sqlx/` nem
  de banco no build.

## Relação com o Módulo 10 do básico

Este módulo reúne exemplos isolados e o laboratório opcional; ele não depende do
workspace `basico/mod10` nem altera o `catalogo-api` que você construiu lá. O
crate de apoio `catalogo-api/` dentro deste diretório é uma versão mínima criada
apenas para o exemplo do composition root compilar, não é o workspace do Módulo
10. A evolução contínua do `catalogo-api` descrita no site é feita no seu próprio
projeto, seguindo a seção **Aplicando no `catalogo-api`** do respectivo
laboratório. A implementação integrada de referência da trilha intermediária,
com Postgres, JWT/Argon2id, mensageria e profiling, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
(domínio `biblioteca`), não neste diretório.
