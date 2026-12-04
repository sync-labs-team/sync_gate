<div align="center">

<img src="docs/assets/logo.svg" alt="Logo do sync_gate" width="88" />

# sync_gate

[English](README.md) | Português | [Español](README.es.md)

**O sync_gate organiza os comandos dos agentes de programação em uma fila para controlar o uso da memória RAM.**

<a href="https://github.com/sync-labs-team/sync_gate/releases/latest"><img src="https://img.shields.io/github/v/release/sync-labs-team/sync_gate?style=flat&color=E84524&label=release" alt="Versão mais recente" /></a>
<a href="https://github.com/sync-labs-team/sync_gate/releases"><img src="https://img.shields.io/github/downloads/sync-labs-team/sync_gate/total?style=flat&color=111111" alt="Total de downloads" /></a>
<a href="#licença"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat" alt="Licença: MIT ou Apache-2.0" /></a>
<img src="https://img.shields.io/badge/platforms-Windows%20x64%20%7C%20Linux%20x64%2C%20arm64-4493F8?style=flat" alt="Plataformas: Windows x64, Linux x64 e arm64" />
<br />
<img src="https://img.shields.io/badge/made%20with-Rust%201.95%2B-000000?style=flat&logo=rust&logoColor=white" alt="Feito em Rust 1.95 ou mais recente" />
<img src="https://img.shields.io/badge/MCP-shared%20hub-111111?style=flat&logo=modelcontextprotocol&logoColor=white" alt="MCP: hub compartilhado" />
<img src="https://img.shields.io/badge/PostgreSQL-per%20command-4169E1?style=flat&logo=postgresql&logoColor=white" alt="PostgreSQL: um banco por comando" />
<img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=flat&logo=claude&logoColor=white" alt="Plugin para Claude Code" />
<img src="https://img.shields.io/badge/Codex-plugin-111111?style=flat" alt="Plugin para Codex" />

