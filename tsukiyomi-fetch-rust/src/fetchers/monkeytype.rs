//! Monkeytype can return several records per test length, one per set of options.
use crate::{
    cache::Snapshot,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Response {
    data: Profile,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    typing_stats: TypingStats,
    personal_bests: Option<Bests>,
    streak: Option<u64>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TypingStats {
    completed_tests: u64,
    time_typing: f64,
}
#[derive(Deserialize)]
struct Bests {
    #[serde(default)]
    time: BTreeMap<String, Vec<Record>>,
}
#[derive(Deserialize)]
struct Record {
    wpm: f64,
    acc: f64,
}

fn parse(body: &str) -> Result<Snapshot> {
    let profile = serde_json::from_str::<Response>(body)?.data;
    let mut values = vec![
        ("tests", profile.typing_stats.completed_tests.to_string()),
        (
            "hours",
            format!("{:.2}", profile.typing_stats.time_typing / 3600.0),
        ),
    ];
    if let Some(streak) = profile.streak {
        values.push(("streak", streak.to_string()));
    }
    if let Some(bests) = profile.personal_bests {
        for (duration, metric) in [
            ("15", "wpm15"),
            ("30", "wpm30"),
            ("60", "wpm60"),
            ("120", "wpm120"),
        ] {
            if let Some(best) = bests
                .time
                .get(duration)
                .and_then(|rows| rows.iter().max_by(|a, b| a.wpm.total_cmp(&b.wpm)))
            {
                values.push((metric, best.wpm.to_string()));
                if duration == "60" {
                    values.push(("wpm", best.wpm.to_string()));
                    values.push(("accuracy", best.acc.to_string()));
                }
            }
        }
    }
    Ok(Snapshot::new(values))
}

pub async fn load(user: &str) -> Result<Snapshot> {
    if user.starts_with('.') || user.contains('/') {
        return Err(FetchError::config("Invalid Monkeytype username"));
    }
    let url = format!(
        "https://api.monkeytype.com/users/{}/profile",
        http::encode(user)
    );
    parse(&http::get(&url, None).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accuracy_belongs_to_the_same_sixty_second_record() {
        let stats=parse(r#"{"data":{"typingStats":{"completedTests":3,"timeTyping":1800},"personalBests":{"time":{
            "60":[{"wpm":75.5,"acc":99},{"wpm":90.1,"acc":94.2}],"15":[{"wpm":100,"acc":98}]}}}}"#).unwrap();
        assert_eq!(stats.values["accuracy"], "94.2");
        assert_eq!(stats.values["wpm"], "90.1");
        assert_eq!(stats.values["wpm15"], "100");
        assert_eq!(stats.values["hours"], "0.50");
        assert!(parse(r#"{"message":"User not found"}"#).is_err());
    }
}
