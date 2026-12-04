<div align="center">

<img src="docs/assets/logo.svg" alt="Logo do sync_gate" width="88" />

# sync_gate

[English](README.md) | Português | [Español](README.es.md)

**O porteiro da sua máquina.** Os comandos pesados de vários agentes de código esperam a vez, para aliviar a pressão sobre a memória.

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

<img src="docs/assets/demo.svg" alt="Dois agentes dividem uma máquina: o agente 1 roda cargo build e é admitido; o agente 2 roda cargo test, espera na fila e sai com 75 e um ticket; sync_gate status mostra um rodando e um na fila; quando o build termina, sync_gate wait roda os testes" width="880" />

</div>

<!-- s:why -->
## Por que usar

Agentes de código disparam `cargo build`, `npm test` e `docker build` quando bem entendem, e cada sessão sobe a própria cópia de cada servidor MCP. No benchmark abaixo, os comandos pesados de quatro agentes e 10 sessões MCP levaram uma máquina de 16 GB a 98% de RAM e fizeram o arquivo de paginação crescer 4957 MB.

O sync_gate põe um daemon pequeno na frente desses comandos. Um comando pesado roda quando o pico esperado cabe no orçamento de memória e, se não couber, espera a vez. Um servidor MCP que você adota passa a ser compartilhado por todas as sessões. Mesmo trabalho, mesma máquina: pico de RAM de 90%, crescimento da paginação de 2549 MB e 4 processos MCP em vez de 40 (233 MB em vez de 2323 MB). O custo: a rodada inteira levou 1m50s em vez de 1m16s e, no teste de comando trivial do benchmark, cada comando gastou 132 ms em vez de 13 ms para pedir a vaga (mediana de 20 execuções, daemon ocioso; [detalhes](docs/benchmark.md)).

<!-- s:highlights -->
## Destaques

<table>
<tr>
<td width="50%" valign="top">

### Fila pela memória

Builds, testes, instalações e `docker build` esperam na fila até o orçamento de memória permitir. Comando leve nunca espera, exceto atrás de `sync_gate run`.

