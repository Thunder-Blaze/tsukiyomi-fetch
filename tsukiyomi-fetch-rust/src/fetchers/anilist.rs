//! # AniList Statistics Fetcher
//!
//! This module handles fetching user statistics from the AniList API.
//! AniList is a social networking and cataloguing platform for anime and manga.
//! It uses GraphQL for its API, requiring more complex query structures.
//!
//! ## Supported Parameters
//!
//! - `anime_count`: Total anime entries in the user's list
//! - `manga_count`: Total manga entries in the user's list
//! - `episodes`: Total episodes watched across all anime
//! - `chapters`: Total chapters read across all manga
//!
//! ## Configuration
//!
//! Requires an AniList username to be set in the configuration file.
//! The AniList API is public and doesn't require authentication for basic
//! user statistics.
//!
//! ## API Details
//!
//! Uses the AniList GraphQL API: `https://graphql.anilist.co`
//! Queries user statistics including media list counts and consumption totals.

use crate::{config, error::Result, http};
use serde::Deserialize;

/// AniList GraphQL response wrapper
#[derive(Deserialize)]
struct AniListResponse {
    /// GraphQL data payload
    data: AniListData,
}

/// AniList data container
#[derive(Deserialize)]
struct AniListData {
    /// User information object
    #[serde(rename = "User")]
    user: AniListUser,
}

/// AniList user statistics structure
#[derive(Deserialize)]
struct AniListUser {
    statistics: AniStats,
}

#[derive(Deserialize)]
struct AniStats {
    anime: AnimeStats,
    manga: MangaStats,
}

#[derive(Deserialize)]
struct AnimeStats {
    count: u32,
    #[serde(rename = "episodesWatched")]
    episodes_watched: u32,
}

#[derive(Deserialize)]
struct MangaStats {
    count: u32,
    #[serde(rename = "chaptersRead")]
    chapters_read: u32,
}

pub fn fetch(metric: &str) -> Result<String> {
    super::cached(
        "AniList",
        "al",
        metric,
        &["anime_count", "episodes", "manga_count", "chapters"],
        |user| {
            let query = "query ($name: String) { User(name: $name) { statistics { anime { count episodesWatched } manga { count chaptersRead } } } }";
            let body = http::graphql(
                "https://graphql.anilist.co",
                query,
                user,
                config::token("ANILIST").as_deref(),
            )?;
            let response: AniListResponse = serde_json::from_str(&body)?;
            let stats = response.data.user.statistics;
            Ok(vec![
                ("anime_count", stats.anime.count.to_string()),
                ("episodes", stats.anime.episodes_watched.to_string()),
                ("manga_count", stats.manga.count.to_string()),
                ("chapters", stats.manga.chapters_read.to_string()),
            ])
        },
    )
}
