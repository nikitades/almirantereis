//! Diagnostic journal of the notification logic: one text line per event,
//! `<UTC time> <EVENT> <JSON>`, in a size-rotated file (`air.log`, `air.log.1`, ...).

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context, Result};
use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::Value;

use super::config::JournalConfig;

pub struct Journal {
    path: PathBuf,
    max_bytes: u64,
    keep: usize,
    file: Mutex<Option<File>>,
}

impl Journal {
    pub fn open(cfg: &JournalConfig) -> Result<Self> {
        let path = PathBuf::from(&cfg.path);
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        Ok(Self {
            path,
            max_bytes: cfg.max_size_mb.max(1) * 1024 * 1024,
            keep: cfg.keep,
            file: Mutex::new(None),
        })
    }

    #[cfg(test)]
    fn with_limits(path: PathBuf, max_bytes: u64, keep: usize) -> Self {
        Self {
            path,
            max_bytes,
            keep,
            file: Mutex::new(None),
        }
    }

    /// Appends one line; failures are logged and otherwise ignored.
    pub fn write(&self, now: DateTime<Utc>, event: &str, data: Value) {
        let line = format!(
            "{} {event} {data}\n",
            now.to_rfc3339_opts(SecondsFormat::Secs, true)
        );
        if let Err(e) = self.append(line.as_bytes()) {
            log::warn!("air: writing journal {} failed: {e:#}", self.path.display());
        }
    }

    fn append(&self, line: &[u8]) -> Result<()> {
        let mut file = self.file.lock().unwrap();
        let size = fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        if size > 0 && size + line.len() as u64 > self.max_bytes {
            *file = None;
            self.rotate()?;
        }
        if file.is_none() {
            *file = Some(
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&self.path)
                    .with_context(|| format!("opening {}", self.path.display()))?,
            );
        }
        file.as_mut().unwrap().write_all(line)?;
        Ok(())
    }

    fn rotated(&self, n: usize) -> PathBuf {
        let mut p = self.path.clone().into_os_string();
        p.push(format!(".{n}"));
        p.into()
    }

    /// air.log -> air.log.1 -> ... -> air.log.<keep>, the oldest is dropped.
    fn rotate(&self) -> Result<()> {
        if self.keep == 0 {
            fs::remove_file(&self.path)?;
            return Ok(());
        }
        let _ = fs::remove_file(self.rotated(self.keep));
        for n in (1..self.keep).rev() {
            let from = self.rotated(n);
            if from.exists() {
                fs::rename(&from, self.rotated(n + 1))?;
            }
        }
        fs::rename(&self.path, self.rotated(1))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_by_size_and_keeps_n_files() {
        let dir = std::env::temp_dir().join(format!("co2-journal-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("air.log");
        let j = Journal::with_limits(path.clone(), 200, 2);
        let now = Utc::now();
        for i in 0..20 {
            j.write(
                now,
                "POLL",
                serde_json::json!({ "i": i, "pad": "x".repeat(40) }),
            );
        }
        let mut names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["air.log", "air.log.1", "air.log.2"]);
        for name in &names {
            assert!(fs::metadata(dir.join(name)).unwrap().len() <= 200);
        }
        let last = fs::read_to_string(&path).unwrap();
        assert!(last.lines().last().unwrap().contains(r#""i":19"#));
        assert!(last.lines().all(|l| l.contains(" POLL {")));
        fs::remove_dir_all(&dir).unwrap();
    }
}
