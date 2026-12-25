# Módulo 20: Concorrência avançada — memória, lock-free e atores

Códigos espelhados do site do curso: [Módulo 02 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-2/).

**Objetivo do módulo:** evoluir o `armazem` do Módulo 01 para um store com
sharding, contadores atômicos, fila limitada, ator de importação e testes de
concorrência com invariantes, `loom` e estresse.

O diretório é um workspace Cargo com dois grupos de pacotes:

- `aulas/`: exemplos executáveis e testes das aulas (`mod20-aulas`).
- `armazem/crates/`: o estado final do laboratório opcional:
  - `armazem-core`: domínio validado, erros com `Configuracao` e `Sobrecarga`,
    porta `Armazem: Send + Sync` e handle `Metricas`;
  - `armazem-store`: `ArmazemSharded` com um `Mutex<BTreeMap<...>>` por shard,
    hash FNV-1a estável, métricas atômicas e testes de contrato/concorrência;
  - `armazem-import`: ator `Importador` com fila limitada, confirmação por
    item, backpressure e dreno no encerramento;
  - `armazem-cli`: configuração validada (`--shards`, `--capacidade`),
    composition root, comandos `importar` e `metricas`, prontidão e shutdown
    gracioso.
- `lab/snapshots/`: cópias dos arquivos iniciais com `TODO` de cada etapa do
  laboratório (não participam do build).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod20/`; o teste de `loom` fica em
`aulas/tests/loom_modelo.rs`. Nada aqui precisa de Docker, Postgres, RabbitMQ
nem rede em tempo de execução.

## Aulas (`aulas/`)

| Snippet original | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `ordering-release-acquire.rs` | `aulas/exemplos/ordering-release-acquire.rs` | `aula-ordering-release-acquire` |
| `cas-contador.rs` | `aulas/exemplos/cas-contador.rs` | `aula-cas-contador` |
| `tagged-aba.rs` | `aulas/exemplos/tagged-aba.rs` | `aula-tagged-aba` |
| `spinlock.rs` | `aulas/exemplos/spinlock.rs` | `aula-spinlock` |
| `fila-limitada.rs` | `aulas/exemplos/fila-limitada.rs` | `aula-fila-limitada` |
| `fila-crossbeam.rs` | `aulas/exemplos/fila-crossbeam.rs` | `aula-fila-crossbeam` |
| `sharding.rs` | `aulas/exemplos/sharding.rs` | `aula-sharding` |
| `supervisor.rs` | `aulas/exemplos/supervisor.rs` | `aula-supervisor` |
| `ator-importacao.rs` | `aulas/exemplos/ator-importacao.rs` | `aula-ator-importacao` |
| `estresse.rs` | `aulas/exemplos/estresse.rs` | `aula-estresse` |
| `loom-modelo.rs` | `aulas/tests/loom_modelo.rs` | teste `loom_modelo` |

Exemplos de execução:

```bash
cargo run -q -p mod20-aulas --bin aula-ordering-release-acquire
cargo run -q -p mod20-aulas --bin aula-cas-contador
cargo run -q -p mod20-aulas --bin aula-tagged-aba
cargo run -q -p mod20-aulas --bin aula-spinlock
cargo run -q -p mod20-aulas --bin aula-fila-limitada
cargo run -q -p mod20-aulas --bin aula-fila-crossbeam
cargo run -q -p mod20-aulas --bin aula-sharding
cargo run -q -p mod20-aulas --bin aula-supervisor
cargo run -q -p mod20-aulas --bin aula-ator-importacao
cargo run -q -p mod20-aulas --bin aula-estresse
cargo test -p mod20-aulas --test loom_modelo --release
```

Saídas de referência:

```text
dados=42
flag=1
total=50
```

```text
total=4000
cas=15
```

```text
troca 1: versao=1 indice_anterior=0
troca 2: versao=2 indice_anterior=7
troca 3: versao=3 indice_anterior=3
final: versao=3 indice=9
```

```text
total=2000
```

```text
enfileirado: 10
enfileirado: 20
fila cheia: 30 recusado
recebido: 10
recebido: 20
recebido: 30
```

```text
push 1: ok
push 2: ok
push 3: ok
push 4: fila cheia
pop: Some(1)
pop: Some(2)
push 4: Ok(())
pop: Some(3)
pop: Some(4)
pop: None
```

```text
contagens=[2, 1, 1, 2]
sku-1=valor-1
removido=true
contagens=[2, 0, 1, 2]
```

```text
panic detectado=true
total apos reinicio=9
```

```text
importado sku-1: 3 bytes
importado sku-2: 4 bytes
importado sku-3: 3 bytes
total=3 importados=3
```

```text
esperado=8000
obtido=8000
```

O snippet `supervisor.rs` imprime a mensagem de panic do worker no stderr; isso
é esperado.

## Laboratório (`armazem/` e `lab/`)

| Snippet original | Arquivo no repositório |
| --- | --- |
| `lab/passo-1-core-inicial.rs` | `lab/snapshots/passo-1-core-inicial.rs` |
| `lab/passo-1-core-solucao.rs` | `armazem/crates/armazem-core/src/lib.rs` |
| `lab/passo-2-store-inicial.rs` | `lab/snapshots/passo-2-store-inicial.rs` |
| `lab/passo-2-store-solucao.rs` | `armazem/crates/armazem-store/src/lib.rs` |
| `lab/passo-3-importador-inicial.rs` | `lab/snapshots/passo-3-importador-inicial.rs` |
| `lab/passo-3-importador-solucao.rs` | `armazem/crates/armazem-import/src/lib.rs` |
| `lab/passo-4-config-inicial.rs` | `lab/snapshots/passo-4-config-inicial.rs` |
| `lab/passo-4-config-solucao.rs` | `armazem/crates/armazem-cli/src/config.rs` |
| `lab/passo-4-main-inicial.rs` | `lab/snapshots/passo-4-main-inicial.rs` |
| `lab/passo-4-main-solucao.rs` | `armazem/crates/armazem-cli/src/main.rs` |
| `lab/passo-4-concorrencia-solucao.rs` | `armazem/crates/armazem-store/tests/concorrencia.rs` |
| `lab/passo-4-loom-solucao.rs` | `armazem/crates/armazem-store/tests/loom_modelo.rs` |

O workspace final atende comandos pelo stdin, um por linha, preservando os do
Módulo 01 e acrescentando `importar` e `metricas`:

```bash
printf 'inserir sku-2 defg\ninserir sku-1 abc\nobter sku-1\nlistar\nremover sku-2\nsaude\nimportar sku-3 xyz\nobter sku-3\nmetricas\nencerrar\n' \
  | cargo run -q -p armazem-cli -- --shards 4 --capacidade 2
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
ok: importado sku-3 (3 bytes)
ok: sku-3=xyz
ok: shards=4 capacidade=2 insercoes=3 leituras=2 remocoes=1 erros=0 importados=1
encerrando: 9 operações, 0 erros
shutdown: encerrado=true operações=9 erros=0
```

Erros de domínio contam erro e a CLI sai com código 1; configuração ou
composição inválida saem com código 2. A fila de importação é drenada antes do
`shutdown`.

## Validação

Executar a partir deste diretório (`avancado/mod20`):

```bash
cargo check --workspace --all-targets
cargo test --workspace
cargo test -p armazem-store --test loom_modelo --release
```

## Relação com o Módulo 01

O Módulo 02 parte do workspace deixado pelo Módulo 01: mantém `Chave`, `Valor`,
a porta `Armazem` e o formato dos comandos da CLI. As mudanças são incrementais:
o erro público ganha variantes `#[non_exhaustive]`, `Memoria` vira
`ArmazemSharded`, as métricas viram um handle em `armazem-core`, o ator de
importação ganha uma crate própria (`armazem-import`) e a CLI só compõe as
novas peças.

## Notas

- Rust edition 2024, `publish = false`, toolchain 1.100.
- Runtime do laboratório usa apenas `std` e as crates do workspace.
- Dependências externas apenas nas aulas: `crossbeam-queue = "0.3.14"` para o
  exemplo de fila lock-free e `loom = "0.7.3"` como dependência de teste para o
  modelo determinístico.
- Os arquivos em `lab/snapshots/` são cópias dos códigos iniciais do site e não
  fazem parte de nenhum alvo Cargo.
