<div align="center">

<img src="docs/assets/logo.svg" alt="Logo do sync_gate" width="88" />

# sync_gate

[English](README.md) | Português | [Español](README.es.md)

**Controle do uso de memória para agentes de programação.** O sync_gate organiza os comandos pesados de vários agentes em uma fila para reduzir a pressão sobre a RAM.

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

<img src="docs/assets/demo.svg" alt="Dois agentes dividem uma máquina: o agente 1 roda cargo build e tem a execução liberada; o agente 2 roda cargo test, espera na fila e retorna o código 75 e um ticket; sync_gate status mostra um rodando e um na fila; quando o build termina, sync_gate wait roda os testes" width="880" />

</div>

<!-- s:why -->
## Por que usar

Agentes de programação podem executar `cargo build`, `npm test` e `docker build` ao mesmo tempo, e cada sessão inicia uma cópia de cada servidor MCP. No benchmark abaixo, uma carga de trabalho equivalente aos comandos pesados de quatro agentes e 10 sessões MCP consumiu até 98% da RAM de uma máquina de 16 GB. O arquivo de paginação cresceu 4957 MB.

O sync_gate usa um daemon leve para controlar a execução desses comandos. Se o pico de memória estimado couber no orçamento, o comando roda; caso contrário, entra na fila. Ao adotar um servidor MCP, você passa a compartilhá-lo entre todas as sessões. Nas mesmas condições do benchmark, o pico de uso da RAM caiu para 90%, o arquivo de paginação cresceu 2549 MB e o número de processos MCP caiu de 40 para 4, e o consumo de memória desses processos passou de 2323 MB para 233 MB. A fila aumentou o tempo total de 1m16s para 1m50s. No teste com um comando trivial, o custo para solicitar uma vaga passou de 13 ms para 132 ms por comando (mediana de 20 execuções, com o daemon ocioso; [detalhes](docs/benchmark.md)).

<!-- s:highlights -->
## Destaques

<table>
<tr>
<td width="50%" valign="top">

### Fila de comandos por uso de memória

Builds, testes, instalações e `docker build` entram na fila até haver memória suficiente. Comandos leves rodam na hora, a menos que você use `sync_gate run`.

