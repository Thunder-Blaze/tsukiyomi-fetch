//! Shared paths relative to the user's home directory and network defaults.

pub const APP_USER_AGENT: &str = concat!("tsukiyomi-fetch/", env!("CARGO_PKG_VERSION"));
pub const CACHE_DIR: &str = ".cache/fastfetch/tsukiyomi";
pub const CONFIG_DIR: &str = ".config/fastfetch";
pub const CONFIG_FILE: &str = "tsukiyomi-fetch.conf";
pub const HTTP_TIMEOUT_SECONDS: u64 = 12;
pub const MAX_RETRIES: usize = 2;
