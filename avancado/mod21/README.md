# Módulo 21: Internals de async — Future, Pin, runtime e reactor

Códigos espelhados do site do curso: [Módulo 03 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-3/).

**Objetivo do módulo:** evoluir o `armazem` do Módulo 02 com um runtime
assíncrono próprio (`Executor`, reactor `mio`, timers, `Pin`/`Unpin`,
cancelamento) e um servidor TCP concorrente com timeout e shutdown gracioso.

O diretório é um workspace Cargo com dois grupos de pacotes:

- `aulas/`: exemplos executáveis e testes das aulas (`mod21-aulas`).
- `armazem/crates/`: o estado final do laboratório opcional:
  - `armazem-core`: domínio, erros, `Metricas` e porta `Armazem` (inalterado
    do Módulo 02);
  - `armazem-store`: `ArmazemSharded` (inalterado do Módulo 02);
  - `armazem-import`: ator de importação (inalterado do Módulo 02);
  - `armazem-cli`: CLI existente (inalterada do Módulo 02);
  - `armazem-runtime`: executor single-thread, `Spawner`, `Reactor` `mio`,
    `Relogio` real/manual, `Sleep`, `Timeout`, `Selecionar`, `Sinal`,
    `TcpListener` e `TcpStream` assíncronos;
  - `armazem-server`: biblioteca e binário do servidor TCP mínimo com
    protocolo textual temporário, timeout de ociosidade, cancelamento de
    conexões ociosas e shutdown gracioso.
