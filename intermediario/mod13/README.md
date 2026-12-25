# Trilha intermediária, Módulo 03: macros

Página do módulo no site:
<https://daniel-dos.github.io/rust/rust-middle/rust-module-3/>

Este projeto reúne os exemplos das aulas do Módulo 03 da trilha intermediária
do curso Let's Rust, todos os passos e soluções do laboratório opcional de
validação e o crate de proc-macro `catalogo-derive`. Os arquivos em `aulas/` e
`laboratorio/` são cópia fiel dos snippets de `static/code/mod13/` do site.

## Objetivo do módulo

Praticar `macro_rules!` com braços, fragmentos e repetição, higiene e `$crate`,
exportação com `#[macro_export]`, leitura de um derive com `syn` e `quote` e o
critério para escolher entre macro, função genérica e trait.

## Estrutura

```text
mod13/
├── Cargo.toml          # workspace + pacote dos bins
├── aulas/
├── laboratorio/
└── proc-macro/
    ├── Cargo.toml      # [lib] proc-macro = true, syn 2 e quote 1
    └── src/
        └── lib.rs      # cópia de static/code/mod13/proc-macro-codigo.rs
```

## Arquivo para binário

| Arquivo do site | Arquivo local | Binário | Tema |
| --- | --- | --- | --- |
| `static/code/mod13/macro-basico.rs` | `aulas/macro-basico.rs` | `aula-macro-basico` | braços e fragmentos de `macro_rules!` |
| `static/code/mod13/repeticao-higiene.rs` | `aulas/repeticao-higiene.rs` | `aula-repeticao-higiene` | repetição `$( ... ),*` e higiene |
| `static/code/mod13/exportacao.rs` | `aulas/exportacao.rs` | `aula-exportacao` | `#[macro_export]`, `crate::` e `$crate` |
| `static/code/mod13/proc-macro-uso.rs` | `aulas/proc-macro-uso.rs` | `aula-proc-macro-uso` | derive de `serde` e `serde_json` |
| `static/code/mod13/quando-nao-usar.rs` | `aulas/quando-nao-usar.rs` | `aula-quando-nao-usar` | comparação entre função e macro |
| `static/code/mod13/lab/passo-1-macro.rs` | `laboratorio/passo-1-macro.rs` | `lab-passo-1-macro` | laboratório, passo 1 (TODO) |
| `static/code/mod13/lab/passo-1-macro-solucao.rs` | `laboratorio/passo-1-macro-solucao.rs` | `lab-passo-1-macro-solucao` | laboratório, passo 1 (solução) |
| `static/code/mod13/lab/passo-2-repeticao.rs` | `laboratorio/passo-2-repeticao.rs` | `lab-passo-2-repeticao` | laboratório, passo 2 (TODO) |
| `static/code/mod13/lab/passo-2-repeticao-solucao.rs` | `laboratorio/passo-2-repeticao-solucao.rs` | `lab-passo-2-repeticao-solucao` | laboratório, passo 2 (solução) |
| `static/code/mod13/lab/passo-3-exportacao.rs` | `laboratorio/passo-3-exportacao.rs` | `lab-passo-3-exportacao` | laboratório, passo 3 (TODO) |
| `static/code/mod13/lab/passo-3-exportacao-solucao.rs` | `laboratorio/passo-3-exportacao-solucao.rs` | `lab-passo-3-exportacao-solucao` | laboratório, passo 3 (solução) |
| `static/code/mod13/lab/passo-4-http.rs` | `laboratorio/passo-4-http.rs` | `lab-passo-4-http` | laboratório, passo 4 (TODO) |
| `static/code/mod13/lab/passo-4-http-solucao.rs` | `laboratorio/passo-4-http-solucao.rs` | `lab-passo-4-http-solucao` | laboratório, passo 4 (solução) |
| `static/code/mod13/proc-macro-codigo.rs` | `proc-macro/src/lib.rs` | crate `catalogo-derive` | derive `Campos` com `syn` e `quote` |

## Comandos

Dentro de `intermediario/mod13/`:

```bash
cargo check --all-targets --workspace
cargo test --workspace
cargo run --bin aula-exportacao
cargo run --bin aula-proc-macro-uso
cargo run --bin lab-passo-4-http-solucao
cargo check -p catalogo-derive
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

- Toolchain: Rust 1.100 (arquivo `rust-toolchain.toml` na raiz do repositório),
  edition 2024, `publish = false` em ambos os pacotes.
- `proc-macro/` é o crate separado que a linguagem exige para proc-macros:
  nome `catalogo-derive`, `[lib] proc-macro = true`,
  `syn = { version = "2", features = ["full"] }` e `quote = "1"`, alinhado a
  `desafio-final-rust/intermediario/Cargo.toml` no que se aplica.
- `aula-proc-macro-uso` depende de `serde` (com `derive`) e `serde_json`, na
  versão 1. Os demais bins usam apenas `std`.
- O derive `Campos` definido em `proc-macro/` não é usado pelos bins porque o
  snippet do site não traz um exemplo de uso local; o crate é compilado pelo
  workspace para validar `proc-macro-codigo.rs`.
- Os passos 1 a 4 do laboratório são cumulativos e a saída é determinística.
- Os arquivos mantêm a formatação original do site, sem `rustfmt`.