[Como funciona →](#como-funciona)

</td>
<td width="50%" valign="top">

### Código 75 quando a espera excede o limite

Se um comando continuar na fila após `max_wait_secs` (90 s por padrão), termina com o código de saída 75, sem executar nada. Normalmente, a mensagem é `queued: ticket N`. O `sync_gate wait N` retoma a espera e executa o comando com o ambiente do shell atual, não com o ambiente original. Nos modos de sandbox `mxc` e `unelevated`, não é possível usar um ticket para retomar a espera: a mensagem é `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`, e é preciso executar o comando novamente ([sandbox](docs/sandbox.md)).

[Documentação →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Um servidor MCP para todas as sessões

Ao adotar um servidor MCP, todas as sessões passam a compartilhar até 3 instâncias por chave de compartilhamento, em vez de iniciar uma instância por sessão. Esse limite padrão é configurável.

[Documentação →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### Um banco PostgreSQL por comando

Cada comando de um projeto configurado pode ter seu próprio banco, excluído ao fim da execução. O daemon mantém o servidor usando os binários do PostgreSQL instalados na sua máquina.

[Documentação →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Acesso do sandbox do Codex à fila

No Windows, o sandbox do Codex só acessa sua fila se você o incluir em `guests`.

[Documentação →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Instalação sem privilégios de administrador

O instalador grava apenas nas suas pastas, verifica a integridade dos arquivos distribuídos com base no `SHA256SUMS` e tenta restaurar a instalação anterior em caso de falha.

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

Não exige acesso de administrador e grava apenas nas suas pastas. Para atualizar, desinstalar ou recuperar a instalação, consulte [docs/install.md](docs/install.md).

A versão publicada não tem binário pré-compilado para macOS. Nesse sistema, o mesmo script compila o sync_gate com `cargo`, desde que o Rust esteja instalado. O sync_gate ainda não foi testado no macOS.

<!-- s:quickstart -->
## Início rápido

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lista seus servidores MCP. Escolha o servidor pelo nome: `sync_gate mcp adopt <nome>`. Nada é adotado automaticamente. Para o Codex, consulte o [plugin do agente](docs/install.md#agent-plugin).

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

O instalador cria atalhos no início do `PATH` para os programas pesados (`cargo`, `npm`, `pnpm`, `docker`, `pytest` e outros). O daemon libera a execução de um comando pesado quando o pico estimado cabe no orçamento de admissão. A estimativa parte de um valor inicial e é ajustada conforme o histórico da chave de custo do comando (programa, primeiras palavras e nome da pasta). Para evitar que um build grande espere indefinidamente, um ticket que aguarda há muito tempo tem prioridade assim que a memória é liberada. Nesses casos, o orçamento pode ser ultrapassado. A fila reduz a pressão sobre a memória, mas não garante que o orçamento seja respeitado em todos os casos. Quando os atalhos não estão disponíveis, use `sync_gate run -- <comando>`.

<!-- s:agents -->
## Agentes

<a href="https://docs.anthropic.com/en/docs/claude-code"><img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude Code" /></a>
<a href="https://github.com/openai/codex"><img src="https://img.shields.io/badge/Codex-plugin-111111?style=for-the-badge" alt="Codex" /></a>
<img src="https://img.shields.io/badge/any%20agent-shortcuts%20on%20PATH-555555?style=for-the-badge&logo=gnubash&logoColor=white" alt="Qualquer agente: atalhos no PATH" />

| Agente | Recursos disponíveis |
|---|---|
| Claude Code | plugin com hook de sessão, uma skill e o servidor MCP |
| Codex | plugin com contexto no `SessionStart`, uma skill e o servidor MCP |
| Outros | atalhos no `PATH`, `sync_gate run -- <comando>`, `sync_gate mcp serve` |

<!-- s:benchmark -->
## Benchmark

![Memória com e sem o sync_gate](docs/benchmark.svg)

O teste reproduz os comandos pesados de 4 agentes e 10 sessões MCP na mesma máquina, com e sem o sync_gate. O benchmark mede as tarefas, sem incluir os processos dos agentes. Para reproduzir o teste na sua máquina, veja [docs/benchmark.md](docs/benchmark.md).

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

Máquina de teste: Windows 11, 16 GB de RAM, 8 núcleos (16 processadores lógicos) e Docker Engine 27.5.1 via API do Docker. As seis fases usaram o mesmo espelho APT local, assinado e disponível apenas para leitura, e a mesma configuração sintética de localhost para o segundo build de Next.js. O Docker executou o APT sem acesso à rede e instalou os pacotes em cada fase com `--no-cache`. Os tempos não incluem os downloads anteriores do APT pela Internet. O BuildKit pôde reutilizar blobs do contexto. As medições foram feitas com outras sessões de agentes abertas, com o daemon do sync_gate ativo (sem pausa) e com a proteção contra contaminação ativada (`contaminated: false`), na mesma imagem base da rodada anterior. O consumo de memória do daemon corresponde à instância isolada do próprio benchmark, não à instalação da máquina. O benchmark não inicia processos de agentes; a memória das outras sessões abertas não foi isolada nas medições de RAM do sistema. Nesta tabela, MB = MiB (2^20 bytes).

</details>

<!-- s:limits -->
## Limites

- No Windows, as contas do grupo do sandbox do Codex podem ler os arquivos dos comandos pendentes. Esses arquivos permanecem no disco até a execução ou por até 25 horas. Arquivos de convidados em modo `elevated` que não entram na fila e marcadores órfãos ficam armazenados sem prazo definido. Não passe segredos pela linha de comando. Mais em [SECURITY.md](SECURITY.md).
- A chave de custo (programa, até duas palavras curtas e nome da pasta) aparece em `sync_gate status` e chega ao provedor do modelo pelo contexto do agente.
- No Windows, os atalhos não substituem programas que só existem como `.ps1` ao executar `sync_gate shims install`. Se um programa desse tipo aparecer depois, o atalho retorna o código 127 e orienta a reinstalação. Isso ocorre até a próxima instalação dos atalhos.
- O benchmark mede as tarefas, sem incluir os processos dos agentes.
- Uma vez por semana, o daemon procura novas versões no GitHub. A versão encontrada aparece em `status`. Para desativar a consulta, use `update_check_days = 0` ([detalhes](docs/install.md#update)).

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

Para relatar um bug ou sugerir uma melhoria, consulte as [issues](https://github.com/sync-labs-team/sync_gate/issues) existentes antes de abrir outra. Descreva a mudança em uma issue antes de enviar o pull request. Inclua um teste que falhe sem essa mudança e confirme que o `cargo xtask ci` termina sem erros. No Windows, execute os testes pelo `cargo xtask ci`, que mantém os diretórios de dados dos testes em locais onde outras contas não podem alterá-los. Agentes de programação que trabalham neste repositório devem ler o [AGENTS.md](AGENTS.md).

<!-- s:license -->
## Licença

MIT ou Apache-2.0, à sua escolha: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
