# Módulo extra: IA em Rust com Rig

Página do módulo no site: <https://daniel-dos.github.io/rust/docs/rust-extra/ia/estrutura>

## Objetivo

Construir o `estante`, um CLI local que recebe uma pergunta e responde usando
um modelo de fundação como componente do programa. O projeto é cumulativo: cada
aula evolui o mesmo crate em [`estante/`](estante/).

A aula 02 cria o primeiro agente com Rig 0.48.0. O Ollama local com
`gemma4:e2b` é o provider padrão. DeepSeek e OpenAI ficam disponíveis como
exemplos opcionais, sem mudar o código do agente.

Os arquivos atuais de `Cargo.toml` e `src/` são espelhados de
`static/code/ia/estante` no repositório do site. `Cargo.lock` e este README
ficam apenas neste repositório.

## Estrutura

- `estante/src/main.rs`: lê a pergunta e imprime a resposta.
- `estante/src/lib.rs`: raiz da biblioteca, sem `mod.rs`.
- `estante/src/erro.rs`: erros do CLI, do provider e do agente.
- `estante/src/provedor.rs` e `estante/src/provedor/`: configuração do
  provider, escolha do cliente e um módulo para cada provider.
- `estante/src/agente.rs` e `estante/src/agente/`: prompt de sistema e a
  chamada única ao modelo.

Os providers concretos são apagados em `DynModel<Completion>`, do próprio Rig.
Por isso `agente/chamada.rs` atende Ollama, DeepSeek e OpenAI sem `match` de
provider e sem trait própria.

## Como rodar

Os comandos partem de `extras/ia/estante`. O `rust-toolchain.toml` da raiz do
repositório fixa o toolchain 1.100. A versão do Rig fica fixada em
`Cargo.toml`.

O caminho principal usa o Ollama local, sem chave:

```bash
cd extras/ia/estante
cargo run -- "O que é ownership?"
```

O servidor do Ollama e o modelo `gemma4:e2b` precisam estar disponíveis na sua
máquina. O projeto não inicia o servidor nem baixa modelo.

### Providers opcionais

| Provider | Variável de escolha | Chave | Modelo padrão |
| --- | --- | --- | --- |
| Ollama | ausente ou `ollama` | não precisa | `gemma4:e2b` |
| DeepSeek | `deepseek` | `DEEPSEEK_API_KEY` | constante `DEEPSEEK_V4_FLASH` do Rig |
| OpenAI | `openai` | `OPENAI_API_KEY` | constante `GPT_5_4_MINI` do Rig |

```bash
ESTANTE_PROVEDOR=deepseek DEEPSEEK_API_KEY=... cargo run -- "O que é ownership?"

ESTANTE_PROVEDOR=openai OPENAI_API_KEY=... cargo run -- "O que é ownership?"
```

Somente o provider escolhido é inicializado. Nenhuma chave fica no repositório.
O valor de `ESTANTE_PROVEDOR` não diferencia maiúsculas de minúsculas; um nome
desconhecido retorna erro com os valores aceitos.

## Testes

```bash
cd extras/ia/estante
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
```

Os testes usam `rig::test_utils`, com modelo e respostas roteirizadas. Não
sobem o Ollama, não leem chaves reais e não acessam a rede. Os providers remotos
são montados nos testes com chave fictícia apenas para conferir o modelo
selecionado.

## Validação

O projeto entra na matriz da CI do repositório e no `scripts/validar.sh`. A
validação padrão roda `cargo check --workspace --all-targets` e
`cargo test --workspace` em `extras/ia/estante`.