[Como funciona →](#como-funciona)

</td>
<td width="50%" valign="top">

### Código 75 em vez de agente travado

Um comando que continua na fila depois de `max_wait_secs` (90 s por padrão) sai com 75, sem ter rodado nada. Normalmente imprime `queued: ticket N`, e `sync_gate wait N` o executa com o ambiente do shell que o chama, não o original. Nos modos de sandbox `mxc` e `unelevated` não há ticket para retomar: imprime `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`, e você roda o comando de novo ([sandbox](docs/sandbox.md)).

[Documentação →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Um servidor MCP para todas as sessões

Um servidor MCP compartilhado que você adotou roda até 3 instâncias por chave de compartilhamento, por padrão (configurável), para todas as suas sessões, não uma por sessão.

[Documentação →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### Um banco PostgreSQL por comando

Cada comando de um projeto declarado pode ter o próprio banco, apagado quando o comando termina, num servidor que o daemon roda com os seus binários do PostgreSQL.

[Documentação →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Sandbox do Codex, se você deixar

No Windows, o sandbox do Codex só usa a sua fila se você o listar em `guests`.

[Documentação →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Instalador sem administrador

Só escreve nas suas pastas, confere os arquivos distribuídos no `SHA256SUMS` e, se uma rodada falhar, tenta restaurar a instalação anterior.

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

Sem direitos de administrador. Só escreve nas suas pastas. Atualizar, desinstalar e recuperar: [docs/install.md](docs/install.md).

A versão publicada não tem binário para macOS: no macOS o mesmo script compila o sync_gate a partir do código com `cargo` (precisa do Rust), e o sync_gate ainda não foi testado no macOS.

<!-- s:quickstart -->
## Início rápido

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lista os seus servidores MCP. Adotar é pelo nome (`sync_gate mcp adopt <nome>`); nada é adotado automaticamente. Codex: [plugin do agente](docs/install.md#agent-plugin).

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

O instalador põe atalhos para os programas pesados (`cargo`, `npm`, `pnpm`, `docker`, `pytest` e outros) no começo do seu `PATH`. Um comando pesado vai para o daemon, que o admite quando o pico esperado cabe no orçamento de admissão. A estimativa começa num valor inicial e é refinada pelo histórico da chave de custo do comando (programa, primeiras palavras e nome da pasta). Um ticket que esperou demais fica com a próxima memória que liberar, para um build grande não ficar esperando para sempre; isso pode passar do orçamento, então a fila reduz a pressão sobre a memória, sem garantia absoluta. Onde os atalhos não chegam, `sync_gate run -- <comando>` faz o mesmo.

<!-- s:agents -->
## Agentes

<a href="https://docs.anthropic.com/en/docs/claude-code"><img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude Code" /></a>
<a href="https://github.com/openai/codex"><img src="https://img.shields.io/badge/Codex-plugin-111111?style=for-the-badge" alt="Codex" /></a>
<img src="https://img.shields.io/badge/any%20agent-shortcuts%20on%20PATH-555555?style=for-the-badge&logo=gnubash&logoColor=white" alt="Qualquer agente: atalhos no PATH" />

| Agente | O que recebe |
|---|---|
| Claude Code | plugin com gancho de sessão, uma skill e o servidor MCP |
| Codex | plugin com contexto no `SessionStart`, uma skill e o servidor MCP |
| Outros | atalhos no `PATH`, `sync_gate run -- <comando>`, `sync_gate mcp serve` |

<!-- s:benchmark -->
## Benchmark

![Memória com e sem o sync_gate](docs/benchmark.svg)

O mesmo trabalho pesado duas vezes na mesma máquina, sem e com o sync_gate. É um proxy: os comandos pesados de 4 agentes e 10 sessões MCP, sem os agentes em si. Para rodar na sua máquina: [docs/benchmark.md](docs/benchmark.md).

<details>
<summary>Tabela completa e máquina do teste</summary>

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

Windows 11, 16 GB de RAM, 8 núcleos (16 processadores lógicos), Docker Engine 27.5.1 via API do Docker. As seis fases usaram o mesmo espelho APT local, assinado e somente leitura, e a mesma configuração sintética de localhost para o segundo build de Next.js. O Docker executou o APT sem rede e instalou os pacotes em cada fase com `--no-cache`. Os tempos excluem os downloads prévios do APT pela Internet. O BuildKit pôde reutilizar blobs do contexto. A medição foi feita com outras sessões de agente abertas e o daemon do sync_gate ativo (sem pausa), com a guarda de contaminação ligada (`contaminated: false`), na mesma imagem base da rodada anterior. A memória do daemon é a do daemon isolado do próprio benchmark, não a do instalado na máquina. O benchmark não lança processos de agente; a memória das outras sessões abertas não foi isolada das medições de RAM do sistema. MB aqui = MiB (2^20 bytes).

</details>

<!-- s:limits -->
## Limites

- No Windows, os arquivos dos comandos pendentes podem ser lidos pelas contas do grupo do sandbox do Codex. Um comando pendente fica no disco até rodar, ou por até 25 horas. Um convidado em modo `elevated` que não enfileira fica sem prazo, e um marcador órfão também. Não ponha segredo na linha de comando. Mais em [SECURITY.md](SECURITY.md).
- A chave de custo (programa, até duas palavras curtas, nome da pasta) aparece em `sync_gate status`; por isso entra no contexto do agente e chega ao provedor do modelo do agente.
- No Windows, o atalho não esconde um programa que existe só como `.ps1` na hora do `sync_gate shims install`. Se um aparecer depois, ele sai com 127 e uma instrução até a próxima instalação.
- O benchmark é um proxy: os processos dos agentes não entram.
- Toda semana o daemon busca no GitHub uma versão nova; `status` a mostra. Desligue com `update_check_days = 0` ([detalhes](docs/install.md#update)).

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

Bugs e ideias são bem-vindos como [issues](https://github.com/sync-labs-team/sync_gate/issues); procure nas existentes antes. Para uma mudança, descreva-a numa issue antes do pull request, inclua um teste que falha sem a mudança e mantenha o `cargo xtask ci` verde. No Windows, rode os testes pelo `cargo xtask ci`: ele guarda as pastas de dados deles onde outras contas não podem alterar. Agentes de código trabalhando aqui: leiam o [AGENTS.md](AGENTS.md).

<!-- s:license -->
## Licença

MIT ou Apache-2.0, à sua escolha: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
