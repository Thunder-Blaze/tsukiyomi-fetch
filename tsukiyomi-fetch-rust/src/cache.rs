//! Each independent API response has its own lock and atomically replaced snapshot.
//! The file name comes from the compiled provider definition, never from user input.
use crate::{
    config, constants,
    error::{FetchError, Result},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Refresh,
    Offline,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub values: BTreeMap<String, String>,
    pub note: Option<String>,
    #[serde(skip)]
    pub backoff: Option<u64>,
}

/// Remote profile text must be safe to print in one terminal row.
pub fn clean(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

impl Snapshot {
    pub fn new(stats: Vec<(&str, String)>) -> Self {
        Self {
            values: stats
                .into_iter()
                .map(|(name, value)| (name.to_owned(), clean(&value)))
                .collect(),
            note: None,
            backoff: None,
        }
    }

    pub fn with_note(mut self, note: &str) -> Self {
        self.note = Some(note.into());
        self
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Record {
    user: String,
    timestamp: i64,
    data: Snapshot,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Origin {
    Live,
    Cache,
    Stale,
}

#[derive(Debug)]
pub struct Fetched {
    pub data: Snapshot,
    pub origin: Origin,
    pub warning: Option<String>,
}

pub struct Cache {
    path: PathBuf,
    ttl: u64,
}

impl Cache {
    pub fn new(platform: &str, resource: &str, ttl: u64) -> Result<Self> {
        let dir = config::home_dir()?.join(constants::CACHE_DIR);
        Ok(Self {
            path: dir.join(format!("{platform}-{resource}.json")),
            ttl,
        })
    }

    fn read(&self, user: &str) -> Option<Record> {
        let file = File::open(&self.path).ok()?;
        let record: Record = serde_json::from_reader(file).ok()?;
        (record.user == user
            && !record.data.values.is_empty()
            && (0..=Utc::now().timestamp_millis()).contains(&record.timestamp))
        .then_some(record)
    }

    fn lookup(&self, user: &str, mode: Mode) -> Option<Fetched> {
        let record = self.read(user)?;
        let age = Utc::now()
            .timestamp_millis()
            .saturating_sub(record.timestamp);
        let fresh = age >= 0 && (age as u64) < self.ttl.saturating_mul(1000);
        if mode == Mode::Refresh || (!fresh && mode != Mode::Offline) {
            return None;
        }
        Some(Fetched {
            data: record.data,
            origin: if fresh { Origin::Cache } else { Origin::Stale },
            warning: None,
        })
    }

    async fn lock(&self) -> std::io::Result<File> {
        fs::create_dir_all(self.path.parent().expect("cache path includes directory"))?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.path.with_extension("lock"))?;
        let start = tokio::time::Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(fs::TryLockError::Error(e)) => return Err(e),
                Err(fs::TryLockError::WouldBlock) if start.elapsed().as_secs() >= 25 => {
                    return Err(std::io::ErrorKind::TimedOut.into());
                }
                Err(fs::TryLockError::WouldBlock) => {
                    tokio::time::sleep(std::time::Duration::from_millis(40)).await
                }
            }
        }
    }

    // Persist quota backoff across consecutive CLI invocations. A force refresh
    // bypasses cached values but still observes the server's retry window.
    fn cooldown(&self) -> Option<u64> {
        let until = fs::read_to_string(self.path.with_extension("retry"))
            .ok()?
            .parse::<i64>()
            .ok()?;
        let remaining = until.saturating_sub(Utc::now().timestamp());
        (1..=86_400)
            .contains(&remaining)
            .then_some(remaining as u64)
    }

    pub async fn fetch<F: Future<Output = Result<Snapshot>>>(
        &self,
        user: &str,
        mode: Mode,
        load: impl FnOnce() -> F,
    ) -> Result<Fetched> {
        if let Some(hit) = self.lookup(user, mode) {
            return Ok(hit);
        }
        if mode == Mode::Offline {
            return Err(FetchError::cache("No saved data for this profile"));
        }
        // Keep the handle alive across the request. A waiting caller checks the cache
        // again so simultaneous Fastfetch invocations share a successful refresh.
        let lock = self.lock().await;
        if let Err(e) = &lock
            && e.kind() == std::io::ErrorKind::TimedOut
        {
            return Err(FetchError::cache(
                "Another process is still refreshing this profile",
            ));
        }
        if let Some(hit) = self.lookup(user, mode) {
            return Ok(hit);
        }
        let loaded = if let Some(seconds) = self.cooldown() {
            Err(FetchError::RateLimited { seconds })
        } else {
            let result = load().await;
            if let Err(FetchError::RateLimited { seconds }) = &result
                && lock.is_ok()
            {
                let until = Utc::now().timestamp() + *seconds as i64;
                let _ = fs::write(self.path.with_extension("retry"), until.to_string());
            }
            result
        };
        let data = match loaded {
            Ok(data) if data.values.is_empty() => {
                return Err(FetchError::cache("No metrics returned"));
            }
            Ok(data) => data,
            Err(err) => {
                if mode == Mode::Normal
                    && self.ttl > 60
                    && err.transient()
                    && let Some(record) = self.read(user)
                {
                    return Ok(Fetched {
                        data: record.data,
                        origin: Origin::Stale,
                        warning: Some(err.to_string()),
                    });
                }
                return Err(err);
            }
        };
        if let Some(seconds) = data.backoff
            && lock.is_ok()
        {
            let until = Utc::now().timestamp() + seconds.min(86400) as i64;
            let _ = fs::write(self.path.with_extension("retry"), until.to_string());
        }
        let record = Record {
            user: user.to_owned(),
            timestamp: Utc::now().timestamp_millis(),
            data,
        };
        let warning = match &lock {
            Ok(_) => write_atomic(&self.path, &record)
                .err()
                .map(|e| e.to_string()),
            Err(e) => Some(format!("Cache unavailable: {e}")),
        };
        Ok(Fetched {
            data: record.data,
            origin: Origin::Live,
            warning,
        })
    }
}

fn write_atomic(path: &Path, record: &Record) -> Result<()> {
    let mut file = NamedTempFile::new_in(path.parent().expect("cache directory"))?;
    serde_json::to_writer(&mut file, record)?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    async fn rating() -> Result<Snapshot> {
        Ok(Snapshot::new(vec![(
            "rank",
            "legendary grandmaster".into(),
        )]))
    }

    #[tokio::test]
    async fn handles_spaces_expiration_wrong_accounts_and_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let mut cache = Cache {
            path: dir.path().join("test.json"),
            ttl: 600,
        };
        let user = "my profile";
        assert!(
            cache
                .fetch(user, Mode::Offline, || async { panic!() })
                .await
                .is_err()
        );
        cache.fetch(user, Mode::Normal, rating).await.unwrap();
        let hit = cache
            .fetch(user, Mode::Normal, || async { panic!() })
            .await
            .unwrap();
        assert_eq!(hit.data.values["rank"], "legendary grandmaster");
        assert_eq!(hit.origin, Origin::Cache);
        assert!(
            cache
                .fetch("other", Mode::Offline, || async { panic!() })
                .await
                .is_err()
        );
        cache.ttl = 0;
        assert_eq!(
            cache
                .fetch(user, Mode::Offline, || async { panic!() })
                .await
                .unwrap()
                .origin,
            Origin::Stale
        );
        fs::write(&cache.path, "{").unwrap();
        assert_eq!(
            cache
                .fetch(user, Mode::Normal, rating)
                .await
                .unwrap()
                .origin,
            Origin::Live
        );
    }

    #[tokio::test]
    async fn rate_limits_are_shared_and_only_normal_mode_uses_stale_data() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache {
            path: dir.path().join("rate.json"),
            ttl: 120,
        };
        cache.fetch("user", Mode::Normal, rating).await.unwrap();
        let mut saved = cache.read("user").unwrap();
        saved.timestamp -= 130_000;
        write_atomic(&cache.path, &saved).unwrap();
        let stale = cache
            .fetch("user", Mode::Normal, || async {
                Err(FetchError::RateLimited { seconds: 20 })
            })
            .await
            .unwrap();
        assert_eq!(stale.origin, Origin::Stale);
        assert!(matches!(
            cache
                .fetch("user", Mode::Refresh, || async { panic!() })
                .await,
            Err(FetchError::RateLimited { .. })
        ));
    }

    #[tokio::test]
    async fn simultaneous_misses_share_one_request() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache {
            path: dir.path().join("test.json"),
            ttl: 60,
        };
        let count = AtomicUsize::new(0);
        let tasks = (0..8).map(|_| {
            cache.fetch("user", Mode::Normal, || async {
                count.fetch_add(1, Ordering::Relaxed);
                tokio::time::sleep(std::time::Duration::from_millis(15)).await;
                rating().await
            })
        });
        futures_util::future::try_join_all(tasks).await.unwrap();
        assert_eq!(count.load(Ordering::Relaxed), 1);
    }
}
