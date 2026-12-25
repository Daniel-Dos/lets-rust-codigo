# Módulo 16: Mensageria (RabbitMQ, SQS e idempotência)

Códigos espelhados do site do curso: [Módulo 6 da trilha intermediária](https://daniel-dos.github.io/rust/rust-middle/rust-module-6/).

**Objetivo do módulo:** publicar e consumir mensagens com contrato JSON, tratar ack, nack, DLQ e redelivery, registrar a inbox na mesma transação do efeito e encerrar workers com shutdown gracioso.

Os snippets foram copiados sem alteração de `Rust-curso-pt-br/static/code/mod16/`. A pasta `exemplos/` contém as aulas e `lab/` contém o laboratório opcional. Todos os binários compilam; os iniciais do laboratório são stubs com `TODO` que apenas imprimem o passo pendente, e as soluções só precisam dos serviços para executar.

## Aulas

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `mensagem-contrato.rs` | `exemplos/mensagem-contrato.rs` | `aula-mensagem-contrato` |
| `rabbitmq-produtor.rs` | `exemplos/rabbitmq-produtor.rs` | `aula-rabbitmq-produtor` |
| `rabbitmq-consumidor-dlq.rs` | `exemplos/rabbitmq-consumidor-dlq.rs` | `aula-rabbitmq-consumidor-dlq` |
| `sqs-fila-redrive.rs` | `exemplos/sqs-fila-redrive.rs` | `aula-sqs-fila-redrive` |
| `sqs-consumidor.rs` | `exemplos/sqs-consumidor.rs` | `aula-sqs-consumidor` |
| `sqs-fifo.rs` | `exemplos/sqs-fifo.rs` | `aula-sqs-fifo` |
| `consumidor-idempotente.rs` | `exemplos/consumidor-idempotente.rs` | `aula-consumidor-idempotente` |
| `worker-shutdown.rs` | `exemplos/worker-shutdown.rs` | `aula-worker-shutdown` |

## Laboratório

| Snippet original | Arquivo | Binário |
| --- | --- | --- |
| `lab/passo-1-publicar-consumir.rs` | `lab/passo-1-publicar-consumir.rs` | `lab-passo-1-inicial` |
| `lab/passo-1-solucao.rs` | `lab/passo-1-solucao.rs` | `lab-passo-1-solucao` |
| `lab/passo-2-ack-dlq.rs` | `lab/passo-2-ack-dlq.rs` | `lab-passo-2-inicial` |
| `lab/passo-2-solucao.rs` | `lab/passo-2-solucao.rs` | `lab-passo-2-solucao` |
| `lab/passo-3-idempotencia.rs` | `lab/passo-3-idempotencia.rs` | `lab-passo-3-inicial` |
| `lab/passo-3-solucao.rs` | `lab/passo-3-solucao.rs` | `lab-passo-3-solucao` |
| `lab/passo-4-shutdown.rs` | `lab/passo-4-shutdown.rs` | `lab-passo-4-inicial` |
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
workspace `basico/mod10` nem altera o `catalogo-api` que você construiu lá. A
evolução contínua do `catalogo-api` descrita no site é feita no seu próprio
projeto, seguindo a seção **Aplicando no `catalogo-api`** do respectivo
laboratório. A implementação integrada de referência da trilha intermediária,
com Postgres, JWT/Argon2id, mensageria e profiling, fica em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
(domínio `biblioteca`), não neste diretório.

## Notas

- `aula-mensagem-contrato` e `aula-worker-shutdown` rodam sem serviços.
- As aulas `aula-rabbitmq-*` precisam de RabbitMQ em `AMQP_ADDR` (padrão `amqp://catalogo:catalogo@localhost:5672/%2f`).
- As aulas e o laboratório com `aws-sdk-sqs` apontam para o Floci em `AWS_ENDPOINT_URL` (padrão `http://localhost:4566`) com credenciais `test`.
- `aula-consumidor-idempotente` e os passos 3 e 4 do laboratório precisam de Postgres em `DATABASE_URL` (padrão `postgres://catalogo:catalogo@localhost:55432/catalogo` no exemplo e `localhost:5432` no laboratório) com as tabelas `produtos` e `mensagens_processadas` criadas conforme o módulo.
- Dependências alinhadas ao workspace `desafio-final-rust/intermediario` (`lapin` 4.13, `tokio` 1.54.1, `serde` 1.0.230, `sqlx` 0.9.1) e às versões documentadas para o AWS SDK (`aws-config` 1.15, `aws-sdk-sqs` 1.127, `aws-credential-types` 1).
- Os avisos de código não usado (`dead_code`, `unused_imports`, `unused_variables`, `unused_mut`, `unused_assignments`) estão permitidos no `Cargo.toml` para manter os snippets idênticos ao site e a validação sem ruído.