- `lab/snapshots/`: cópias dos arquivos iniciais com `TODO` de cada etapa do
  laboratório (não participam do build).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod21/`; `teste-deterministico.rs` fica em
`aulas/tests/teste_deterministico.rs` e `tokio-testes.rs` em
`aulas/tests/tokio_testes.rs`; `tokio-runtime.rs` fica em
`aulas/exemplos/tokio-runtime.rs`. O laboratório usa `std` + `mio`; Tokio entra
só no crate `aulas` para os exemplos comparativos da Aula 5.

## Aulas (`aulas/`)

| Snippet original | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `future-manual.rs` | `aulas/exemplos/future-manual.rs` | `aula-future-manual` |
| `executor-minimo.rs` | `aulas/exemplos/executor-minimo.rs` | `aula-executor-minimo` |
| `pin-unpin.rs` | `aulas/exemplos/pin-unpin.rs` | `aula-pin-unpin` |
| `combinador-seguro.rs` | `aulas/exemplos/combinador-seguro.rs` | `aula-combinador-seguro` |
| `cancelamento-drop.rs` | `aulas/exemplos/cancelamento-drop.rs` | `aula-cancelamento-drop` |
| `cancel-safety.rs` | `aulas/exemplos/cancel-safety.rs` | `aula-cancel-safety` |
| `timer-minimo.rs` | `aulas/exemplos/timer-minimo.rs` | `aula-timer-minimo` |
| `reactor-mio.rs` | `aulas/exemplos/reactor-mio.rs` | `aula-reactor-mio` |
| `teste-deterministico.rs` | `aulas/tests/teste_deterministico.rs` | teste `teste_deterministico` |
| `tokio-runtime.rs` | `aulas/exemplos/tokio-runtime.rs` | `aula-tokio-runtime` (Tokio) |
| `tokio-testes.rs` | `aulas/tests/tokio_testes.rs` | teste `tokio_testes` (Tokio) |

Exemplos de execução:

```bash
cargo run -q -p mod21-aulas --bin aula-future-manual
cargo run -q -p mod21-aulas --bin aula-executor-minimo
cargo run -q -p mod21-aulas --bin aula-pin-unpin
cargo run -q -p mod21-aulas --bin aula-combinador-seguro
cargo run -q -p mod21-aulas --bin aula-cancelamento-drop
cargo run -q -p mod21-aulas --bin aula-cancel-safety
cargo run -q -p mod21-aulas --bin aula-timer-minimo
cargo run -q -p mod21-aulas --bin aula-reactor-mio
cargo run -q -p mod21-aulas --bin aula-tokio-runtime
cargo test -p mod21-aulas --test teste_deterministico
cargo test -p mod21-aulas --test tokio_testes
```

Saídas de referência:

```text
poll 1: Pending (pedindo nova chance)
poll 2: Pending (pedindo nova chance)
poll 3: Ready
total=50
```

```text
resultado=42
polls=3
```

```text
numero=11
fixo=7
futuro fixado no stack
```

```text
a=20 b=22
soma=42
```

```text
antes do drop: drops=0
depois do drop: drops=1
```

```text
futuro cancelado no meio da linha
parcial preservado="ab" posicao=2
linha=abc
```

```text
proximo_em_ms=10
vencidos_15ms=[0]
vencidos_40ms=[1]
ids=0,1
```

```text
evento=aceitacao
evento=leitura
bytes=ping
```

## Laboratório (`armazem/` e `lab/`)

| Snippet original | Arquivo no repositório |
| --- | --- |
| `lab/passo-1-executor-inicial.rs` | `lab/snapshots/passo-1-executor-inicial.rs` |
| `lab/passo-1-executor-solucao.rs` | `lab/intermediarios/passo-1-executor-solucao.rs` |
| `lab/passo-2-clock-inicial.rs` | `lab/snapshots/passo-2-clock-inicial.rs` |
| `lab/passo-2-clock-solucao.rs` | `armazem/crates/armazem-runtime/src/clock.rs` |
| `lab/passo-2-reactor-inicial.rs` | `lab/snapshots/passo-2-reactor-inicial.rs` |
| `lab/passo-2-reactor-solucao.rs` | `armazem/crates/armazem-runtime/src/reactor.rs` |
| `lab/passo-2-executor-solucao.rs` | `armazem/crates/armazem-runtime/src/executor.rs` |
| `lab/passo-2-lib-solucao.rs` | `armazem/crates/armazem-runtime/src/lib.rs` |
| `lab/passo-2-executor-testes-solucao.rs` | `armazem/crates/armazem-runtime/tests/executor.rs` |
| `lab/passo-2-tempo-testes-solucao.rs` | `armazem/crates/armazem-runtime/tests/tempo.rs` |
| `lab/passo-3-net-inicial.rs` | `lab/snapshots/passo-3-net-inicial.rs` |
| `lab/passo-3-net-solucao.rs` | `armazem/crates/armazem-runtime/src/net.rs` |
| `lab/passo-3-server-inicial.rs` | `lab/snapshots/passo-3-server-inicial.rs` |
| `lab/passo-3-server-solucao.rs` | `lab/intermediarios/passo-3-server-solucao.rs` |
| `lab/passo-3-main-solucao.rs` | `armazem/crates/armazem-server/src/main.rs` |
| `lab/passo-4-sinal-inicial.rs` | `lab/snapshots/passo-4-sinal-inicial.rs` |
| `lab/passo-4-sinal-solucao.rs` | `armazem/crates/armazem-runtime/src/sinal.rs` |
| `lab/passo-4-server-inicial.rs` | `lab/snapshots/passo-4-server-inicial.rs` |
| `lab/passo-4-server-solucao.rs` | `armazem/crates/armazem-server/src/lib.rs` |
| `lab/passo-4-servidor-testes-solucao.rs` | `armazem/crates/armazem-server/tests/servidor.rs` |

O servidor final atende comandos textuais em uma conexão por linha
(protocolo temporário, substituído pelo binário versionado no Módulo 04):

```bash
cargo run -q -p armazem-server -- --endereco 127.0.0.1:0 --shards 4 --timeout-ms 1000
```

Saída esperada (porta efêmera escolhida pelo SO):

```text
escutando=127.0.0.1:45177 shards=4 timeout_ms=1000
```

Em outra conexão TCP:

```text
inserir sku-1 abc
obter sku-1
listar
encerrar
```

```text
ok: inserido sku-1 (3 bytes)
ok: sku-1=abc
ok: [sku-1]
ok: encerrando
```

Ao final:

```text
shutdown: insercoes=1 leituras=1 remocoes=0 erros=0 importados=0
```

Uma conexão ociosa recebe `erro: timeout` após `timeout_ms`; o comando
`encerrar` em outra conexão cancela as conexões ociosas.

## Validação

Executar a partir deste diretório (`avancado/mod21`):

```bash
cargo check --workspace --all-targets
cargo test --workspace
cargo test -p armazem-server --test servidor
```

Resumo da suíte:

- `armazem-runtime`: 5 testes em `tests/executor.rs` e 4 em `tests/tempo.rs`;
- `armazem-server`: 2 testes unitários (`Config` e `processar_comando`) e 3
  de integração TCP em `tests/servidor.rs`;
- `armazem-core` (6), `armazem-store` (8 + 2 de concorrência + 1 de `loom`),
  `armazem-import` (4) e `armazem-cli` (9) continuam passando como no Módulo 02;
- `mod21-aulas`: 1 teste em `tests/teste_deterministico.rs` e 2 testes com Tokio em `tests/tokio_testes.rs`.

## Relação com o Módulo 02

O Módulo 03 parte do workspace do Módulo 02 e não altera `armazem-core`,
`armazem-store`, `armazem-import` nem `armazem-cli`. Ele acrescenta duas
crates: `armazem-runtime` (executor, reactor `mio`, timers, rede e sinal) e
`armazem-server` (servidor TCP que compõe `ArmazemSharded` com o runtime).

O servidor implementa o mesmo contrato de comandos do `armazem` em um
protocolo textual temporário; o protocolo binário versionado chega no Módulo
04.

## Notas

- Rust edition 2024, `publish = false`, toolchain 1.100.
- Runtime do laboratório: `std` + `mio = "1.2"` (`net`, `os-poll`).
- `Tokio` não é dependência do workspace; aparece apenas como comparação na
  Aula 5.
- `armazem-runtime` é single-thread de propósito (`Rc<RefCell<_>>` para os
  futures, `Arc<Mutex<_>>` para a fila de IDs); o `Waker` é `Send + Sync`.
- Tempo é injetável via `RelogioManual` para testes determinísticos sem
  `sleep`.
- Os arquivos em `lab/snapshots/` são cópias dos códigos iniciais do site e não
  fazem parte de nenhum alvo Cargo.
