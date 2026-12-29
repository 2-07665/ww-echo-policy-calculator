//! Aggregate counters only. One writer per deployment, UTC days since Unix epoch.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::PathBuf,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub bootstrap: u64,
    pub previews: u64,
    pub upgrade: u64,
    pub reroll: u64,
    pub joint: u64,
    pub cached: u64,
    pub shared: u64,
    pub completed: u64,
    pub failed: u64,
    pub elapsed_ms: u64,
    pub quota: u64,
    pub busy: u64,
}
type History = BTreeMap<u64, Day>;

fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400
}

#[derive(Default)]
struct Counters {
    days: History,
    dirty: bool,
}
impl Counters {
    fn prune(&mut self, now: u64) {
        let len = self.days.len();
        self.days
            .retain(|day, _| *day >= now.saturating_sub(89) && *day <= now);
        self.dirty |= self.days.len() != len;
    }
}

#[derive(Default)]
pub struct Usage {
    counters: Mutex<Counters>,
    path: Option<PathBuf>,
    pub hashes: Vec<String>,
}

impl Usage {
    pub fn from_env() -> Self {
        let Some(path) = std::env::var_os("ECHO_USAGE_FILE") else {
            return Self::default();
        };
        let hash = std::env::var("ECHO_USAGE_KEY_HASH")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let hashes = if hash.is_empty() {
            vec![]
        } else {
            assert!(
                hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
                "invalid ECHO_USAGE_KEY_HASH"
            );
            vec![hash]
        };
        Self::open(path.into(), hashes).expect("cannot initialize ECHO_USAGE_FILE")
    }

    fn open(path: PathBuf, hashes: Vec<String>) -> io::Result<Self> {
        let days = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => History::new(),
            Err(e) => return Err(e),
        };
        let usage = Self {
            counters: Mutex::new(Counters { days, dirty: true }),
            path: Some(path),
            hashes,
        };
        usage.flush()?;
        Ok(usage)
    }

    pub fn record(&self, update: impl FnOnce(&mut Day)) {
        if self.path.is_none() {
            return;
        }
        let mut c = self.counters.lock().unwrap();
        update(c.days.entry(today()).or_default());
        c.dirty = true;
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let now = today();
        let mut c = self.counters.lock().unwrap();
        c.prune(now);
        serde_json::json!({"today":now,"days":c.days})
    }

    // Called serially by the background writer and once after it stops.
    pub fn flush(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let days = {
            let mut c = self.counters.lock().unwrap();
            c.prune(today());
            if !std::mem::take(&mut c.dirty) {
                return Ok(());
            }
            c.days.clone()
        };
        let tmp = path.with_extension("json.tmp");
        let result =
            fs::write(&tmp, serde_json::to_vec(&days)?).and_then(|_| fs::rename(tmp, path));
        if result.is_err() {
            self.counters.lock().unwrap().dirty = true;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retention_and_reload() {
        let path = std::env::temp_dir().join(format!("{}.json", uuid::Uuid::new_v4()));
        let now = today();
        fs::write(
            &path,
            format!(r#"{{"{}":{{}},"{}":{{}}}}"#, now - 90, now - 89),
        )
        .unwrap();
        let usage = Usage::open(path.clone(), vec![]).unwrap();
        usage.record(|d| d.joint += 1);
        usage.flush().unwrap();
        let copy = Usage::open(path.clone(), vec![]).unwrap();
        let snapshot = copy.snapshot();
        assert_eq!(snapshot["days"].as_object().unwrap().len(), 2);
        assert_eq!(snapshot["days"][now.to_string()]["joint"], 1);
        assert!(snapshot["days"][format!("{}", now - 89)].is_object());
        fs::remove_file(path).unwrap();
    }
}
