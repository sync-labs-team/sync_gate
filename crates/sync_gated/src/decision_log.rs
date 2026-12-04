use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

pub struct DecisionLog {
    path: PathBuf,
    max: u64,
    warned: bool,
}

enum LogFailure {
    Append(io::Error),
    Rotate(io::Error),
}

impl DecisionLog {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            max: 1 << 20,
            warned: false,
        }
    }

    pub fn append(&mut self, line: &str) {
        let result = self.write_line(line);
        if self.warned {
            return;
        }
        let (operation, e, consequence) = match result {
            Ok(()) => return,
            Err(LogFailure::Append(e)) => {
                ("append to", e, "some decisions may be missing from disk")
            }
            Err(LogFailure::Rotate(e)) => ("rotate", e, "decision appended without rotation"),
        };
        self.warned = true;
        let _ = writeln!(
            io::stderr(),
            "sync_gated: cannot {operation} {}: {e}; {consequence}",
            self.path.display()
        );
    }

    fn write_line(&self, line: &str) -> Result<(), LogFailure> {
        let len = match fs::metadata(&self.path) {
            Ok(meta) => meta.len(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
            Err(e) => return Err(LogFailure::Append(e)),
        };
        let rotation = if len > 0 && len.saturating_add(line.len() as u64 + 1) > self.max {
            fs::rename(&self.path, self.path.with_file_name("decisions.log.1"))
        } else {
            Ok(())
        };
        let mut opts = OpenOptions::new();
        opts.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&self.path).map_err(LogFailure::Append)?;
        writeln!(file, "{line}").map_err(LogFailure::Append)?;
        rotation.map_err(LogFailure::Rotate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("sync-gated-log-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        sync_gate_probe::create_private_dir(&dir).unwrap();
        dir
    }

    #[test]
    fn decision_log_rotates() {
        let dir = temp_dir("rotate");
        let path = dir.join("decisions.log");
        let mut log = DecisionLog::new(path.clone());
        log.max = 200;
        for n in 0..100 {
            log.append(&format!("decision {n:03}"));
        }
        let current = std::fs::read_to_string(&path).unwrap();
        let previous = std::fs::read_to_string(dir.join("decisions.log.1")).unwrap();
        assert!(!dir.join("decisions.log.2").exists());
        assert!(current.len() <= 200 && previous.len() <= 200);
        assert!(!current.contains("decision 000") && !previous.contains("decision 000"));
        assert!(current.ends_with("decision 099\n"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn decision_log_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("private");
        let path = dir.join("decisions.log");
        DecisionLog::new(path.clone()).append("hello");
        assert_eq!(
            std::fs::metadata(path).unwrap().permissions().mode() & 0o077,
            0
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn decision_log_keeps_lines_when_rotation_fails() {
        let dir = temp_dir("blocked-rotation");
        let path = dir.join("decisions.log");
        fs::create_dir(dir.join("decisions.log.1")).unwrap();
        let mut log = DecisionLog::new(path.clone());
        log.max = 10;
        log.append("first");
        log.append("second");
        log.append("third");
        assert_eq!(fs::read_to_string(path).unwrap(), "first\nsecond\nthird\n");
        assert!(log.warned);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn decision_log_recovers_after_append_failure() {
        let dir = temp_dir("blocked-append");
        let path = dir.join("decisions.log");
        fs::create_dir(&path).unwrap();
        let mut log = DecisionLog::new(path.clone());
        log.append("first");
        log.append("second");
        fs::remove_dir(&path).unwrap();
        log.append("third");
        assert_eq!(fs::read_to_string(path).unwrap(), "third\n");
        fs::remove_dir_all(dir).unwrap();
    }

    // append writes to real stderr, not libtest's captured output.
    fn stderr_of(test_name: &str) -> String {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("decision_log::tests::{test_name}")])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        String::from_utf8(output.stderr).unwrap()
    }

    #[test]
    fn rotation_failure_warns_once_about_rotation_not_data_loss() {
        let stderr = stderr_of("decision_log_keeps_lines_when_rotation_fails");
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(stderr.contains("cannot rotate"), "{stderr}");
        assert!(!stderr.contains("memory only"), "{stderr}");
    }

    #[test]
    fn append_failure_warns_once_about_missing_disk_decisions() {
        let stderr = stderr_of("decision_log_recovers_after_append_failure");
        assert_eq!(stderr.lines().count(), 1, "{stderr}");
        assert!(stderr.contains("cannot append"), "{stderr}");
        assert!(stderr.contains("may be missing from disk"), "{stderr}");
    }
}
