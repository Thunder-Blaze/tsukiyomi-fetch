//! # Cache Management Module
//!
//! This module provides intelligent caching functionality for Tsukiyomi-Fetch to minimize
//! API calls and improve performance. The cache system stores fetched data with timestamps
//! and user context, automatically invalidating expired entries.
//!
//! ## Features
//!
//! - **Time-based expiration**: Cached entries automatically expire after a configurable TTL
//! - **User-aware caching**: Cache entries are tied to specific usernames to prevent data mixing
//! - **Multiple entry support**: Batch operations for saving multiple cache entries
//! - **Automatic cleanup**: Old entries are automatically removed when new ones are saved
//!
//! ## Cache Format
//!
//! Cache entries are stored in a simple text format:
//! ```text
//! <key> <value> <timestamp> <username>
//! ```
//!
//! The cache file is located at `~/.cache/fastfetch/tsukiyomi.cache` by default.

use crate::{
    constants,
    error::{FetchError, Result},
};
use chrono::Utc;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::PathBuf,
};

/// Cache time-to-live in seconds, loaded from constants
const TTL_SECS: i64 = constants::CACHE_TTL_SECONDS;

/// Represents a single cache entry with metadata.
///
/// Each cache entry contains the cached data along with metadata needed for
/// validation and user association. Entries are automatically timestamped
/// when created and can be validated against the configured TTL.
#[derive(Debug, Clone)]
pub struct CacheEntry {
    /// The cache key (e.g., "gh_repos", "cf_rating")
    pub key: String,
    /// The cached value as a string
    pub value: String,
    /// Unix timestamp when this entry was created
    pub timestamp: i64,
    /// Username associated with this cache entry
    pub username: String,
}

impl CacheEntry {
    /// Creates a new cache entry with the current timestamp.
    ///
    /// # Arguments
    ///
    /// * `key` - The cache key identifier
    /// * `value` - The value to cache
    /// * `username` - The username this entry belongs to
    ///
    /// # Returns
    ///
    /// A new `CacheEntry` with the current UTC timestamp
    pub fn new(key: String, value: String, username: String) -> Self {
        Self {
            key,
            value,
            timestamp: Utc::now().timestamp(),
            username,
        }
    }

    /// Parses a cache entry from a line in the cache file.
    ///
    /// Expected format: `<key> <value> <timestamp> <username>`
    ///
    /// # Arguments
    ///
    /// * `line` - A line from the cache file
    ///
    /// # Returns
    ///
    /// `Some(CacheEntry)` if the line is properly formatted, `None` otherwise
    pub fn from_line(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() == 4 {
            Some(Self {
                key: parts[0].to_string(),
                value: parts[1].to_string(),
                timestamp: parts[2].parse().ok()?,
                username: parts[3].to_string(),
            })
        } else {
            None
        }
    }

    /// Checks if this cache entry is still valid based on TTL.
    ///
    /// # Returns
    ///
    /// `true` if the entry is within the TTL window, `false` if expired
    pub fn is_valid(&self) -> bool {
        (0..TTL_SECS).contains(&Utc::now().timestamp().saturating_sub(self.timestamp))
    }

    /// Converts this cache entry to a line format for file storage.
    ///
    /// # Returns
    ///
    /// A formatted string ready to be written to the cache file
    pub fn to_line(&self) -> String {
        format!(
            "{} {} {} {}",
            self.key, self.value, self.timestamp, self.username
        )
    }
}

/// Returns the full path to the cache file.
///
/// The cache file is located at `~/.cache/fastfetch/tsukiyomi.cache`.
///
/// # Returns
///
/// `Ok(PathBuf)` with the cache file path, or `Err(FetchError)` if the home
/// directory cannot be determined.
fn cache_path() -> Result<PathBuf> {
    Ok(crate::config::home_dir()?
        .join(constants::CACHE_DIR)
        .join(constants::CACHE_FILE))
}

/// Ensures the cache directory exists, creating it if necessary.
///
/// This function creates the full directory path to the cache file location
/// if it doesn't already exist.
///
/// # Returns
///
/// `Ok(())` if the directory exists or was created successfully,
/// `Err(FetchError)` if directory creation fails.
fn ensure_cache_dir() -> Result<()> {
    let path = cache_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| FetchError::cache(format!("Failed to create cache directory: {}", e)))?;
    }
    Ok(())
}

/// Retrieves a cached value for the given key and username.
///
/// This function searches the cache file for a valid entry matching the provided
/// key and username. It performs validation to ensure:
/// - The entry belongs to the correct user
/// - The entry hasn't expired based on TTL
///
/// The search is performed in reverse order (most recent first) for better performance.
///
/// # Arguments
///
/// * `key` - The cache key to look up (e.g., "gh_repos")
/// * `username` - The username to match against
///
/// # Returns
///
/// * `Ok(Some(String))` - Cached value if found and valid
/// * `Ok(None)` - No valid cache entry found (expired, wrong user, or doesn't exist)
/// * `Err(FetchError)` - I/O error reading the cache file
pub fn get_cached(key: &str, username: &str) -> Result<Option<String>> {
    let path = cache_path()?;
    let file = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return Ok(None), // Cache file doesn't exist yet
    };

    let reader = BufReader::new(file);
    let lines = reader.lines().collect::<std::io::Result<Vec<_>>>()?;
    Ok(lines
        .iter()
        .rev()
        .filter_map(|line| CacheEntry::from_line(line))
        .find(|entry| entry.key == key)
        .filter(|entry| entry.username == username && entry.is_valid())
        .map(|entry| entry.value))
}

/// Save all metrics returned by a single request.
pub fn save_multiple_cache(entries: &[(String, String)], username: &str) -> Result<()> {
    ensure_cache_dir()?;
    let path = cache_path()?;

    let existing_lines = if path.exists() {
        let file = File::open(&path)?;
        BufReader::new(file)
            .lines()
            .collect::<std::io::Result<Vec<_>>>()?
            .into_iter()
            .filter(|line| {
                if let Some(entry) = CacheEntry::from_line(line) {
                    // Remove any existing entry for keys we're about to save (regardless of username)
                    !entries.iter().any(|(key, _)| entry.key == *key)
                } else {
                    true
                }
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let mut file = File::create(&path)
        .map_err(|e| FetchError::cache(format!("Failed to create cache file: {}", e)))?;

    for line in existing_lines {
        writeln!(file, "{}", line)?;
    }

    for (key, value) in entries {
        let entry = CacheEntry::new(key.clone(), value.clone(), username.to_string());
        writeln!(file, "{}", entry.to_line())?;
    }

    Ok(())
}
