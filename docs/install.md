# Install guide

The installer never asks for administrator rights and writes only to folders and settings of your
own account. Files come from the GitHub release over HTTPS, and are checked against `SHA256SUMS`
before anything is changed. When the release has no ready binary for a Linux or macOS machine on `x86_64` or `aarch64` (today: macOS), the installer builds from the release tag with `cargo install` instead, and there is no `SHA256SUMS` check on that build.

| System | Install or update | Uninstall |
|---|---|---|
| Windows | `irm https://gate.synclabs.team/install.ps1 \| iex` | `& ([scriptblock]::Create((irm https://gate.synclabs.team/install.ps1))) -Uninstall` |
| macOS, Linux | `curl -fsSL https://gate.synclabs.team/install.sh \| sh` | `curl -fsSL https://gate.synclabs.team/install.sh \| sh -s -- --uninstall` |

To skip the domain, use the GitHub addresses of the same files:

- `https://github.com/sync-labs-team/sync_gate/releases/latest/download/install.ps1`
- `https://github.com/sync-labs-team/sync_gate/releases/latest/download/install.sh`

Pin a version with `-Version 0.1.0` (Windows, in the scriptblock form above) or
`sh -s -- --version 0.1.0` (macOS, Linux). Running the install command again updates.

Windows ARM64 is not part of 0.3.

## What the installer changes

### Windows

