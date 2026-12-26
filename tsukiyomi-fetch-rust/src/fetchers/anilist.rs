//! AniList GraphQL statistics and the most frequent anime genre.
use crate::{cache::Snapshot, config, error::Result, http};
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
struct Genre {
    genre: Option<String>,
}

#[derive(Deserialize)]
struct AnimeStats {
    #[serde(rename = "meanScore")]
    mean_score: f64,
    #[serde(rename = "minutesWatched")]
    minutes_watched: u64,
    genres: Vec<Genre>,
    count: u32,
    #[serde(rename = "episodesWatched")]
    episodes_watched: u32,
}

#[derive(Deserialize)]
struct MangaStats {
    #[serde(rename = "meanScore")]
    mean_score: f64,
    count: u32,
    #[serde(rename = "chaptersRead")]
    chapters_read: u32,
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let query = "query ($name: String) { User(name: $name) { statistics { anime { count episodesWatched minutesWatched meanScore genres(limit: 1, sort: [COUNT_DESC]) { genre } } manga { count chaptersRead meanScore } } } }";
    let body = http::graphql(
        "https://graphql.anilist.co",
        query,
        user,
        config::token("ANILIST").as_deref(),
    )
    .await?;
    parse(&body)
}

fn parse(body: &str) -> Result<Snapshot> {
    let response: AniListResponse = serde_json::from_str(body)?;
    let stats = response.data.user.statistics;
    let mut values = vec![
        ("anime_count", stats.anime.count.to_string()),
        ("episodes", stats.anime.episodes_watched.to_string()),
        ("manga_count", stats.manga.count.to_string()),
        ("chapters", stats.manga.chapters_read.to_string()),
        (
            "watch_hours",
            (stats.anime.minutes_watched / 60).to_string(),
        ),
        ("anime_score", stats.anime.mean_score.to_string()),
        ("manga_score", stats.manga.mean_score.to_string()),
    ];
    if let Some(genre) = stats.anime.genres.into_iter().find_map(|g| g.genre) {
        values.push(("favorite_genre", genre));
    }
    Ok(Snapshot::new(values))
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_zero_counts_and_omits_missing_genres() {
        let data=super::parse(r#"{"data":{"User":{"statistics":{
            "anime":{"count":1,"episodesWatched":4,"minutesWatched":119,"meanScore":81.3,"genres":[]},
            "manga":{"count":0,"chaptersRead":0,"meanScore":0}
        }}}}"#).unwrap();
        assert_eq!(data.values["watch_hours"], "1");
        assert_eq!(data.values["manga_count"], "0");
        assert!(!data.values.contains_key("favorite_genre"));
        assert!(super::parse(r#"{"data":{"User":null}}"#).is_err());
    }
}
