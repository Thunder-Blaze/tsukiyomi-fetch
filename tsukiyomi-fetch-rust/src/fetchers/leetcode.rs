//! Global profile ranking and contest rating are different LeetCode metrics.
use crate::{
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

const QUERY: &str = "query ($name: String!) { matchedUser(username: $name) { profile { ranking } submitStats { acSubmissionNum { difficulty count submissions } totalSubmissionNum { difficulty count submissions } } } userContestRanking(username: $name) { rating topPercentage attendedContestsCount } }";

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
    #[serde(rename = "submitStats")]
    submissions: Option<Submissions>,
}
#[derive(Deserialize)]
struct Submissions {
    #[serde(rename = "acSubmissionNum")]
    accepted: Vec<Bucket>,
    #[serde(rename = "totalSubmissionNum")]
    total: Vec<Bucket>,
}
#[derive(Deserialize)]
struct Bucket {
    difficulty: String,
    count: u64,
    submissions: u64,
}
#[derive(Deserialize)]
struct Ranking {
    ranking: Option<u64>,
}
#[derive(Deserialize)]
struct Contest {
    rating: f64,
    #[serde(rename = "topPercentage")]
    top: Option<f64>,
    #[serde(rename = "attendedContestsCount")]
    contests: Option<u64>,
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
    if let Some(submissions) = profile.submissions {
        for item in &submissions.accepted {
            let metric = match item.difficulty.as_str() {
                "All" => "solved",
                "Easy" => "easy",
                "Medium" => "medium",
                "Hard" => "hard",
                _ => continue,
            };
            stats.push((metric, item.count.to_string()));
            if metric == "solved"
                && let Some(total) = submissions
                    .total
                    .iter()
                    .find(|b| b.difficulty == "All" && b.submissions > 0)
            {
                stats.push((
                    "acceptance",
                    format!(
                        "{:.2}",
                        100.0 * item.submissions as f64 / total.submissions as f64
                    ),
                ));
            }
        }
    }
    if let Some(contest) = data.user_contest_ranking {
        if let Some(top) = contest.top {
            stats.push(("top_percent", top.to_string()));
        }
        if let Some(n) = contest.contests {
            stats.push(("contests", n.to_string()));
        }
        stats.push(("rating", contest.rating.round().to_string()));
    }
    Ok(stats)
}

use crate::cache::Snapshot;

pub fn load(user: &str) -> Result<Snapshot> {
    stats(&http::graphql(
        "https://leetcode.com/graphql/",
        QUERY,
        user,
        None,
    )?)
    .map(Snapshot::new)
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

    #[test]
    fn acceptance_uses_submission_counts_and_buckets_by_name() {
        let data = stats(r#"{"data":{"matchedUser":{"profile":{"ranking":30},"submitStats":{
        "acSubmissionNum":[{"difficulty":"Hard","count":2,"submissions":3},{"difficulty":"All","count":4,"submissions":7}],
        "totalSubmissionNum":[{"difficulty":"All","count":5,"submissions":10}]}}}}"#).unwrap();
        assert!(data.contains(&("acceptance", "70.00".into())));
        assert!(data.contains(&("hard", "2".into())));
    }
}
