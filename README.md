<div align="center">

<img src="docs/assets/logo.svg" alt="sync_gate logo" width="88" />

# sync_gate

English | [Português](README.pt-BR.md) | [Español](README.es.md)

**The gatekeeper of your machine.** Heavy commands of several coding agents wait their turn, to ease the pressure on memory.

<a href="https://github.com/sync-labs-team/sync_gate/releases/latest"><img src="https://img.shields.io/github/v/release/sync-labs-team/sync_gate?style=flat&color=E84524&label=release" alt="Latest release" /></a>
<a href="https://github.com/sync-labs-team/sync_gate/releases"><img src="https://img.shields.io/github/downloads/sync-labs-team/sync_gate/total?style=flat&color=111111" alt="Total downloads" /></a>
<a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat" alt="License: MIT OR Apache-2.0" /></a>
<img src="https://img.shields.io/badge/platforms-Windows%20x64%20%7C%20Linux%20x64%2C%20arm64-4493F8?style=flat" alt="Platforms: Windows x64, Linux x64 and arm64" />
<br />
<img src="https://img.shields.io/badge/made%20with-Rust%201.95%2B-000000?style=flat&logo=rust&logoColor=white" alt="Made with Rust 1.95 or later" />
<img src="https://img.shields.io/badge/MCP-shared%20hub-111111?style=flat&logo=modelcontextprotocol&logoColor=white" alt="MCP: shared hub" />
<img src="https://img.shields.io/badge/PostgreSQL-per%20command-4169E1?style=flat&logo=postgresql&logoColor=white" alt="PostgreSQL: one database per command" />
<img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=flat&logo=claude&logoColor=white" alt="Claude Code plugin" />
<img src="https://img.shields.io/badge/Codex-plugin-111111?style=flat" alt="Codex plugin" />

