//! # Codeforces Statistics Fetcher
//!
//! This module handles fetching user statistics from the Codeforces API.
//! Codeforces is a competitive programming platform where users participate
//! in contests and solve algorithmic problems.
//!
//! ## Supported Parameters
//!
//! - `rating`: Current contest rating of the user
//! - `maxrating`: Maximum rating ever achieved by the user
//!
//! ## Configuration
//!
//! Requires a Codeforces handle (username) to be set in the configuration file.
//! The Codeforces API is public and doesn't require authentication for basic
//! user information.
//!
//! ## API Endpoint
//!
//! Uses the official Codeforces API: `https://codeforces.com/api/user.info?handles={username}`
//!
//! ## Rating System
//!
//! Codeforces uses a rating system similar to chess ratings:
//! - Newbie: 0-1199 (gray)
//! - Pupil: 1200-1399 (green)
//! - Specialist: 1400-1599 (cyan)
//! - Expert: 1600-1899 (blue)
//! - Candidate Master: 1900-2099 (violet)
//! - Master: 2100-2299 (orange)
//! - International Master: 2300-2399 (orange)
//! - Grandmaster: 2400-2999 (red)
//! - International Grandmaster: 3000+ (red)

use crate::cache::Snapshot;
use crate::{
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

/// Codeforces API response wrapper
#[derive(Deserialize)]
struct CFApi {
    /// API response status ("OK" or "FAILED")
    status: String,
    /// Array of user objects (should contain exactly one user)
    #[serde(default)]
    result: Vec<CFUser>,
}

/// Codeforces user information structure
#[derive(Deserialize)]
struct CFUser {
    /// Current contest rating (None if user hasn't participated in rated contests)
    rating: Option<i32>,
    rank: Option<String>,
    #[serde(rename = "maxRank")]
    max_rank: Option<String>,
    /// Maximum rating ever achieved (None if user hasn't participated in rated contests)
    #[serde(rename = "maxRating")]
    max_rating: Option<i32>,
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let url = format!(
        "https://codeforces.com/api/user.info?handles={}",
        http::encode(user)
    );
    let response: CFApi = serde_json::from_str(&http::get(&url, None).await?)?;
    let info = response
        .result
        .first()
        .filter(|_| response.status == "OK")
        .ok_or_else(|| FetchError::api("Codeforces", "No user data"))?;
    let rating = |value: Option<i32>| value.map_or_else(|| "Unrated".into(), |r| r.to_string());
    Ok(Snapshot::new(vec![
        (
            "rank",
            info.rank.clone().unwrap_or_else(|| "Unrated".into()),
        ),
        (
            "maxrank",
            info.max_rank.clone().unwrap_or_else(|| "Unrated".into()),
        ),
        ("rating", rating(info.rating)),
        ("maxrating", rating(info.max_rating)),
    ]))
}
