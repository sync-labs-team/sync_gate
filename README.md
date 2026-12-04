<div align="center">

<img src="docs/assets/logo.svg" alt="sync_gate logo" width="88" />

# sync_gate

English | [Português](README.pt-BR.md) | [Español](README.es.md)

**Keep RAM usage under control.** sync_gate queues memory-intensive commands from multiple coding agents.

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

Coding agents launch commands such as `cargo build`, `npm test` and `docker build` independently, and each session starts its own copy of every MCP server. In the benchmark below, memory-intensive commands from four agents and 10 MCP sessions pushed a 16 GB machine to 98% RAM usage and increased the paging file by 4957 MB.

sync_gate coordinates those commands through a small daemon. Memory-intensive commands wait until their estimated peak usage fits within the memory budget. All sessions share the MCP servers you adopt. With the same workload and machine, peak RAM usage fell to 90%, paging file growth fell to 2549 MB, and the MCP process count dropped from 40 to 4 (2323 MB to 233 MB of MCP memory). The trade-off: total runtime rose from 1m16s to 1m50s, and requesting a slot for a trivial command took 132 ms instead of 13 ms (median of 20 runs with an idle daemon; [details](docs/benchmark.md)).

<!-- s:highlights -->
## Highlights

<table>
<tr>
<td width="50%" valign="top">

### Memory-aware queuing

Builds, tests, installs and `docker build` queue until the memory budget allows them to run. Lightweight commands run immediately unless invoked through `sync_gate run`.

[How it works →](#how-it-works)

</td>
<td width="50%" valign="top">

### Exit code 75 instead of a stalled agent

If a command is still queued after `max_wait_secs` (90 s by default), it exits with code 75 without running. It normally prints `queued: ticket N`; `sync_gate wait N` runs it using your current shell environment rather than the original one. In the `mxc` and `unelevated` sandbox modes, there is no ticket to resume. Instead, you see `still queued; this sandbox cannot resume a ticket later, so it was given back: run the command again`, and you must rerun the command ([sandbox](docs/sandbox.md)).

[Docs →](plugin/skills/sync_gate/SKILL.md#exit-codes)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Shared MCP servers across sessions

By default, all sessions share up to 3 instances of each adopted MCP server per sharing key, rather than starting one per session. This limit is configurable.

[Docs →](docs/install.md#shared-mcp-servers)

</td>
<td width="50%" valign="top">

### A PostgreSQL database per command

Each command in a configured project can get its own database, which is dropped when the command finishes. The daemon runs the server using your PostgreSQL binaries.

[Docs →](docs/postgres.md)

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Opt-in access for the Codex sandbox

On Windows, the Codex sandbox can access your queue only if you list it in `guests`.

[Docs →](docs/sandbox.md)

</td>
<td width="50%" valign="top">

### Installation without administrator rights

The installer writes only to your own folders, verifies the distributed files against `SHA256SUMS`, and attempts to restore the previous installation if the install fails.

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

No administrator rights required. The installer writes only to your own folders. For updates, uninstallation and recovery, see [docs/install.md](docs/install.md).

There is no prebuilt macOS binary. On macOS, the same script builds sync_gate from source with `cargo` (Rust required). sync_gate has not yet been tested on macOS.

<!-- s:quickstart -->
## Quickstart

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
sync_gate mcp adopt
```

`sync_gate mcp adopt` lists your MCP servers. Adoption is opt-in: choose a server by name (`sync_gate mcp adopt <name>`). For Codex, see the [agent plugin](docs/install.md#agent-plugin).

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

The installer places shortcuts for memory-intensive programs (`cargo`, `npm`, `pnpm`, `docker`, `pytest` and others) at the front of your `PATH`. The daemon admits a heavy command when its estimated peak memory usage fits within the admission budget. It refines the initial estimate using historical data for the command's cost key (program, first words and folder name). To prevent indefinite waits for large builds, overdue tickets are admitted when memory next becomes available, even if this exceeds the budget. Queuing reduces memory pressure but cannot guarantee a memory limit. For commands not covered by shortcuts, use `sync_gate run -- <command>`.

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

The benchmark runs the same workload twice on one machine, with and without sync_gate. It measures memory-intensive commands from 4 agents and 10 MCP sessions, excluding the agent processes themselves. To reproduce the benchmark, see [docs/benchmark.md](docs/benchmark.md).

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

Windows 11, 16 GB RAM, 8 cores (16 logical CPUs), Docker Engine 27.5.1 via the Docker API. All six phases used the same signed, read-only local APT mirror and the same synthetic localhost configuration for the second Next.js build. Docker ran APT offline and installed packages in every phase with `--no-cache`. The timings exclude the earlier Internet downloads for APT. BuildKit could reuse context blobs. Other agent sessions were open; their RAM usage was included. No agents were launched. The installed daemon was active, and the contamination guard reported no contamination. Daemon memory refers to the isolated benchmark daemon. MB = MiB.

</details>

<!-- s:limits -->
## Limits

- On Windows, accounts in Codex's sandbox group can read pending-command files. A pending command stays on disk until it runs, or for up to 25 hours. Files from `elevated` guests that never join the queue and orphan markers have no time limit on retention. Do not put secrets on command lines. See [SECURITY.md](SECURITY.md).
- The cost key (program, up to two short words, folder name) appears in `sync_gate status` and reaches the model provider through the agent's context.
- On Windows, shortcuts do not shadow programs that exist only as `.ps1` files when you run `sync_gate shims install`. If one appears later, the shortcut exits with code 127 and instructions until you reinstall the shortcuts.
- The benchmark measures workloads, not the agent processes themselves.
- The daemon checks GitHub weekly for a newer release and reports it in `status`. Set `update_check_days = 0` to disable this check ([details](docs/install.md#update)).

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

Report bugs and suggest improvements through [issues](https://github.com/sync-labs-team/sync_gate/issues); search existing issues first. Before submitting a pull request, describe the change in an issue, add a test that fails without it, and keep `cargo xtask ci` passing. On Windows, run tests through `cargo xtask ci` so other accounts cannot modify the test data folders. Coding agents: read [AGENTS.md](AGENTS.md).

<!-- s:license -->
## License

Licensed under either MIT or Apache-2.0, at your option: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE).
