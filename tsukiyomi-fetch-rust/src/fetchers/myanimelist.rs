//! MyAnimeList statistics from Jikan, with a public profile fallback.
use crate::{
    error::{FetchError, Result},
    http,
};
use regex::Regex;
use serde::Deserialize;

#[derive(Deserialize)]
struct MALStats {
    data: UserStats,
}

#[derive(Deserialize)]
struct UserStats {
    anime: AnimeStats,
    manga: MangaStats,
}

#[derive(Deserialize)]
struct AnimeStats {
    days_watched: f32,
    episodes_watched: u32,
    total_entries: u32,
    completed: u32,
}

#[derive(Deserialize)]
struct MangaStats {
    days_read: f32,
    chapters_read: u32,
    volumes_read: u32,
    total_entries: u32,
    completed: u32,
}

const METRICS: &[&str] = &[
    "anime_days",
    "anime_episodes",
    "anime_total",
    "anime_completed",
    "manga_days",
    "manga_chapters",
    "manga_volumes",
    "manga_total",
    "manga_completed",
];

fn jikan(body: &str) -> Result<super::Stats> {
    let data = serde_json::from_str::<MALStats>(body)?.data;
    Ok(vec![
        ("anime_days", data.anime.days_watched.to_string()),
        ("anime_episodes", data.anime.episodes_watched.to_string()),
        ("anime_total", data.anime.total_entries.to_string()),
        ("anime_completed", data.anime.completed.to_string()),
        ("manga_days", data.manga.days_read.to_string()),
        ("manga_chapters", data.manga.chapters_read.to_string()),
        ("manga_volumes", data.manga.volumes_read.to_string()),
        ("manga_total", data.manga.total_entries.to_string()),
        ("manga_completed", data.manga.completed.to_string()),
    ])
}

fn profile(html: &str) -> Result<super::Stats> {
    let section = Regex::new(r#"<div\s+class="stats (anime|manga)">"#)?;
    let value = Regex::new(
        r">(Days:|Total Entries|Completed|Episodes|Chapters|Volumes)\s*</(?:span|a)>\s*(?:<span[^>]*>)?\s*([0-9][0-9,.]*)",
    )?;
    let mut stats = Vec::new();
    for found in section.captures_iter(html) {
        let tail = &html[found.get(0).unwrap().end()..];
        let block = section.split(tail).next().unwrap_or_default();
        for item in value.captures_iter(block) {
            let key = match (&found[1], &item[1]) {
                ("anime", "Days:") => "anime_days",
                ("anime", "Total Entries") => "anime_total",
                ("anime", "Completed") => "anime_completed",
                ("anime", "Episodes") => "anime_episodes",
                ("manga", "Days:") => "manga_days",
                ("manga", "Total Entries") => "manga_total",
                ("manga", "Completed") => "manga_completed",
                ("manga", "Chapters") => "manga_chapters",
                ("manga", "Volumes") => "manga_volumes",
                _ => continue,
            };
            stats.push((key, item[2].replace(',', "")));
        }
    }
    if stats.is_empty() {
        return Err(FetchError::api("MyAnimeList", "No public statistics found"));
    }
    Ok(stats)
}

pub fn fetch(metric: &str) -> Result<String> {
    let metric = match metric {
        "anime_count" => "anime_total",
        "manga_count" => "manga_total",
        other => other,
    };
    super::cached("MyAnimeList", "mal", metric, METRICS, |user| {
        let name = http::encode(user);
        let url = format!("https://api.jikan.moe/v4/users/{name}/statistics");
        http::get(&url, None)
            .and_then(|body| jikan(&body))
            .or_else(|_| {
                let url = format!("https://myanimelist.net/profile/{name}");
                profile(&http::get(&url, None)?)
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_separates_anime_and_manga() {
        let html = r#"<div class="stats anime"><span>Days: </span>12.5<span>Episodes</span><span>1,250</span>
            <div class="stats manga"><a>Completed</a><span>7</span>"#;
        assert_eq!(
            profile(html).unwrap(),
            [
                ("anime_days", "12.5".into()),
                ("anime_episodes", "1250".into()),
                ("manga_completed", "7".into())
            ]
        );
    }
}
