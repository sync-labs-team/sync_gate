//! #42 (item 5 of #2), Windows: an ordinary SECOND local account (a standard user with its own
//! profile and environment, not a Codex sandbox account) cannot reach the owner's daemon, and the
//! owner never talks to a pipe that account serves. Scenarios S0 to S4 in the test below.
//!
//! `#[ignore]` and opt-in: it runs only when `tests/xuser/second-account.ps1` (administrator,
//! once) sets `SYNC_GATE_TEST_SECOND_ACCOUNT` (the account), `..._SECRET` (file holding its
//! password), `..._DIR` (the script's administrators-only copy: `as-account.ps1`, and in `b\`
//! `account-probe.ps1` and `sync_gate.exe`, readable by the account) and `..._WORK` (a folder only
//! the owner can open); else it prints `skipped:` and passes. Nothing here runs from the build tree:
//! the script runs this binary elevated, from its copy (SECURITY.md, "Proof with a second account").
//!
//! Its own pipe names and data folders (`x42-<random>`, created new under `..._WORK`, removed at
//! the end), never the owner's real daemon.
#![cfg(windows)]

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use sync_gate_core::{Config, Request, Response, StatusReport};
use sync_gate_probe::Probe;
use sync_gated::{DaemonHandle, OsControl, OsLauncher};

/// One process as the second account, its first logon (profile creation) included.
const BOUND: Duration = Duration::from_secs(180);

/// A random name per run: a folder or pipe of an earlier run, or of someone else, is never reused.
fn token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let h = std::collections::hash_map::RandomState::new().build_hasher();
    format!("x42-{:016x}", h.finish())
}

/// The folders this test created; removed on every way out, a removal that fails fails the test.
#[derive(Default)]
struct Dirs(Vec<PathBuf>);

impl Dirs {
    /// A NEW folder under `parent` (an existing one is an error, never reused); it inherits the
    /// parent's owner-only permissions.
    fn create(&mut self, parent: &Path) -> PathBuf {
        let p = parent.join(token());
        std::fs::create_dir(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        self.0.push(p.clone());
        p
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        for p in &self.0 {
            if let Err(e) = std::fs::remove_dir_all(p) {
                eprintln!("CLEANUP FAILED: {}: {e}", p.display());
                assert!(
                    std::thread::panicking(),
                    "CLEANUP FAILED: {}: {e}",
                    p.display()
                );
            }
        }
    }
}

struct Out {
    code: i32,
    out: String,
    err: String,
}

/// A spawned process whose stdout lines can be awaited as they come; killed if dropped unfinished.
struct Running {
    child: Child,
    lines: mpsc::Receiver<String>,
    out: Option<JoinHandle<String>>,
    err: Option<JoinHandle<String>>,
}

fn start(mut c: Command) -> Running {
    c.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().expect("spawn");
    let (tx, lines) = mpsc::channel();
    let so = child.stdout.take().unwrap();
    let out = thread::spawn(move || {
        let mut all = String::new();
        for l in BufReader::new(so).lines().map_while(Result::ok) {
            all.push_str(&l);
            all.push('\n');
            let _ = tx.send(l);
        }
        all
    });
    let mut se = child.stderr.take().unwrap();
    let err = thread::spawn(move || {
        let mut s = String::new();
        let _ = se.read_to_string(&mut s);
        s
    });
    Running {
        child,
        lines,
        out: Some(out),
        err: Some(err),
    }
}

impl Running {
    /// True once a stdout line equal to `want` arrived within `bound`.
    fn wait_line(&self, want: &str, bound: Duration) -> bool {
        let deadline = Instant::now() + bound;
        while let Ok(l) = self
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            if l.trim() == want {
                return true;
            }
        }
        false
    }