| What | Where |
|---|---|
| Programs (`sync_gate.exe`, `sync_gated.exe`, `sync_gate_mcp.exe`) | `%LOCALAPPDATA%\sync_labs\sync_gate\bin` |
| Launcher, state, daemon log | `launcher.cmd`, `install-state.json`, `daemon.log` in `%LOCALAPPDATA%\sync_labs\sync_gate` |
| Daemon | a scheduled task named `sync_gate`, of your own account, started at logon |
| `PATH` | your user `PATH` (`HKCU\Environment`): the shortcuts folder and the programs folder go in front |
| Your own values | user variables in `HKCU\Environment` (see [Own values](#own-values)) |
| PowerShell profiles | a marked block (`# >>> sync_gate >>>` ... `# <<< sync_gate <<<`) at the end of the user profiles of Windows PowerShell and PowerShell 7, only when the execution policy runs profile scripts (`RemoteSigned`, `Unrestricted`, `Bypass`) |
| Data and config | not created by the installer; `sync_gate paths` prints them |

The programs in use are never overwritten: the old one is renamed to `<name>.old-<run-id>`
and deleted on a later run.

### macOS and Linux

| What | Where |
|---|---|
| Programs (`sync_gate`, `sync_gated`, `sync_gate_mcp`) | `~/.local/bin` |
| State | `${XDG_STATE_HOME:-~/.local/state}/sync_gate`: `install-state`, `env`, `rollback/` |
| Daemon, Linux | `systemd --user` unit `~/.config/systemd/user/sync_gated.service` |
| Daemon, macOS | LaunchAgent `~/Library/LaunchAgents/dev.sync_labs.sync_gated.plist` |
| `PATH` | the file `env` puts the shortcuts folder and the programs folder in front |
| Shell files | a marked block (`# >>> sync_gate >>>` ... `# <<< sync_gate <<<`) at the end of `~/.profile` and `~/.bashrc`, plus `~/.bash_profile` if it exists, plus `~/.zprofile` and `~/.zshrc` on macOS or when `zsh` is installed |

The daemon is only started by the service manager, never by the installer itself. In both
installers, a file of yours is edited only inside the marked block, at its end; the rest stays
byte for byte as it was.

Install and uninstall are serialized per home directory with the lock file `~/.sync_gate-install.lock`.
The installer needs `flock` or Perl with `flock` support to acquire it. The file stays in place between
runs. The operating system releases the lock once the installer and its active commands exit.

The release publishes prebuilt files for Windows and Linux only. A Linux or macOS machine on `x86_64` or `aarch64` with no prebuilt file for its
system and architecture, macOS included, builds the release with `cargo` (it needs Rust); the installer
says so before it starts. The macOS path has not been run yet.

## Update

Run the install command again. Your own values (below) are kept. The installer stops the daemon,
swaps the programs, refreshes the shortcuts, starts the daemon and waits for `sync_gate status` to
answer in a new environment. Only then it discards the saved previous state.

`sync_gate status` and the session hook of Claude Code and Codex print one line when a newer
release exists, with the command above. The daemon looks once every `update_check_days` days
(default 7): one anonymous request to the GitHub releases API through `curl`, never from a command
you type, silent when offline; a look that fails waits the whole interval too. To turn it off, put `update_check_days = 0` in `config.toml`, or set
`SYNC_GATE_UPDATE_CHECK=0` in the daemon's environment (the config is the sure way: a variable in
your shell does not reach a daemon that the installer started). Off means no call at all.

## Downgrade

Installing an older version works the same way as an update: pin it with `-Version` (Windows) or
`--version` (Linux and macOS). Going from 0.1.2 back to 0.1.1 works.
Going from 0.1.3 back to 0.1.2 works too (`-Version 0.1.2`): the daemon restarts on the old version and the
queue answers. Nothing is lost on this step: the 0.1.2 installer keeps the `vars_original` record, so an
uninstall afterwards still puts back a `SYNC_GATE_*` variable that existed before sync_gate, with its value and
type. 0.1.2 does not know the update check: it ignores `update_check_days` in your config (the file is left as it
is) and leaves `update-check.json` in the data folder untouched, even on uninstall (the data folder is kept).
Delete that file if you want it gone.

On Windows, one thing is lost when you go back to 0.1.1 or older. Since 0.1.2 the installer records the value
a `SYNC_GATE_*` user variable had before it first wrote it (`vars_original` in `install-state.json`) and gives it
back on uninstall. 0.1.1 and older do not know that record: installing 0.1.1 over 0.1.2 rewrites
`install-state.json` without it, and installing 0.1.2 or newer again does not bring it back. The value the
variable had before sync_gate is gone from that moment, and an uninstall then **deletes** the variable instead of
restoring it. Write down the value of each `SYNC_GATE_*` variable you set yourself before you go back to 0.1.1,
and set it again afterwards. Nothing recovers it for you.

Known limit (Windows): if the 0.1.2 installer crashed in the middle of a reinstall and 0.1.3 or newer recovered
its journal, an empty `SYNC_GATE_*` variable of type MultiString that you had set yourself is removed instead of
restored, because the 0.1.2 journal records an empty MultiString and a missing variable the same way. The same
crash with a MultiString of 2 items or a DWord already lost the value in 0.1.2, which overwrote it; 0.1.3 and newer
keep the installer's value instead of touching it.

## Uninstall

Run the uninstall command. It begins with `sync_gate mcp restore --strict`, which gives back every
MCP server you adopted, and then searches the Claude Code and Codex configs for the path of the
installed programs. **If any reference is left (adopted or written by hand), it removes nothing**
and lists the files and lines: a config that points to a program that is gone would break the
agent. Remove those lines, or run `sync_gate mcp restore`, and run the uninstall again.

It then stops the daemon, removes the shortcuts, undoes what it added (the `PATH` entries, user
variables, profile or shell-file blocks, the task, the unit or the plist) and deletes the programs.
Only the entries this installation added are removed; the same text that was already there before
stays. Your configuration and data folders are kept: the installer says where. The agent plugin is
not removed; do it with `claude plugin uninstall sync-gate@sync-labs` and
`codex plugin remove sync-gate@sync-labs` (`sync-gate@sync_gate` for installs from the old catalog).

## Agent plugin

New installs use the `sync-labs` catalog:

```sh
claude plugin marketplace add sync-labs-team/plugins
claude plugin install sync-gate@sync-labs
codex plugin marketplace add sync-labs-team/plugins
codex plugin add sync-gate@sync-labs
```

Then open Codex once and trust the hook in `/hooks`.

The old `sync_gate` catalog (`sync-labs-team/sync_gate`) still works for installs you already made.

## Recover

Every change has an undo, and the previous state is kept in a `rollback` folder (Windows:
`%LOCALAPPDATA%\sync_labs\sync_gate\rollback`; macOS and Linux: `rollback` inside the state folder)
until the new daemon answers.

- A run that failed undoes itself and prints `previous version restored`.
- A run that was cut off (closed window, power loss) is undone by the next run, before anything
  else: it prints `a previous run stopped at <step>; restoring it first`. Run the install or the
  uninstall command again. On Windows an uninstall needs `bin\sync_gate.exe` to check the
  installer's files first; without it, it stops and changes nothing: run the install command,
  then the uninstall.
- If the message says `could not restore ...; files kept in <rollback folder>`, something could
  not be put back (a file in use or a replaced program, for example). On Windows, a binary
  conflict during uninstall recovery blocks shim recreation and scheduled task startup.
  Close the program it names and run the command again. If it fails again, the folder holds
  the old programs, the old launcher, unit or plist,
  the old `PATH` text and the old profile or shell files: copy back by hand what is missing, then
  run the install command. Report it at https://github.com/sync-labs-team/sync_gate/issues without
  pasting paths of your machine.

## Own values

Four values can be set before the install command. The installer stores them and keeps them on
updates, so you set them once.

| Variable | Meaning |
|---|---|
| `SYNC_GATE_INSTALL_DIR` | install folder (Windows: the folder that holds `bin`; macOS and Linux: the programs folder) |
| `SYNC_GATE_DATA_DIR` | data folder of the daemon |
| `SYNC_GATE_SOCKET` | name of the pipe or path of the socket |
| `SYNC_GATE_CONFIG` | path of `config.toml` |

On Windows they are written as user variables, so every program of your account sees them. On
macOS and Linux they go into the `env` file, the unit or the plist. A value that changes between
runs prints `override changed: <NAME>`.

On Windows, a user variable of the same name that already existed when sync_gate first wrote it comes back
with the value it had at that first install, on uninstall and on `-ClearOverrides`, even if you changed it and reinstalled since.

To forget them, run the install command with `-ClearOverrides` (Windows, scriptblock form) or
`--clear-overrides` (macOS, Linux). Programs already installed in a custom `SYNC_GATE_INSTALL_DIR`
are not moved or removed.

**Folders.** A folder that goes on the `PATH` cannot contain `;` (Windows) or `:` (macOS, Linux):
the installer refuses and changes nothing. On Windows it also refuses `%` when your `PATH` is an
expanding value. On Linux, `systemd` refuses `'`, `"` and `\` in the path of the program, and the installer refuses `$`, `%` and `\` in a value of your own that goes into the unit: set
`SYNC_GATE_INSTALL_DIR` to another folder.

**If you use sandbox guests.** On Windows, `SYNC_GATE_DATA_DIR` and `SYNC_GATE_SOCKET` as user
variables reach every process of your account, including the `elevated` guest of Codex's sandbox.
The `sync_gate` command gives `SYNC_GATE_DATA_DIR` priority over the guest's own folder, so the guest would try
to write its pending commands in your data folder, where it can only read. Whoever uses guests
([sandbox.md](sandbox.md)) should not set a `SYNC_GATE_DATA_DIR` of their own.

## For testing

Used by the installer's own tests, never needed in daily use. They point the installer at
throwaway names, so a test cannot touch your real setup.

- Windows: `SYNC_GATE_TASK_NAME`, `SYNC_GATE_ENV_KEY`, `SYNC_GATE_PROFILE_PATHS`,
  `SYNC_GATE_CLAUDE_CONFIG`, `SYNC_GATE_CODEX_CONFIG`, `SYNC_GATE_TEST_POLICY`,
  `SYNC_GATE_INSTALL_FROM`, `SYNC_GATE_INSTALL_FAIL_AT`, `SYNC_GATE_INSTALL_NO_MAIN`.
- macOS and Linux: `SYNC_GATE_SERVICE_NAME`, `SYNC_GATE_CLAUDE_CONFIG`, `SYNC_GATE_CODEX_CONFIG`,
  `SYNC_GATE_INSTALL_FROM`, `SYNC_GATE_INSTALL_FAIL_AT`.

## Install by hand

1. Download the archive for your system from the
   [release](https://github.com/sync-labs-team/sync_gate/releases) and check it against
   `SHA256SUMS`.
2. Put `sync_gate`, `sync_gated` and `sync_gate_mcp` in one folder and add it to your `PATH`.
3. Run `sync_gate shims install`. It creates the shortcuts folder and prints it; put that folder
   in front of the folder with the programs on your `PATH`.
4. Start `sync_gated` under your service manager (a scheduled task at logon, a `systemd --user`
   unit or a LaunchAgent). Starting it from a shell works for a try, but a daemon started that way
   is not seen by Codex's sandbox.

## Where things are

`sync_gate paths` prints the real folders, one `name=value` per line: `config`, `data`, `shims`,
`adopted`, `socket` and `hub`.

The daemon log: on Windows, `daemon.log` in the install folder; on macOS,
`~/Library/Logs/sync_gate/daemon.log`; on Linux, `journalctl --user -u sync_gated`.

The daemon's decisions (the lines `sync_gate status` shows under `decisions:`, with the UTC time
and the seconds since the daemon started) also go to `decisions.log` in the data folder. The log
survives a restart; at 1 MiB it becomes `decisions.log.1`, so normally about 2 MiB at most
are kept (the current file can grow until rotation succeeds). False alarms (`false alarm`)
stay in memory and appear only in `sync_gate status`, not in the log.
Status also shows when the daemon started (`daemon: pid N, started ...`).

## Shared MCP servers

`sync_gate mcp adopt <name>` writes a `[mcp.<name>]` section to `config.toml`. To stop an
instance, the daemon closes its input once the messages already queued for it are written, and
gives it `stop_grace_secs` seconds (1 to 300, default 5) from the start of the stop to exit before
it ends it. A change to an existing section takes effect when the daemon restarts.

```toml
[mcp.docs]
# ... the lines `sync_gate mcp adopt` wrote ...
stop_grace_secs = 15
```

**Hub limits.** Fixed values, measured on a Windows desktop (numbers in the pull request that set
them). When a limit cuts a session, its relay runs the server itself, as when the hub is down.

- **Connections.** The hub accepts 256 connections at once, one per session and shared server.
  One more is closed before anything is read from it.
- **Queue memory.** Messages waiting to be written to sessions and to servers share a budget of
  256 MiB. Past it, a queue with more than its share (the budget divided by the open queues)
  waiting behind the message being written takes nothing more: a session that stopped reading is
  disconnected and the log says `client disconnected (hub queue budget spent)`; messages to a
  server are dropped and time out. A queue that holds nothing besides the message on the wire
  always takes the next one, so a session that keeps reading is not cut.
- **Write deadline.** Writing one message to a session may take at most 30 s; past that the hub
  takes it as a relay that stopped reading and disconnects it:
  `client disconnected (stopped reading for 30 s)`. The largest message (64 MiB) takes well under a
  second to a relay that reads.
- **Replay deadline.** A relay that loses the hub replays the session's `initialize` to the server
  it starts and waits up to the server's `request_timeout_secs` (default 300) for the answer: the
  same time the hub gives a server's own `initialize`, so a server that starts slowly (a first
  `npx` download, say) still comes up.

## Limits

- **A paused job is frozen whole.** Under memory pressure the daemon can pause a running job:
  every process in its tree stops until memory is back, at most 300 s per pause (`paused #N` and
  `resumed #N` in the decisions of `sync_gate status`). Time limits inside the job keep counting
  while it is paused: a test harness that kills a child after N seconds measured with a monotonic
  clock sees the pause as elapsed time and reports a false timeout. Give such limits a generous
  margin, or skip the time the harness itself was not running (for example, ignore a gap between
  two polls much longer than the poll interval). To diagnose a timeout after the job has resumed,
  match its ticket number (read from the admitted job's `SYNC_GATE_JOB` environment variable,
  when present) to the `paused #N` and `resumed #N` entries in the decisions log
  (see [Where things are](#where-things-are)). Their UTC timestamps help distinguish a pause
  from time spent executing. The log is best-effort and rotates, so a missing entry does not
  prove that the job was never paused. It is not a reliable per-job notification or deadline
  extension mechanism.
  A harness inside an admitted job can also call `sync_gate pause-time` to read the cumulative
  milliseconds of scheduler pauses that have fully resumed for that ticket. On success (exit 0)
  stdout is a single integer; `0` means no completed pause has been counted. A harness can take
  a baseline before starting a timer, then subtract the increase in this counter from elapsed
  time. Use only the difference between successful reads for the same admission, not the entire
  cumulative value. The measurement is the daemon's monotonic scheduler interval from its pause
  decision to a successful resume decision, not exact OS suspension time for each thread. Failed
  resume attempts do not complete the interval; retries count it only once when all units resume.
  It does not measure partial suspensions from unsuccessful pause attempts, other reasons for
  stalled execution or the time spent recovering a pause from a previous daemon.
  If the job resumes before the daemon has marked the pause complete, the command exits 1 with
  no stdout: retry on a later poll. The same unavailable result applies outside an admitted job,
  when the ticket is no longer tracked (after completion or daemon restart), with an older daemon,
  or when the existing status request is unavailable. Treat an unavailable read as unknown, not
  zero. The counter is in memory only, with the lifetime of the daemon's running ticket; the
  command uses the existing status view and grants no additional access. Keep generous deadlines
  and a fallback (such as ignoring unusually long poll gaps), especially when either read is
  unavailable or the counter decreases.
- **Windows `PATH` order.** The machine `PATH` comes before the user `PATH`. A program installed
  for all users (Node.js and Go, for example) is found before the shortcuts, so it goes through
  the queue only in PowerShell with the profile block, which puts the shortcuts first. Elsewhere,
  wrap the command: `sync_gate run -- <command>`.
- **`cmd.exe` has no shortcuts.** Use `sync_gate run -- <command>` for builds, tests and long
  scripts: whatever it wraps queues, heavy or not.
- **No profile with a restrictive policy.** If the execution policy does not run profile scripts,
  the installer does not create the profile block.
- **`.ps1` programs.** The shortcut folder does not hide what exists only as a `.ps1` at the time
  of `sync_gate shims install`. One that appears later exits 127 with an instruction until the
  next `sync_gate shims install`.
- **`fish` and macOS graphical apps** get no shortcuts.
- **WSL and containers** without `systemd --user` do not start the daemon by themselves; the
  installer starts nothing there and says how to start `sync_gated`.
- **Windows ARM64** is not part of 0.3.
- **Files another account can change are refused** (see [`SECURITY.md`](../SECURITY.md)). The
  installer stops with `writable by other users` and `nothing was changed` when its folder,
  `bin\`, `launcher.cmd`, `install-state.json` or `rollback\` lets another account change them.
  A program in `bin\` or `launcher.cmd`: delete it (the installer writes it again).
  `install-state.json` and `rollback\`: keep them (they record what the installer changed and how
  to undo an interrupted run); check their content, then remove the other accounts from their
  permissions. Then run the installer again.

## TLS on older Windows PowerShell

If `irm` fails with an error about the secure channel, ask for TLS 1.2 first:

```powershell
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
irm https://gate.synclabs.team/install.ps1 | iex
```

Older builds of Windows 10 were not verified.

## Shared MCP servers: breaking changes and protocol behavior

- **Breaking for configs:** in `[mcp.<name>]`, `cwd` must be `"inherit"` or an absolute path (on Windows, `/x` is not absolute), and `env`/`env_from` names must be valid variable names. A config with a relative `cwd` no longer loads.
- **Breaking for clients:** errors the hub and the relay make themselves now use `-31000` (hub error) and `-31001` (timed out) instead of `-32000` and `-32001`, a legacy range that MCP 2026-07-28 tells new implementations not to use. Errors from the MCP server itself pass unchanged; a server may use these numbers too, so they do not prove where an error came from.
- With a 2026-07-28 server, each session's `subscriptions/listen` opens a listen on the server, with notifications routed only to the requesting session and up to 16 open listens per session. With a legacy server, the hub acknowledges the listen with no notification types and then closes it. The hub strips `io.modelcontextprotocol/logLevel` from requests and does not forward `notifications/message`, because a shared server log does not identify its request. When the shared server speaks the 2026-07-28 revision, an unknown log level in a request receives -32602.
