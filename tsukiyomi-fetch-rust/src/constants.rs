//! # Application Constants
//!
//! This file ontains all the constant values used throughout Tsukiyomi-Fetch.
//! These constants define configuration paths, HTTP settings, cache behavior,
//! and platform-specific icons for the wrapper mode.
//!
//! ## Organization
//!
//! Constants are organized into logical groups:
//! - **Application metadata**: User agent strings and version information
//! - **Cache settings**: TTL values and file paths for caching
//! - **Configuration**: Default directories and file names for config storage
//! - **HTTP settings**: Timeout values and retry limits for network requests
//! - **Platform icons**: Unicode icons for each supported platform in wrapper mode

/// User agent string sent with HTTP requests to identify the application
pub const APP_USER_AGENT: &str = concat!("tsukiyomi-fetch/", env!("CARGO_PKG_VERSION"));

pub const CACHE_DIR: &str = ".cache/fastfetch/tsukiyomi";

/// Directory path for configuration storage, relative to user's home directory
pub const CONFIG_DIR: &str = ".config/fastfetch";

/// Filename for the configuration file that stores user credentials
pub const CONFIG_FILE: &str = "tsukiyomi-fetch.conf";

/// HTTP request timeout in seconds
/// Requests that take longer than this will be cancelled
pub const HTTP_TIMEOUT_SECONDS: u64 = 12;

/// Maximum number of retry attempts for failed HTTP requests
pub const MAX_RETRIES: usize = 2;
