//! Global profile ranking and contest rating are different LeetCode metrics.
use crate::{
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

const QUERY: &str = "query ($name: String!) { matchedUser(username: $name) { profile { ranking } } userContestRanking(username: $name) { rating } }";

#[derive(Deserialize)]
struct Response {
    data: Data,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Data {
    matched_user: Option<Profile>,
    user_contest_ranking: Option<Contest>,
}

#[derive(Deserialize)]
struct Profile {
    profile: Ranking,
}
#[derive(Deserialize)]
struct Ranking {
    ranking: Option<u64>,
}
#[derive(Deserialize)]
struct Contest {
    rating: f64,
}

fn stats(body: &str) -> Result<super::Stats> {
    let data = serde_json::from_str::<Response>(body)?.data;
    let profile = data
        .matched_user
        .ok_or_else(|| FetchError::api("LeetCode", "User not found"))?;
    let mut stats = Vec::new();
    if let Some(rank) = profile.profile.ranking {
        stats.push(("rank", rank.to_string()));
    }
    if let Some(contest) = data.user_contest_ranking {
        stats.push(("rating", contest.rating.round().to_string()));
    }
    Ok(stats)
}

pub fn fetch(metric: &str) -> Result<String> {
    super::cached("LeetCode", "lc", metric, &["rank", "rating"], |user| {
        stats(&http::graphql(
            "https://leetcode.com/graphql/",
            QUERY,
            user,
            None,
        )?)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_contest_does_not_hide_global_ranking() {
        let response =
            r#"{"data":{"matchedUser":{"profile":{"ranking":42}},"userContestRanking":null}}"#;
        assert_eq!(stats(response).unwrap(), [("rank", "42".into())]);
        assert!(stats(r#"{"data":{"matchedUser":null}}"#).is_err());
    }
}