    fn finish(&mut self, bound: Duration) -> Out {
        let deadline = Instant::now() + bound;
        let status = loop {
            if let Some(s) = self.child.try_wait().unwrap() {
                break s;
            }
            assert!(
                Instant::now() < deadline,
                "process timed out after {bound:?}"
            );
            thread::sleep(Duration::from_millis(100));
        };
        Out {
            code: status.code().unwrap_or(-1),
            out: self.out.take().unwrap().join().unwrap(),
            err: self.err.take().unwrap().join().unwrap(),
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // Only this child: what it started as the second account is a child of the secondary
        // logon service, not of this tree. second-account.ps1 (`Remove-TestState`) stops every
        // process of that account by SID, and confirms it, before it removes the profile.
        let _ = self.child.kill();
    }
}

struct Ctx {
    account: String,
    secret: PathBuf,
    /// The script's copy (administrators only; `b\` also readable by the account).
    dir: PathBuf,
    /// Owner-only folder of the script, where `dirs` creates the daemons' data folders.
    work: PathBuf,
    socket: String,
    /// Dropped last (fields drop in order): the daemons are gone by then.
    dirs: Dirs,
}

impl Ctx {
    fn new(account: String, secret: PathBuf, dir: PathBuf, work: PathBuf) -> Ctx {
        Ctx {
            account,
            secret,
            dir,
            work,
            socket: format!("sync_gate-{}", token()),
            dirs: Dirs::default(),
        }
    }

    fn probe(&self) -> PathBuf {
        self.dir.join(r"b\account-probe.ps1")
    }

    /// `account-probe.ps1 <args>` as the second account.
    fn as_b(&self, args: &[&str]) -> Command {
        let mut c = powershell(&self.dir.join("as-account.ps1"));
        c.arg("-Account")
            .arg(&self.account)
            .arg("-SecretFile")
            .arg(&self.secret)
            .arg("-Script")
            .arg(self.probe())
            .args(args);
        c
    }

    fn b(&self, args: &[&str]) -> Out {
        let o = start(self.as_b(args)).finish(BOUND);
        report(&format!("B {args:?}"), &o);
        o
    }

    fn sync_gate_b(&self) -> String {
        self.dir.join(r"b\sync_gate.exe").display().to_string()
    }

    fn daemon(&self, socket: &str, data: &Path) -> std::io::Result<DaemonHandle<OsControl>> {
        let cfg = Config {
            tick_ms: 100,
            ..Config::default()
        };
        sync_gated::run_with(
            cfg,
            socket,
            Probe::new(),
            OsControl,
            Some(data.to_owned()),
            Arc::new(OsLauncher::default()),
        )
    }
}

fn powershell(script: &Path) -> Command {
    let sys = PathBuf::from(std::env::var_os("SystemRoot").expect("%SystemRoot%"));
    let mut c = Command::new(sys.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    c.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
    ])
    .arg(script);
    c
}

fn report(label: &str, o: &Out) {
    println!("{label} (exit {}):", o.code);
    for l in o.out.lines().chain(o.err.lines()) {
        println!("    {l}");
    }
}

fn status_at(socket: &str) -> StatusReport {
    match sync_gate::client::call_at(socket, &Request::Status).expect("the daemon answers Status") {
        Response::Status(s) => s,
        other => panic!("{other:?}"),
    }
}

/// Whether this process runs with a high-integrity (elevated) token.
fn owner_elevated() -> bool {
    let out = Command::new(r"C:\Windows\System32\whoami.exe")
        .arg("/groups")
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).contains("S-1-16-12288")
}

