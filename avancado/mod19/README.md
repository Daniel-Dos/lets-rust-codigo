# Módulo 19: Arquitetura de sistemas e APIs em Rust

Códigos espelhados do site do curso: [Módulo 01 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-1/).

**Objetivo do módulo:** organizar o `armazem` em um workspace com dependências
acíclicas, API pública pequena e validada, ownership como fronteira de
concorrência, topologia inicial (monólito modular com possibilidade de ator) e
operação como requisito de arquitetura.

O diretório é um workspace Cargo com dois grupos de pacotes:

- `aulas/`: exemplos executáveis das aulas (`mod19-aulas`).
- `armazem/crates/`: o estado final do laboratório opcional:
  - `armazem-core`: domínio validado (`Chave`, `Valor`), erros e a porta
    `Armazem: Send + Sync`;
  - `armazem-store`: adapter `Memoria` com `Arc<Mutex<BTreeMap<...>>>` e testes
    de contrato;
  - `armazem-cli`: configuração tipada, composition root e comandos lidos do
    stdin, com prontidão e encerramento gracioso.
- `lab/snapshots/`: cópias dos arquivos iniciais com `TODO` de cada etapa do
  laboratório (não participam do build).

Os snippets foram copiados sem alteração de `Rust-curso-pt-br/static/code/mod19/`.
Nada aqui precisa de Docker, Postgres, RabbitMQ nem rede.

## Aulas (`aulas/`)

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `fronteira-crates.rs` | `aulas/exemplos/fronteira-crates.rs` | `aula-fronteira-crates` |
| `api-publica.rs` | `aulas/exemplos/api-publica.rs` | `aula-api-publica` |
| `ownership-handle.rs` | `aulas/exemplos/ownership-handle.rs` | `aula-ownership-handle` |
| `ator-comando.rs` | `aulas/exemplos/ator-comando.rs` | `aula-ator-comando` |
| `config-operacao.rs` | `aulas/exemplos/config-operacao.rs` | `aula-config-operacao` |

Exemplos de execução:

```bash
cargo run -q -p mod19-aulas --bin aula-fronteira-crates
cargo run -q -p mod19-aulas --bin aula-api-publica
cargo run -q -p mod19-aulas --bin aula-ownership-handle
cargo run -q -p mod19-aulas --bin aula-ator-comando
cargo run -q -p mod19-aulas --bin aula-config-operacao
```

Saídas de referência:

```text
sku-1 = 3 bytes
sku-2 = 4 bytes
removido: sku-1
restantes: sku-2
```

```text
chave: sku-42
vazia rejeitada: chave nao pode ser vazia
longa rejeitada: chave tem 33 bytes; limite de 32
erro publico: chave nao encontrada: sku-42
mensagem bruta: recurso nao encontrado
```

```text
estado final: quantidade=2
sku-1 = abc ([97, 98, 99])
remocao recebe emprestimo: removido=[100, 101, 102, 103]
estado final: quantidade=1
```

```text
sku-1 = abc
ator encerrado com 2 chaves
```

```text
config: modo=Memoria shards=8 capacidade=64
pronto=true
log: requisicao=GET sku-1 total=1
requisicao: Ok("aceita")
shutdown: encerrado=true requisicoes=1
pronto apos shutdown=false
requisicao pos-shutdown: Err("servico encerrado")
config invalida: shards deve estar entre 1 e 64 (recebido 100)
```

## Laboratório (`armazem/` e `lab/`)

| Snippet original | Arquivo no repositório |
| --- | --- |
| `lab/passo-1-core-inicial.rs` | `lab/snapshots/passo-1-core-inicial.rs` |
| `lab/passo-1-core-solucao.rs` | `armazem/crates/armazem-core/src/lib.rs` |
| `lab/passo-2-store-inicial.rs` | `lab/snapshots/passo-2-store-inicial.rs` |
| `lab/passo-2-store-solucao.rs` | `armazem/crates/armazem-store/src/lib.rs` |
| `lab/passo-3-config-inicial.rs` | `lab/snapshots/passo-3-config-inicial.rs` |
| `lab/passo-3-config-solucao.rs` | `armazem/crates/armazem-cli/src/config.rs` |
| `lab/passo-4-main-inicial.rs` | `lab/snapshots/passo-4-main-inicial.rs` |
| `lab/passo-4-main-solucao.rs` | `armazem/crates/armazem-cli/src/main.rs` |

O workspace final atende comandos pelo stdin, um por linha:

```bash
printf 'inserir sku-2 defg\ninserir sku-1 abc\nobter sku-1\nlistar\nremover sku-2\nsaude\nencerrar\n' \
  | cargo run -q -p armazem-cli -- --prefixo sku-
```

Saída esperada:

```text
pronto=true modo=memoria prefixo=sku-
ok: inserido sku-2 (4 bytes)
ok: inserido sku-1 (3 bytes)
ok: sku-1=abc
ok: [sku-1, sku-2]
ok: removido sku-2 (4 bytes)
ok: pronto=true operações=6 erros=0
encerrando: 6 operações, 0 erros
shutdown: encerrado=true operações=6 erros=0
```

Erros de domínio contam erro e a CLI sai com código 1; configuração ou
composição inválida saem com código 2. `--modo arquivo` é aceito na
configuração, mas a composição informa que persistência em arquivo chega no
Módulo 05 (WAL e `mmap`).

## Validação

Executar a partir deste diretório (`avancado/mod19`):

```bash
cargo check --workspace --all-targets
cargo test --workspace
```

## Relação com as trilhas anteriores

O `armazem` é o projeto condutor novo da trilha avançada, não uma evolução do
`catalogo-api` do Módulo 10 do básico nem do `catalogo-api` do intermediário.
A trilha básica termina em uma API, a intermediária evolui um serviço em
produção e a avançada constrói um sistema com motor de armazenamento próprio,
`unsafe`/FFI, baixo nível e consenso. O método (domínio validado, camadas,
testes de contrato e operação) é o mesmo.

A solução integrada da trilha intermediária continua em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario);
a solução integrada do `armazem` será publicada em `desafio-final-rust/avancado`
quando os 10 módulos da trilha estiverem completos.

## Notas

- Rust edition 2024, `publish = false`, toolchain 1.100.
- Nenhuma dependência externa: apenas `std`.
- Os testes de contrato ficam em `armazem-core` (validação dos tipos),
  `armazem-store` (inserir/obter/sobrescrever/remover/listar) e `armazem-cli`
  (configuração, fluxo de comandos, erro de domínio e bloqueio pós-encerramento).
- Os arquivos em `lab/snapshots/` são cópias fiéis dos códigos iniciais do
  site e não fazem parte de nenhum alvo Cargo.
