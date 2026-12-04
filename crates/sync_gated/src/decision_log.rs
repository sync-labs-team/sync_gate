use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

pub struct DecisionLog {
    path: PathBuf,
    max: u64,
    warned: bool,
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
        if let Err(e) = self.write_line(line)
            && !self.warned
        {
            self.warned = true;
            let _ = writeln!(
                io::stderr(),
                "sync_gated: cannot write {}: {e}; decisions stay in memory only",
                self.path.display()
            );
        }
    }

    fn write_line(&self, line: &str) -> io::Result<()> {
        let len = match fs::metadata(&self.path) {
            Ok(meta) => meta.len(),
            Err(e) if e.kind() == io::ErrorKind::NotFound => 0,
            Err(e) => return Err(e),
        };
        if len > 0 && len.saturating_add(line.len() as u64 + 1) > self.max {
            fs::rename(&self.path, self.path.with_file_name("decisions.log.1"))?;
        }
        let mut opts = OpenOptions::new();
        opts.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        writeln!(opts.open(&self.path)?, "{line}")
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
}
