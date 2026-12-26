pub mod anilist;
pub mod codechef;
pub mod codeforces;
pub mod discord;
pub mod github;
pub mod instagram;
pub mod leetcode;
pub mod myanimelist;
pub mod reddit;
pub mod simkl;
pub mod steam;
pub mod twitter;

use crate::{
    cache, config,
    error::{FetchError, Result},
};

type Stats = Vec<(&'static str, String)>;

/// Check only the requested metric. Store related values together after a successful fetch.
fn cached(
    platform: &str,
    prefix: &str,
    metric: &str,
    supported: &[&str],
    load: impl FnOnce(&str) -> Result<Stats>,
) -> Result<String> {
    if !supported.contains(&metric) {
        return Err(FetchError::invalid_param(platform, metric));
    }
    let user = config::get_config_value(platform).ok_or_else(|| {
        FetchError::config(format!(
            "Missing {platform} username or ID. Run with --setup"
        ))
    })?;
    let key = format!("{prefix}_{metric}");
    if let Ok(Some(value)) = cache::get_cached(&key, &user) {
        return Ok(value);
    }
    let stats = load(&user)?;
    let value = stats
        .iter()
        .find(|(name, _)| *name == metric)
        .ok_or_else(|| FetchError::api(platform, format!("No {metric} available")))?;
    let entries: Vec<_> = stats
        .iter()
        .map(|(name, value)| (format!("{prefix}_{name}"), value.clone()))
        .collect();
    // A read-only cache must not hide a successful response.
    let _ = cache::save_multiple_cache(&entries, &user);
    Ok(value.1.clone())
}