**[Install](#install) · [Quickstart](#quickstart) · [Docs](#documentation) · [Website](https://gate.synclabs.team)**

<img src="docs/assets/demo.svg" alt="Two agents share one machine: agent 1 runs cargo build and is admitted; agent 2 runs cargo test, waits in the queue and exits 75 with a ticket; sync_gate status shows one running and one queued; when the build ends, sync_gate wait runs the tests" width="880" />

</div>

<!-- s:why -->
## Why

Coding agents start `cargo build`, `npm test` and `docker build` whenever they decide to, and every session starts its own copy of each MCP server. In the benchmark below, the heavy commands of four agents and 10 MCP sessions took a 16 GB machine to 98% RAM and grew the paging file by 4957 MB.

sync_gate puts one small daemon in front of those commands. A heavy command runs when its expected peak fits in the memory budget and waits its turn otherwise. An MCP server you adopt is shared by all sessions. Same work, same machine: peak RAM 90%, paging file growth 2549 MB, and 4 MCP processes instead of 40 (233 MB instead of 2323 MB). The price: the whole run took 1m50s instead of 1m16s and, in the benchmark's trivial-command test, each command spent 132 ms instead of 13 ms asking for a slot (median of 20 runs, idle daemon; [details](docs/benchmark.md)).

<!-- s:highlights -->
## Highlights

<table>
<tr>
<td width="50%" valign="top">

### Queue sized by memory

Builds, tests, installs and `docker build` queue until the memory budget allows. Light commands never wait, except behind `sync_gate run`.

[How it works →](#how-it-works)

</td>
<td width="50%" valign="top">

### Exit 75, not a frozen agent

A command still queued after `max_wait_secs` (90 s by default) exits 75 and nothing ran. Normally it prints `queued: ticket N`, and `sync_gate wait N` runs it with your shell's environment, not the queuing one's. In the `mxc` and `unelevated` sandbox modes there is no ticket to resume: it prints `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`, and you run the command again ([sandbox](docs/sandbox.md)).

[Docs →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### One MCP server for every session

A shared MCP server you adopted runs up to 3 instances per sharing key by default (configurable), for all your sessions, not one per session.

[Docs →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### A PostgreSQL database per command

Each command of a declared project can get its own database, dropped when the command ends, on a server the daemon runs with your PostgreSQL binaries.

[Docs →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Codex sandbox, when you allow it

On Windows, Codex's sandbox uses your queue only if you list it in `guests`.

[Docs →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Installer without administrator rights

It writes only to your folders, checks the distributed files against `SHA256SUMS`, and tries to restore the previous install if a run fails.

[Docs →](docs/install.md#recover)

</td>
</tr>
</table>

<!-- s:install -->
## Install

Windows x64 (PowerShell):

```powershell
irm https://gate.synclabs.team/install.ps1 | iex
```

Linux x64 and arm64:

```sh
curl -fsSL https://gate.synclabs.team/install.sh | sh
```

No administrator rights. It only writes to your folders. Update, uninstall and recovery: [docs/install.md](docs/install.md).

The release has no macOS binary: on macOS the same script builds sync_gate from source with `cargo` (Rust required), and sync_gate is not tested on macOS yet.

<!-- s:quickstart -->
## Quickstart

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lists your MCP servers. Adopting is by name (`sync_gate mcp adopt <name>`); nothing is adopted automatically. Codex: [agent plugin](docs/install.md#agent-plugin).

<!-- s:how -->
## How it works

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

The installer puts shortcuts for heavy programs (`cargo`, `npm`, `pnpm`, `docker`, `pytest` and others) at the front of your `PATH`. A heavy command goes to the daemon, which admits it when its expected peak fits in the admission budget. The estimate starts from an initial value and is refined by the history of the command's cost key (program, first words and folder name). A ticket that has waited too long gets the next free memory, so a big build does not wait forever; that can exceed the budget, so the queue lowers memory pressure without an absolute guarantee. Where the shortcuts do not reach, `sync_gate run -- <command>` does the same.

<!-- s:agents -->
## Agents

<a href="https://docs.anthropic.com/en/docs/claude-code"><img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude Code" /></a>
<a href="https://github.com/openai/codex"><img src="https://img.shields.io/badge/Codex-plugin-111111?style=for-the-badge" alt="Codex" /></a>
<img src="https://img.shields.io/badge/any%20agent-shortcuts%20on%20PATH-555555?style=for-the-badge&logo=gnubash&logoColor=white" alt="Any agent: shortcuts on the PATH" />

| Agent | What it gets |
|---|---|
| Claude Code | plugin with a session hook, a skill and the MCP server |
| Codex | plugin with context at `SessionStart`, a skill and the MCP server |
| Others | shortcuts on the `PATH`, `sync_gate run -- <command>`, `sync_gate mcp serve` |

<!-- s:benchmark -->
## Benchmark

![Memory with and without sync_gate](docs/benchmark.svg)

The same heavy work twice on one machine, without and with sync_gate. It is a proxy: the heavy commands of 4 agents and 10 MCP sessions, without the agents themselves. To run it on your machine: [docs/benchmark.md](docs/benchmark.md).

<details>
<summary>Full table and test machine</summary>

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

Windows 11, 16 GB RAM, 8 cores (16 logical CPUs), Docker Engine 27.5.1 via the Docker API. All six phases used the same signed, read-only local APT mirror and the same synthetic localhost configuration for the second Next.js build. Docker ran APT offline and installed packages in every phase with `--no-cache`. The timings exclude the earlier Internet downloads for APT. BuildKit could reuse context blobs. Other agent sessions open; their RAM was not excluded. No agents launched. Installed daemon active; guard clean. Daemon memory refers to the isolated benchmark daemon. MB = MiB.

</details>

<!-- s:limits -->
## Limits

- On Windows, the files of pending commands can be read by the accounts of Codex's sandbox group. A pending command stays on disk until it runs, or for up to 25 hours. An `elevated` guest that does not enqueue, and an orphan marker, have no time limit. Do not put a secret on a command line. More in [SECURITY.md](SECURITY.md).
- The cost key (program, up to two short words, folder name) appears in `sync_gate status`, so it enters the agent's context and reaches the provider of the agent's model.
- On Windows, the shortcut does not hide a program that exists only as a `.ps1` when you run `sync_gate shims install`. If one appears later, it exits 127 with an instruction until the next install.
- The benchmark is a proxy: agent processes are not included.
- Weekly, the daemon checks GitHub for a newer release; `status` shows it. Off: `update_check_days = 0` ([details](docs/install.md#update)).

<!-- s:docs -->
## Documentation

- [Install guide](docs/install.md)
- [Agent plugin](plugin/README.md)
- [Codex sandbox](docs/sandbox.md)
- [Shared PostgreSQL](docs/postgres.md)
- [Benchmark](docs/benchmark.md)
- [Security policy](SECURITY.md)

<!-- s:contributing -->
## Contributing

Bugs and ideas are welcome as [issues](https://github.com/sync-labs-team/sync_gate/issues); search the existing ones first. For a change, describe it in an issue before the pull request, add a test that fails without the change, and keep `cargo xtask ci` green. On Windows, run the tests through `cargo xtask ci`: it keeps their data folders where other accounts cannot change them. Coding agents working here: read [AGENTS.md](AGENTS.md).

<!-- s:license -->
## License

MIT or Apache-2.0, at your option: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
