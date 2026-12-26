//! Simkl reports duration in minutes and can omit empty categories.
use crate::{
    config,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

#[derive(Deserialize, Default)]
struct Media {
    #[serde(default)]
    total_mins: u64,
    completed: Option<Completed>,
}

#[derive(Deserialize)]
struct Completed {
    count: u64,
}

#[derive(Deserialize)]
struct Simkl {
    total_mins: u64,
    anime: Option<Media>,
    tv: Option<Media>,
    movies: Option<Media>,
}

fn stats(body: &str) -> Result<super::Stats> {
    let data: Simkl = serde_json::from_str(body)?;
    let mut stats = vec![("totalhours", (data.total_mins / 60).to_string())];
    for (hours, completed, media) in [
        ("anime_hours", "anime_completed", data.anime),
        ("tv_hours", "tv_completed", data.tv),
        ("movies_hours", "movies_completed", data.movies),
    ] {
        let media = media.unwrap_or_default();
        stats.push((hours, (media.total_mins / 60).to_string()));
        stats.push((
            completed,
            media.completed.map_or(0, |c| c.count).to_string(),
        ));
    }
    Ok(stats)
}

pub fn fetch(media: &str, stat: Option<&str>) -> Result<String> {
    let metric = if media == "totalhours" && stat.is_none() {
        media.to_string()
    } else {
        format!("{media}_{}", stat.unwrap_or("completed"))
    };
    let supported = [
        "totalhours",
        "anime_completed",
        "anime_hours",
        "movies_completed",
        "movies_hours",
        "tv_completed",
        "tv_hours",
    ];
    super::cached("Simkl", "sk", &metric, &supported, |user| {
        let id = user
            .parse::<u64>()
            .ok()
            .filter(|id| *id > 0)
            .ok_or_else(|| FetchError::config("Simkl requires a positive numeric user ID"))?;
        let client = http::encode(&config::required_token("SIMKL_CLIENT_ID")?);
        let version = env!("CARGO_PKG_VERSION");
        let url = format!(
            "https://api.simkl.com/users/{id}/stats?client_id={client}&app-name=tsukiyomi-fetch&app-version={version}"
        );
        stats(&http::get(&url, config::token("SIMKL_TOKEN").as_deref())?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn total_and_partial_categories() {
        let data =
            stats(r#"{"total_mins":179,"movies":{"total_mins":65,"completed":{"count":1}}}"#)
                .unwrap();
        assert!(data.contains(&("totalhours", "2".into())));
        assert!(data.contains(&("movies_completed", "1".into())));
        assert!(stats(r#"{"error":"client_id_failed"}"#).is_err());
    }
}
