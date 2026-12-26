//! Seven-day WakaTime statistics. Only the configured account's aggregate values are cached.
use crate::{
    cache::Snapshot,
    config,
    error::{FetchError, Result},
    http,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;

#[derive(Deserialize)]
struct Response {
    data: Stats,
}
#[derive(Deserialize)]
struct Stats {
    total_seconds: f64,
    daily_average: Option<f64>,
    is_up_to_date: Option<bool>,
    languages: Option<Vec<Category>>,
    editors: Option<Vec<Category>>,
}
#[derive(Deserialize)]
struct Category {
    name: String,
    total_seconds: f64,
}

fn parse(body: &str) -> Result<Snapshot> {
    let data = serde_json::from_str::<Response>(body)?.data;
    if data.total_seconds < 0.0 {
        return Err(FetchError::api("WakaTime", "Invalid coding time"));
    }
    let mut stats = vec![
        ("hours", format!("{:.2}", data.total_seconds / 3600.0)),
        ("seconds", data.total_seconds.round().to_string()),
    ];
    if let Some(avg) = data.daily_average {
        stats.push(("daily_hours", format!("{:.2}", avg / 3600.0)));
    }
    for (metric, items) in [("language", data.languages), ("editor", data.editors)] {
        if let Some(best) = items
            .into_iter()
            .flatten()
            .max_by(|a, b| a.total_seconds.total_cmp(&b.total_seconds))
        {
            stats.push((metric, best.name));
        }
    }
    let result = Snapshot::new(stats);
    Ok(if data.is_up_to_date == Some(false) {
        result.with_note("WakaTime is recalculating these statistics")
    } else {
        result
    })
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let key = config::required_token("WAKATIME_API_KEY")?;
    // WakaTime's documented Basic value encodes the key alone, without a trailing colon.
    let auth = format!("Basic {}", STANDARD.encode(key));
    let url = format!(
        "https://wakatime.com/api/v1/users/{}/stats/last_7_days",
        http::encode(user)
    );
    parse(&http::get_with_headers(&url, &[("Authorization", &auth)]).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_unordered_languages_and_private_editor_data() {
        let data=parse(r#"{"data":{"total_seconds":5400.1,"daily_average":900,"is_up_to_date":false,
            "languages":[{"name":"C","total_seconds":10},{"name":"Rust","total_seconds":5390.1}]}}"#).unwrap();
        assert_eq!(data.values["hours"], "1.50");
        assert_eq!(data.values["daily_hours"], "0.25");
        assert_eq!(data.values["language"], "Rust");
        assert!(!data.values.contains_key("editor"));
        assert!(data.note.is_some());
        assert!(parse(r#"{"error":"Unauthorized"}"#).is_err());
    }
}
