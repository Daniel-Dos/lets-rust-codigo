# Let's Rust: códigos das aulas

[![CI](https://github.com/Daniel-Dos/lets-rust-codigo/actions/workflows/ci.yml/badge.svg)](https://github.com/Daniel-Dos/lets-rust-codigo/actions/workflows/ci.yml)

Projetos Cargo com os exemplos e laboratórios do curso **Let's Rust**, trilhas
básica, intermediária, avançada e módulos extras (em publicação). Cada módulo é
um projeto independente (pacote ou workspace) com o próprio `Cargo.toml`,
`Cargo.lock` e `README.md`; os projetos espelham os snippets de `static/code/`
do repositório do curso quando há origem no site.

- **Site do curso:** <https://daniel-dos.github.io/rust/>
- **Repositório do site:** <https://github.com/Daniel-Dos/rust>
- **Projeto final das trilhas:** <https://github.com/Daniel-Dos/desafio-final-rust>

## Módulos

### Trilha básica (`basico/`)

| Módulo | Tema | Projeto | Código |
| --- | --- | --- | --- |
| 01 | Introdução e fundamentos da linguagem Rust | [`basico/mod01`](basico/mod01/) | [`mod1`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod1) |
| 02 | Controle de fluxo, coleções e modelagem de dados | [`basico/mod02`](basico/mod02/) | [`mod2`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod2) |
| 03 | Funções, métodos e pattern matching | [`basico/mod03`](basico/mod03/) | [`mod3`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod3) |
| 04 | Ownership, borrowing e lifetimes | [`basico/mod04`](basico/mod04/) | [`mod4`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod4) |
| 05 | Traits e generics | [`basico/mod05`](basico/mod05/) | [`mod5`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod5) |
| 06 | Tratamento de erros | [`basico/mod06`](basico/mod06/) | [`mod6`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod6) |
| 07 | Coleções e iteradores | [`basico/mod07`](basico/mod07/) | [`mod7`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod7) |
| 08 | Módulos, crates e Cargo | [`basico/mod08`](basico/mod08/) | [`mod8`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod8) |
| 09 | Testes e qualidade de código | [`basico/mod09`](basico/mod09/) | [`mod9`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod9) |
| 10 | Web, async e deploy | [`basico/mod10`](basico/mod10/) | [`mod10`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod10) |

### Trilha intermediária (`intermediario/`)

| Módulo do curso | Módulo no repo | Tema | Projeto | Código |
| --- | --- | --- | --- | --- |
| 01 | `mod11` | Threads, escopo, canais, estado compartilhado e atomics | [`intermediario/mod11`](intermediario/mod11/) | [`mod11`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod11) |
| 02 | `mod12` | Async e Tokio avançados | [`intermediario/mod12`](intermediario/mod12/) | [`mod12`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod12) |
| 03 | `mod13` | Macros (`macro_rules!` e proc macros) | [`intermediario/mod13`](intermediario/mod13/) | [`mod13`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod13) |
| 04 | `mod14` | Postgres e `sqlx` | [`intermediario/mod14`](intermediario/mod14/) | [`mod14`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod14) |
| 05 | `mod15` | Arquitetura em camadas e `serde` | [`intermediario/mod15`](intermediario/mod15/) | [`mod15`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod15) |
| 06 | `mod16` | Mensageria (RabbitMQ, SQS e idempotência) | [`intermediario/mod16`](intermediario/mod16/) | [`mod16`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod16) |
| 07 | `mod17` | Segurança | [`intermediario/mod17`](intermediario/mod17/) | [`mod17`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod17) |
| 08 | `mod18` | Performance e profiling | [`intermediario/mod18`](intermediario/mod18/) | [`mod18`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod18) |
| 09 | `mod29` | Cache, Redis e resiliência | [`intermediario/mod29`](intermediario/mod29/) | [`mod29`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod29) |
| 10 | `mod30` | Testes avançados e entrega contínua | [`intermediario/mod30`](intermediario/mod30/) | [`mod30`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod30) |

### Trilha avançada (`avancado/`, em publicação)

| Módulo do curso | Módulo no repo | Tema | Projeto | Código |
| --- | --- | --- | --- | --- |
| 01 | `mod19` | Arquitetura de sistemas e APIs em Rust | [`avancado/mod19`](avancado/mod19/) | [`mod19`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod19) |
| 02 | `mod20` | Concorrência avançada (memória, lock-free e atores) | [`avancado/mod20`](avancado/mod20/) | [`mod20`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod20) |
| 03 | `mod21` | Internals de async (Future, Pin, runtime e reactor) | [`avancado/mod21`](avancado/mod21/) | [`mod21`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod21) |
| 04 | `mod22` | Redes e protocolos binários (framing, codec, handshake e half-close) | [`avancado/mod22`](avancado/mod22/) | [`mod22`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod22) |
| 05 | `mod23` | Persistência de baixo nível (WAL, snapshot, recuperação e LSM) | [`avancado/mod23`](avancado/mod23/) | [`mod23`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod23) |
| 06 | `mod24` | `unsafe`, memória e FFI (layout, wrappers seguros, C e `mmap`) | [`avancado/mod24`](avancado/mod24/) | [`mod24`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod24) |
| 07 | `mod25` | Performance de baixo nível e data-oriented design | [`avancado/mod25`](avancado/mod25/) | [`mod25`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod25) |
| 08 | `mod26` | Sistemas distribuídos I (falhas, tempo e consistência) | [`avancado/mod26`](avancado/mod26/) | [`mod26`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod26) |
| 09 | `mod27` | Sistemas distribuídos II (replicação, consenso e rebalanceamento) | [`avancado/mod27`](avancado/mod27/) | [`mod27`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod27) |
| 10 | `mod28` | Observabilidade, operação e caos | [`avancado/mod28`](avancado/mod28/) | [`mod28`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28) |

### Módulos extras (`extras/`, em publicação)

| Módulo | Tema | Projeto | Código no site |
| --- | --- | --- | --- |
| IA em Rust com Rig | Primeiro agente com Rig, Ollama e providers opcionais | [`extras/ia/estante`](extras/ia/estante/) | [`rust-extra/ia`](https://github.com/Daniel-Dos/rust/tree/main/docs/rust-extra/ia) |

A numeração global acompanha as pastas de `static/code/` do site: a trilha
intermediária usa `mod11` a `mod18`, o Módulo 09 usa `mod29` e o Módulo 10 usa
`mod30` (o `mod19` em diante pertence à trilha avançada). As soluções dos
projetos finais ficam apenas no
[`desafio-final-rust`](https://github.com/Daniel-Dos/desafio-final-rust);
este repositório traz exemplos das aulas, laboratórios opcionais e o fio
condutor acumulativo da trilha intermediária em
[`intermediario/catalogo-api`](intermediario/catalogo-api/).

#### Trilha intermediária: `catalogo-api`

O workspace [`intermediario/catalogo-api`](intermediario/catalogo-api/) é o
estado final acumulado do `catalogo-api` do Módulo 10 do básico depois dos
módulos intermediários: domínio `catalogo` com `catalogo-core` e
`catalogo-api`, Postgres com migrations, camadas, configuração tipada, outbox e
inbox com RabbitMQ, autenticação JWT com Argon2id, perfil de release com LTO e
benchmark `criterion`, cache Redis opcional com circuit breaker e fallback,
testes de propriedade, tempo pausado e integração sob variáveis de ambiente.

Ele não é um espelho de snippets e não tem marcos em commits ou tags: o
histórico por módulo está em
[`docs/evolucao.md`](intermediario/catalogo-api/docs/evolucao.md). Os snippets
isolados de cada módulo continuam em `intermediario/mod11` a `mod18`, `mod29` e
`mod30`. A solução completa do projeto final, com o domínio `biblioteca` e mais
recursos, fica em `desafio-final-rust/intermediario`.

#### Trilha avançada: `armazem`

O projeto condutor da trilha avançada é o `armazem`, um serviço de
chave-valor com motor de armazenamento próprio, construído em estágios. O
`avancado/mod19` é um workspace com:

- `aulas/`: exemplos das cinco aulas (`mod19-aulas`);
- `armazem/crates/`: o estado final do laboratório: `armazem-core`
  (domínio, erros e porta), `armazem-store` (adapter em memória) e
  `armazem-cli` (configuração, composition root e comandos);
- `lab/snapshots/`: cópias dos arquivos iniciais com `TODO` de cada etapa.

Cada módulo seguinte da trilha avançada evolui esse mesmo workspace. No
Módulo 09 o `armazem` ganha o cluster real em TCP e a camada
`armazem-service`; no Módulo 10 ganha `armazem-obs`, o protocolo
administrativo v2, o perfil rápido do WAL e o caos no serviço real. O
workspace do Módulo 10 termina integrado, e o `desafio-final-rust` mantém a
solução de referência documentada como entregável de portfólio.

#### Módulo extra: `estante`

O projeto condutor do módulo extra de IA é o `estante`, um CLI local que
começa na aula 02 com uma pergunta e uma resposta. Ele é cumulativo: as aulas
seguintes evoluem o mesmo crate em [`extras/ia/estante`](extras/ia/estante/).
Os arquivos atuais de `Cargo.toml` e `src/` são espelhados de
`static/code/ia/estante` no site.

O Ollama local com `gemma4:e2b` é o provider padrão. DeepSeek e OpenAI ficam
como exemplos opcionais, escolhidos por `ESTANTE_PROVEDOR`; a chave de cada um
vem do ambiente e nunca do repositório. Os testes usam `rig::test_utils` e não
precisam de Ollama, chave ou rede:

```bash
cd extras/ia/estante
cargo test --locked
```

O teste manual com o modelo local é opcional: `cargo run -- "sua pergunta"`.

## Requisitos

- **Rust 1.100** com `rustfmt` e `clippy`, fixado em
  [`rust-toolchain.toml`](rust-toolchain.toml); o `rustup` baixa a versão ao
  entrar em qualquer módulo.
- **Python 3** apenas para o script de espelhamento.
- Serviços externos (**Postgres**, **RabbitMQ**, **Floci/SQS** ou **Docker**)
  são opcionais: nenhum módulo precisa deles para compilar ou rodar `cargo test`.
  Eles só são necessários para executar os exemplos que conectam de fato a um
  serviço, e cada README de módulo indica endereço, variável e schema.

## Como usar

Cada módulo é independente; entre no diretório dele antes de rodar qualquer
comando.

```bash
cd basico/mod01

# valida todos os alvos (bins, libs, benches, testes) e roda os testes
cargo check --workspace --all-targets
cargo test --workspace

# executa um binário (os nomes dos alvos estão no README e no Cargo.toml)
cargo run --bin aula-hello-world
```

Para validar todos os módulos publicados e o workspace `catalogo-api` de uma vez:

```bash
./scripts/validar.sh
```

Os nomes dos binários seguem `aula-<arquivo>` (exemplos de aula) e
`lab-<passo>` (laboratório; `lab-passo-N-inicial` e `lab-passo-N-solucao` quando
o exercício tem gabarito). O `README.md` de cada módulo traz a tabela
arquivo → binário → comando.

Os snippets são cópias fiéis dos arquivos do site, inclusive da formatação
didática. Por isso o repositório **não** roda `rustfmt` nem `clippy` como
critério; o que vale é compilar sem erros e testes passando. Alguns `Cargo.toml`
desligam lints de código não usado ou imports não usados para manter os
exemplos idênticos ao site.

## Exceções e pontos de atenção

- `intermediario/mod11/nao-compila/erro-e0373.rs`: snippet que **não compila de
  propósito** (erro E0373, borrow sem `move`). Fica fora do build; o comando para
  reproduzir o erro está no README do módulo.
- `basico/mod08` e `intermediario/mod15`: os snippets de exemplo formam
  workspaces com crates de apoio (`crud-core`/`crud-cli` e `catalogo-api`) para
  que os exemplos da aula compilem como projetos reais.
- `intermediario/mod14`: usa cache `.sqlx` offline; `cargo check`/`cargo test`
  não precisam de Postgres. Para rodar os exemplos, suba um Postgres e aplique
  as migrations em `migrations/`.
- `intermediario/mod16`: aulas e lab usam RabbitMQ, Floci/SQS e Postgres; os
  stubs iniciais do lab compilam e imprimem o passo pendente.
- `intermediario/mod17`: as soluções usam Postgres para executar; compilam sem
  ele.
- `intermediario/mod29`: as aulas e os passos 2 e 4 do laboratório usam Redis em
  `REDIS_URL` (padrão `redis://127.0.0.1:6379/`). O teste de integração
  `testes/redis-teste.rs` fica atrás da feature `redis-integration` e só roda
  com `--features redis-integration --test redis-teste`.
- `intermediario/mod30`: o teste `integracao-infra` e os passos 4 do laboratório
  usam Postgres em `DATABASE_URL` e Redis em `REDIS_URL` (padrões
  `postgres://catalogo:catalogo@127.0.0.1:5432/catalogo` e
  `redis://127.0.0.1:6379/`). Ficam atrás da feature `integration` e só rodam
  com `--features integration`. `aula-smoke-test` faz uma requisição HTTP simples
  para o endereço informado como argumento.
- `intermediario/mod18`: benchmarks com `criterion` e o exemplo de `pprof`
  precisam de perfis de compilação (`cargo bench` em `aulas/` e `lab/`; veja o
  README do módulo). A validação padrão usa `cargo check --workspace --all-targets`
  e `cargo test --workspace`; `cargo bench --no-run` compila os benchmarks no
  perfil de bench.
- `basico/mod10`: o laboratório inclui `compose.yaml`, `Dockerfile` e CI do
  projeto `catalogo`; o build Docker não é executado na validação.
- `intermediario/catalogo-api`: workspace acumulativo com `Cargo.toml`,
  `compose.yaml`, `Dockerfile` e CI próprios; não é espelho de snippets e não
  depende de `basico/mod10` por path. A validação padrão roda `cargo check
  --workspace --all-targets` e `cargo test --workspace` sem serviços; os testes
  de integração com Postgres, RabbitMQ e Redis são pulados sem as variáveis
  `TEST_*`. O build Docker e o workflow de release não fazem parte da solução
  enxuta.
- `avancado/mod19`: o workspace `avancado/mod19` reúne `aulas`, `armazem-core`,
  `armazem-store` e `armazem-cli`; os arquivos iniciais com `TODO` ficam em
  `lab/snapshots/` e não fazem parte do build. As soluções dos quatro passos
  são os próprios fontes do workspace `armazem/crates/` (mais os exemplos de
  aula em `aulas/exemplos/`).
- `avancado/mod20`: acrescenta `armazem-import` e `loom` como dependência de
  teste; `aulas` usa `crossbeam-queue` e `loom`.
- `avancado/mod21`: acrescenta `armazem-runtime` (com `mio`) e
  `armazem-server`; o Tokio entra só no crate `aulas`, como comparação na
  Aula 5 (`aula-tokio-runtime` e o teste `tokio_testes`), sem alterar o runtime
  do `armazem`.

## Como a trilha intermediária se conecta ao Módulo 10

No site, o projeto condutor da trilha intermediária é o `catalogo-api` que o
aluno constrói no Módulo 10 do básico. Cada laboratório intermediário tem uma
seção **Aplicando no `catalogo-api`** indicando o que muda no próprio projeto
do aluno a cada módulo (Postgres, camadas, mensageria, segurança, performance,
cache com Redis/resiliência, testes avançados e entrega contínua).

Aqui no `lets-rust-codigo` a trilha aparece em dois formatos complementares:

- **`intermediario/catalogo-api`:** fio condutor estrutural e acumulativo, no
  domínio `catalogo`. Mostra o estado final enxuto depois dos dez módulos, sem
  marcos em commits ou tags, e documenta cada mudança em
  [`docs/evolucao.md`](intermediario/catalogo-api/docs/evolucao.md).
- **`intermediario/modNN`:** snippets isolados por módulo, espelhando
  `static/code/`. Nenhum módulo intermediário depende do workspace
  `basico/mod10` por path, e o crate `catalogo-api` de apoio em
  `intermediario/mod15` é uma versão mínima só para o exemplo do composition
  root compilar. O `mod17` demonstra Argon2id e JWT em exemplos isolados e num
  laboratório com schema próprio, e não altera o `catalogo-api` do Módulo 10.

A implementação integrada de referência do projeto final, mais completa e com o
domínio `biblioteca`, está em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario):
Postgres, JWT/Argon2id, RabbitMQ, cache Redis opcional com circuit breaker e
fallback, observabilidade, profiling, testes de propriedade e tempo pausado, CI
com cobertura e workflow de release/GHCR com rollback. Para acompanhar a
continuidade do `catalogo-api`, use o workspace acumulado ou o seu projeto do
Módulo 10 como base e siga as seções do site em cada módulo da trilha
intermediária.

## Espelhamento

A fonte de verdade dos snippets é `static/code/` do repositório do site. O
script [`scripts/espelhar.py`](scripts/espelhar.py) usa
[`scripts/mapa.json`](scripts/mapa.json) para copiar cada arquivo do site para o
destino dentro dos projetos Cargo:

```bash
# verifica se todos os snippets do site estão mapeados e idênticos aos do repo
python3 scripts/espelhar.py --site-dir ../Rust-curso-pt-br --check

# recopia os arquivos fiéis (rode após atualizar snippets no site)
python3 scripts/espelhar.py --site-dir ../Rust-curso-pt-br
```

O mapa separa:

- **`arquivos`**: cópias fiéis, conferidas byte a byte;
- **`adaptados`**: arquivos derivados de um snippet com ajuste mínimo de
  scaffold (ex.: `Cargo.toml` de workspace com um membro extra, `Dockerfile`,
  `lib.rs` com `mod store` e `tests/common/mod.rs` unificado). O script confere
  que o destino existe e o motivo do ajuste fica registrado no próprio mapa.

A CI em [`.github/workflows/ci.yml`](.github/workflows/ci.yml) roda a checagem
do espelhamento contra o site e valida cada módulo (`cargo check --workspace
--all-targets` e `cargo test --workspace`) em uma matriz com os 23 módulos
publicados e o workspace `catalogo-api`.

## Licença

[MIT](LICENSE).