**[Instalação](#instalação) · [Início rápido](#início-rápido) · [Documentação](#documentação) · [Site](https://gate.synclabs.team)**

<img src="docs/assets/demo.svg" alt="Dois agentes compartilham uma máquina: o primeiro roda cargo build; o segundo recebe o código 75 e um ticket ao tentar cargo test. sync_gate status mostra uma tarefa em execução e outra na fila. Ao fim do build, sync_gate wait executa os testes" width="880" />

</div>

<!-- s:why -->
## Por que usar

Quando vários agentes de programação executam `cargo build`, `npm test` e `docker build` ao mesmo tempo, a memória pode ficar no limite. Cada sessão ainda abre sua própria cópia dos servidores MCP. No benchmark abaixo, as tarefas de quatro agentes e 10 sessões MCP consumiram 98% da RAM de uma máquina de 16 GB, com aumento de 4957 MB no arquivo de paginação.

Um daemon leve libera os comandos pesados quando o pico estimado cabe no orçamento de memória. Se não couber, o comando fica na fila. Os servidores MCP adotados passam a ser compartilhados. Na mesma máquina e com as mesmas tarefas, o pico caiu para 90%, a paginação cresceu 2549 MB e o número de processos MCP passou de 40 para 4 (233 MB em vez de 2323 MB). A contrapartida é o tempo: 1m50s em vez de 1m16s. No teste com comando simples, o tempo para solicitar uma vaga subiu de 13 ms para 132 ms (mediana de 20 execuções, daemon ocioso; [detalhes](docs/benchmark.md)).

<!-- s:highlights -->
## Destaques

<table>
<tr>
<td width="50%" valign="top">

### Comandos pesados na fila

Builds, testes, instalações e `docker build` entram na fila até haver memória suficiente. Comandos leves rodam na hora, a menos que você use `sync_gate run`.

[Como funciona →](#como-funciona)

</td>
<td width="50%" valign="top">

### Código de saída 75 em vez de travar o agente

Se um comando ainda estiver na fila após `max_wait_secs` (90 s por padrão), ele termina com o código 75 sem executar. Normalmente aparece `queued: ticket N`. O comando `sync_gate wait N` retoma a espera e executa a tarefa com as variáveis do shell atual, não do original. Nos modos de sandbox `mxc` e `unelevated`, não dá para retomar o ticket: a mensagem é `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`. Execute o comando novamente ([sandbox](docs/sandbox.md)).

[Documentação →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### MCP compartilhado entre sessões

Ao adotar um servidor MCP, as sessões compartilham até 3 instâncias por chave, por padrão, em vez de iniciar uma por sessão. Esse limite é configurável.

[Documentação →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### Um banco PostgreSQL por comando

Cada comando de um projeto configurado pode ter seu próprio banco PostgreSQL, excluído ao fim da execução. O daemon mantém um servidor separado usando seus binários do PostgreSQL.

[Documentação →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Sandbox do Codex: você decide

No Windows, o sandbox do Codex só usa sua fila se você autorizar a conta em `guests`.

[Documentação →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Instalador sem acesso de administrador

O instalador grava apenas nas suas pastas, verifica os arquivos com `SHA256SUMS` e tenta restaurar a instalação anterior em caso de falha.

[Documentação →](docs/install.md#recover)

</td>
</tr>
</table>

<!-- s:install -->
## Instalação

Windows x64 (PowerShell):

```powershell
irm https://gate.synclabs.team/install.ps1 | iex
```

Linux x64 e arm64:

```sh
curl -fsSL https://gate.synclabs.team/install.sh | sh
```

Não exige acesso de administrador. O instalador grava apenas nas suas pastas. Atualização, desinstalação e recuperação: [docs/install.md](docs/install.md).

Ainda não há binário nem testes para macOS. Nesse sistema, o mesmo script compila o sync_gate a partir do código-fonte com `cargo` (requer Rust).

<!-- s:quickstart -->
## Início rápido

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lista os seus servidores MCP. Escolha o servidor pelo nome (`sync_gate mcp adopt <nome>`). Nada é adotado automaticamente. Para o Codex, veja o [plugin do agente](docs/install.md#agent-plugin).

<!-- s:how -->
## Como funciona

```mermaid
flowchart LR
    A["agent: cargo build"] --> S["shortcut on PATH"]
    S -- "light command" --> R["runs now"]
    S -- "heavy command" --> D{"sync_gated: enough memory?"}
    D -- "yes" --> R
    D -- "no" --> Q["queue"]
    Q -- "memory frees up" --> R
    Q -- "max_wait_secs" --> E["exit 75"]
    E -- "resumable ticket: queued: ticket N" --> W["sync_gate wait N"] --> Q
    E -- "sandbox mxc/unelevated" --> G["run the command again"]
```

O instalador adiciona atalhos para programas pesados (`cargo`, `npm`, `pnpm`, `docker`, `pytest` e outros) no início do `PATH`. O daemon libera o comando se o pico estimado couber no orçamento de memória. A estimativa parte de um valor inicial e melhora com o histórico da chave de custo (programa, primeiras palavras e nome da pasta). Se um ticket ficar tempo demais na fila, ganha prioridade quando a memória é liberada, para evitar que builds grandes esperem indefinidamente. Isso pode ultrapassar o orçamento: a fila reduz a pressão sobre a memória, mas não garante um teto. Para comandos sem atalho, use `sync_gate run -- <comando>`.

<!-- s:agents -->
## Agentes

<a href="https://docs.anthropic.com/en/docs/claude-code"><img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude Code" /></a>
<a href="https://github.com/openai/codex"><img src="https://img.shields.io/badge/Codex-plugin-111111?style=for-the-badge" alt="Codex" /></a>
<img src="https://img.shields.io/badge/any%20agent-shortcuts%20on%20PATH-555555?style=for-the-badge&logo=gnubash&logoColor=white" alt="Qualquer agente: atalhos no PATH" />

| Agente | Integração |
|---|---|
| Claude Code | plugin com hook de sessão, uma skill e o servidor MCP |
| Codex | plugin com contexto no `SessionStart`, uma skill e o servidor MCP |
| Outros | atalhos no `PATH`, `sync_gate run -- <comando>`, `sync_gate mcp serve` |

<!-- s:benchmark -->
## Benchmark

![Memória com e sem o sync_gate](docs/benchmark.svg)

O benchmark compara as mesmas tarefas na mesma máquina, com e sem o sync_gate. Mede os comandos pesados de 4 agentes e 10 sessões MCP, sem incluir os processos dos agentes. Para repetir o teste: [docs/benchmark.md](docs/benchmark.md).

<details>
<summary>Tabela completa e configuração da máquina</summary>

<!-- bench -->
proxy: heavy commands of 4 agents + 10 MCP sessions; agent processes not included

Candidate d503b62, crates tree 7a3d4ce1ca80.
median of 3 runs, range in parentheses (minimum-maximum).

| Measure | Without sync_gate | With sync_gate |
| --- | --- | --- |
| Jobs lost to memory (confirmed) | 0 (0-0) | 0 (0-0) |
| Jobs lost, memory suspected or unexplained | 0 (0-0) | 0 (0-0) |
| Jobs completed | 4 (4-4) | 4 (4-4) |
| Peak RAM | 98% (93%-99%) | 90% (88%-90%) |
| Paging file growth | 4957 MB (3750 MB-5037 MB) | 2549 MB (2521 MB-3039 MB) |
| MCP processes | 40 (40-40) | 4 (4-4) |
| MCP memory | 2323 MB (2295 MB-2366 MB) | 233 MB (232 MB-236 MB) |
| sync_gate daemon memory | - | 12 MB (12 MB-13 MB) |
| Total time | 1m16s (1m15s-1m18s) | 1m50s (1m35s-2m05s) |
| Cost per command | 13 ms (12 ms-13 ms) | 132 ms (129 ms-132 ms) |
| Complete phases | 3 of 3 | 3 of 3 |
<!-- /bench -->

Windows 11, 16 GB de RAM, 8 núcleos (16 processadores lógicos), Docker Engine 27.5.1 via API do Docker. As seis fases usaram o mesmo espelho APT local, assinado e somente leitura, e uma configuração simulada de localhost para o segundo build de Next.js. O Docker instalou os pacotes sem rede em cada fase, com `--no-cache`. Os tempos não incluem os downloads prévios do APT. O BuildKit pôde reutilizar blobs do contexto. Havia outras sessões de agentes abertas e o daemon instalado estava ativo, sem pausa. A verificação de interferência passou (`contaminated: false`); a imagem base era a mesma da rodada anterior. A memória do daemon é a da instância isolada do benchmark, não a da instalação. O teste não inicia agentes, mas a RAM das sessões já abertas faz parte da medição do sistema. MB = MiB (2^20 bytes).

</details>

<!-- s:limits -->
## Limites

- No Windows, as contas do grupo do sandbox do Codex podem ler os arquivos dos comandos pendentes. Eles permanecem no disco até a execução ou por até 25 horas. Arquivos de convidados em modo `elevated` que não entram na fila e marcadores órfãos ficam sem prazo de retenção. Não passe segredos pela linha de comando. Mais em [SECURITY.md](SECURITY.md).
- A chave de custo (programa, até duas palavras curtas e nome da pasta) aparece em `sync_gate status` e chega ao provedor do modelo pelo contexto do agente.
- No Windows, os atalhos não substituem programas que só existem como `.ps1` ao executar `sync_gate shims install`. Se um desses programas surgir depois da instalação, o atalho retorna o código 127 e orienta a reinstalar os atalhos.
- O benchmark mede as tarefas, sem incluir os processos dos agentes.
- O daemon consulta o GitHub semanalmente e informa novas versões em `status`. Para desativar, use `update_check_days = 0` ([detalhes](docs/install.md#update)).

<!-- s:docs -->
## Documentação

- [Guia de instalação](docs/install.md)
- [Plugin do agente](plugin/README.md)
- [Sandbox do Codex](docs/sandbox.md)
- [PostgreSQL compartilhado](docs/postgres.md)
- [Benchmark](docs/benchmark.md)
- [Política de segurança](SECURITY.md)

<!-- s:contributing -->
## Como contribuir

Relate bugs e sugira melhorias nas [issues](https://github.com/sync-labs-team/sync_gate/issues), depois de conferir as que já existem. Antes de abrir um pull request, descreva a mudança em uma issue, inclua um teste que falhe sem a correção e garanta que `cargo xtask ci` passe. No Windows, use `cargo xtask ci` para rodar os testes: ele guarda os dados em pastas que outras contas não podem modificar. Agentes de programação devem ler o [AGENTS.md](AGENTS.md).

<!-- s:license -->
## Licença

MIT ou Apache-2.0, à sua escolha: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