#[test]
#[ignore = "needs an ordinary second local account: tests/xuser/second-account.ps1"]
fn second_account_cannot_reach_the_owners_daemon() {
    let var = |k: &str| std::env::var_os(format!("SYNC_GATE_TEST_SECOND_ACCOUNT{k}"));
    let (Some(account), Some(secret), Some(dir), Some(work)) =
        (var(""), var("_SECRET"), var("_DIR"), var("_WORK"))
    else {
        println!(
            "skipped: run by tests/xuser/second-account.ps1 (it sets SYNC_GATE_TEST_SECOND_ACCOUNT, \
             _SECRET, _DIR and _WORK)"
        );
        return;
    };
    let account = account.to_string_lossy().into_owned();
    let mut ctx = Ctx::new(account.clone(), secret.into(), dir.into(), work.into());
    let me = format!("\\{}", account.to_lowercase());
    println!("owner elevated: {}", owner_elevated());

    // S0: the second account is who it says, with its own environment, not elevated, no admin.
    let who = ctx.b(&["whoami"]);
    let line = |label: &str| {
        who.out
            .lines()
            .find_map(|l| l.strip_prefix(label))
            .map(|v| v.trim().to_lowercase())
            .unwrap_or_default()
    };
    assert!(line("user:").ends_with(&me), "environment of B");
    assert!(line("token:").ends_with(&me), "token of B");
    assert!(line("integrity:").contains("s-1-16-8192"), "B at medium");
    assert_eq!(line("administrators:"), "absent");

    // S1: the owner's daemon; the owner reaches its control and hub pipes, B reaches neither.
    let data = ctx.dirs.create(&ctx.work);
    let daemon = ctx.daemon(&ctx.socket, &data).unwrap();
    let hub = format!("{}-mcp", ctx.socket);
    status_at(&ctx.socket);
    for p in [&ctx.socket, &hub] {
        let o = start({
            let mut c = powershell(&ctx.probe());
            c.args(["open", p]);
            c
        })
        .finish(BOUND);
        report(&format!("owner open {p}"), &o);
        assert!(o.out.contains(&format!("open {p}: connected")));
        let o = ctx.b(&["open", p]);
        assert!(o.out.contains(&format!("open {p}: denied")));
    }
    // A name nobody serves is "notfound" for B: "denied" above is the pipe's answer.
    let none = format!("{}-none", ctx.socket);
    assert!(ctx.b(&["open", &none]).out.contains(": notfound"));

    // S2: B's CLI pointed at the owner's pipe: told once, no queue, the command runs directly.
    let denied = "access to the daemon pipe was denied";
    let sg = ctx.sync_gate_b();
    let o = ctx.b(&["cli", &ctx.socket, &sg, "status"]);
    assert!(o.out.contains(denied));
    assert!(o.out.contains("out: sync_gate: daemon not running"));
    assert!(o.out.contains("exit: 1"));
    let o = ctx.b(&[
        "cli",
        &ctx.socket,
        &sg,
        "run",
        r"C:\Windows\System32\whoami.exe",
    ]);
    assert!(o.out.contains(denied));
    assert!(o.out.contains("exit: 0"));
    assert!(
        o.out
            .lines()
            .any(|l| l.starts_with("out: ") && l.to_lowercase().ends_with(&me)),
        "the command ran directly, as B"
    );
    let s = status_at(&ctx.socket);
    assert!(
        s.running.is_empty() && s.queued.is_empty() && s.decisions.is_empty(),
        "nothing of B reached the owner's daemon: {:?} {:?} {:?}",
        s.running,
        s.queued,
        s.decisions
    );

    // S3: B can neither list nor write the owner's data folder.
    let o = ctx.b(&["dir", &data.display().to_string()]);
    assert!(o.out.contains("list: denied"));
    assert!(o.out.contains("write: denied"));
    assert!(!data.join("x42-from-second-account").exists());
    daemon.shutdown();

    // S4: B holds a pipe name first (owner B, Everyone read/write). The owner's daemon does not
    // start on it, and the owner's CLI sends it nothing: "not owned by this user", runs directly.
    let squat = format!("{}-squat", ctx.socket);
    let mut b = start(ctx.as_b(&["serve", &squat]));
    assert!(b.wait_line("ready", BOUND), "B's pipe server did not start");
    let data_squat = ctx.dirs.create(&ctx.work);
    match ctx.daemon(&squat, &data_squat) {
        Ok(d) => {
            d.shutdown();
            panic!("the owner's daemon started on a name B holds");
        }
        Err(e) => {
            println!("owner daemon on {squat}: {e}");
            assert!(e.to_string().contains("in use"), "{e}");
        }
    }
    let a = Command::new(ctx.sync_gate_b())
        .arg("status")
        .env("SYNC_GATE_SOCKET", &squat)
        .env("SYNC_GATE_DATA_DIR", &data)
        .env("SYNC_GATE_CONFIG", data.join("config.toml"))
        .output()
        .unwrap();
    let a = Out {
        code: a.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&a.stdout).into_owned(),
        err: String::from_utf8_lossy(&a.stderr).into_owned(),
    };
    report(&format!("owner status on {squat}"), &a);
    assert_eq!(a.code, 1);
    assert!(
        a.err
            .contains("daemon pipe is not owned by this user; continuing without queue")
    );
    let o = b.finish(BOUND);
    report(&format!("B serve {squat}"), &o);
    assert!(o.out.contains("serve: client connected, bytes=0"));
}
