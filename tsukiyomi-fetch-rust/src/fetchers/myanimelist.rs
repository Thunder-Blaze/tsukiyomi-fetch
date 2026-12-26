//! MyAnimeList statistics from Jikan, with a public profile fallback.
use crate::cache::Snapshot;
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
    watching: u32,
    dropped: u32,
    plan_to_watch: u32,
    mean_score: f64,
    days_watched: f32,
    episodes_watched: u32,
    total_entries: u32,
    completed: u32,
}

#[derive(Deserialize)]
struct MangaStats {
    reading: u32,
    dropped: u32,
    plan_to_read: u32,
    mean_score: f64,
    days_read: f32,
    chapters_read: u32,
    volumes_read: u32,
    total_entries: u32,
    completed: u32,
}

fn jikan(body: &str) -> Result<super::Stats> {
    let data = serde_json::from_str::<MALStats>(body)?.data;
    Ok(vec![
        ("anime_watching", data.anime.watching.to_string()),
        ("anime_dropped", data.anime.dropped.to_string()),
        ("anime_planned", data.anime.plan_to_watch.to_string()),
        ("anime_score", data.anime.mean_score.to_string()),
        ("manga_reading", data.manga.reading.to_string()),
        ("manga_dropped", data.manga.dropped.to_string()),
        ("manga_planned", data.manga.plan_to_read.to_string()),
        ("manga_score", data.manga.mean_score.to_string()),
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
        r">(Watching|Reading|Dropped|Plan to Watch|Plan to Read|Mean Score:|Days:|Total Entries|Completed|Episodes|Chapters|Volumes)\s*</(?:span|a)>\s*(?:<span[^>]*>)?\s*([0-9][0-9,.]*)",
    )?;
    let mut stats = Vec::new();
    for found in section.captures_iter(html) {
        let tail = &html[found.get(0).unwrap().end()..];
        let block = section.split(tail).next().unwrap_or_default();
        for item in value.captures_iter(block) {
            let key = match (&found[1], &item[1]) {
                ("anime", "Watching") => "anime_watching",
                ("anime", "Dropped") => "anime_dropped",
                ("anime", "Plan to Watch") => "anime_planned",
                ("anime", "Mean Score:") => "anime_score",
                ("manga", "Reading") => "manga_reading",
                ("manga", "Dropped") => "manga_dropped",
                ("manga", "Plan to Read") => "manga_planned",
                ("manga", "Mean Score:") => "manga_score",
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

pub async fn load(user: &str) -> Result<Snapshot> {
    let name = http::encode(user);
    let url = format!("https://api.jikan.moe/v4/users/{name}/statistics");
    if let Ok(stats) = http::get(&url, None).await.and_then(|body| jikan(&body)) {
        return Ok(Snapshot::new(stats));
    }
    let url = format!("https://myanimelist.net/profile/{name}");
    Ok(Snapshot::new(profile(&http::get(&url, None).await?)?).with_note("Public profile fallback"))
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
