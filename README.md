<div align="center">

<img src="docs/assets/logo.svg" alt="sync_gate logo" width="88" />

# sync_gate

English | [Português](README.pt-BR.md) | [Español](README.es.md)

**sync_gate queues memory-intensive commands from coding agents to keep RAM usage under control.**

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

Coding agents launch `cargo build`, `npm test` and `docker build` independently, and every session starts its own copy of each MCP server. In the benchmark below, four agents’ workloads and 10 MCP sessions pushed RAM usage to 98% on a 16 GB machine and grew the paging file by 4957 MB.

A small daemon queues memory-intensive commands until their estimated peak fits the memory budget. Adopted MCP servers are shared across sessions. On the same machine with the same workload, peak RAM fell to 90%, paging file growth to 2549 MB and MCP processes from 40 to 4 (233 MB instead of 2323 MB). The trade-off: the run took 1m50s instead of 1m16s, and a trivial command spent 132 ms rather than 13 ms requesting a slot (median of 20 runs with an idle daemon; [details](docs/benchmark.md)).

<!-- s:highlights -->
## Highlights

<table>
<tr>
<td width="50%" valign="top">

### A memory-aware queue

Builds, tests, installs and `docker build` queue up until there’s enough memory. Lightweight commands run immediately unless invoked through `sync_gate run`.

[How it works →](#how-it-works)

</td>
<td width="50%" valign="top">

### Exit code 75 instead of an indefinite wait

If a command is still queued after `max_wait_secs` (90 s by default), it exits with code 75 without running. Normally it prints `queued: ticket N`; `sync_gate wait N` runs it using the current shell’s environment, not the original one. In the `mxc` and `unelevated` sandbox modes, tickets cannot be resumed. The message is `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`. Rerun the command ([sandbox](docs/sandbox.md)).

[Docs →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### MCP sharing across sessions

By default, sessions share up to 3 instances of each adopted MCP server per sharing key, rather than starting one per session. The limit is configurable.

[Docs →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### A PostgreSQL database per command

Each command in a configured project can get its own PostgreSQL database, which is dropped when the command finishes. The daemon runs a separate server using your PostgreSQL binaries.

[Docs →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Codex sandbox: opt-in access

On Windows, the Codex sandbox uses your queue only if you authorize its account in `guests`.

[Docs →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### No administrator rights required

The installer writes only to your own folders, verifies the distributed files against `SHA256SUMS` and tries to restore the previous installation if it fails.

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

No administrator rights required. The installer writes only to your own folders. Update, uninstall and recovery: [docs/install.md](docs/install.md).

There is no prebuilt macOS binary. The same script builds sync_gate from source with `cargo` (requires Rust); macOS is not yet tested.

<!-- s:quickstart -->
## Quickstart

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lists your MCP servers. Choose a server by name (`sync_gate mcp adopt <name>`). Adoption is opt-in. Codex: [agent plugin](docs/install.md#agent-plugin).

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

The installer places shortcuts for memory-intensive programs (`cargo`, `npm`, `pnpm`, `docker`, `pytest` and others) at the front of your `PATH`. The daemon grants a slot when a command’s estimated peak fits within the memory budget. It starts with a default estimate and refines it using the cost key (program, first words and folder name). A ticket that has waited too long gets priority when memory frees up to prevent large builds from waiting indefinitely. This can exceed the budget: queuing reduces memory pressure but cannot guarantee a hard RAM limit. Use `sync_gate run -- <command>` where shortcuts are unavailable.

<!-- s:agents -->
## Agents

<a href="https://docs.anthropic.com/en/docs/claude-code"><img src="https://img.shields.io/badge/Claude%20Code-plugin-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Claude Code" /></a>
<a href="https://github.com/openai/codex"><img src="https://img.shields.io/badge/Codex-plugin-111111?style=for-the-badge" alt="Codex" /></a>
<img src="https://img.shields.io/badge/any%20agent-shortcuts%20on%20PATH-555555?style=for-the-badge&logo=gnubash&logoColor=white" alt="Any agent: shortcuts on the PATH" />

| Agent | Integration |
|---|---|
| Claude Code | plugin with a session hook, a skill and the MCP server |
| Codex | plugin with context at `SessionStart`, a skill and the MCP server |
| Others | shortcuts on the `PATH`, `sync_gate run -- <command>`, `sync_gate mcp serve` |

<!-- s:benchmark -->
## Benchmark

![Memory with and without sync_gate](docs/benchmark.svg)

The benchmark compares the same workloads on one machine, with and without sync_gate. It measures memory-intensive commands from 4 agents and 10 MCP sessions, not the agent processes themselves. To reproduce it: [docs/benchmark.md](docs/benchmark.md).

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

- On Windows, accounts in Codex’s sandbox group can read pending-command files. A pending command stays on disk until it runs, or for up to 25 hours. Files from `elevated` guests that never join the queue and orphan markers have no time limit for retention. Do not put a secret on a command line. More in [SECURITY.md](SECURITY.md).
- The cost key (program, up to two short words, folder name) appears in `sync_gate status` and reaches the model provider through the agent’s context.
- On Windows, shortcuts do not shadow programs that exist only as `.ps1` files at the time of `sync_gate shims install`. If one appears later, the shortcut exits 127 with instructions until you reinstall the shortcuts.
- The benchmark measures workloads, not the agent processes themselves.
- The daemon checks GitHub for updates weekly and reports new releases in `status`. To disable checks, set `update_check_days = 0` ([details](docs/install.md#update)).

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

Report bugs and suggest improvements through [issues](https://github.com/sync-labs-team/sync_gate/issues); search the existing ones first. Before opening a pull request, describe your proposed change in an issue, add a test that fails without the change, and keep `cargo xtask ci` green. On Windows, run the tests through `cargo xtask ci`: it stores test data where other accounts cannot modify it. Coding agents working here: read [AGENTS.md](AGENTS.md).

<!-- s:license -->
## License

MIT or Apache-2.0, your choice: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
