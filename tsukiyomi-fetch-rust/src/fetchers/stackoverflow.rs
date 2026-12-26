//! A public Stack Exchange user lookup. Use the Stack Overflow user ID, not the network account ID.
use crate::{
    cache::Snapshot,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

// Immutable public Stack Exchange filter for items, backoff and the user fields below.
// Answer and question counts aren't included in the default filter.
const FILTER: &str = "!4VV8uw4oO)AslL1JBn3IeTzpJc3";

#[derive(Deserialize)]
struct Response {
    items: Vec<User>,
    backoff: Option<u64>,
}
#[derive(Deserialize)]
struct User {
    user_id: u64,
    reputation: u64,
    answer_count: u64,
    question_count: u64,
    view_count: u64,
    badge_counts: Badges,
}
#[derive(Deserialize)]
struct Badges {
    gold: u64,
    silver: u64,
    bronze: u64,
}

fn parse(body: &str, id: u64) -> Result<Snapshot> {
    let data: Response = serde_json::from_str(body)?;
    let user = data
        .items
        .into_iter()
        .find(|u| u.user_id == id)
        .ok_or_else(|| FetchError::api("Stack Overflow", "User not found"))?;
    let badges = user.badge_counts;
    let mut stats = Snapshot::new(vec![
        ("reputation", user.reputation.to_string()),
        ("answers", user.answer_count.to_string()),
        ("questions", user.question_count.to_string()),
        ("views", user.view_count.to_string()),
        ("gold", badges.gold.to_string()),
        ("silver", badges.silver.to_string()),
        ("bronze", badges.bronze.to_string()),
        (
            "badges",
            (badges.gold + badges.silver + badges.bronze).to_string(),
        ),
    ]);
    stats.backoff = data.backoff;
    Ok(stats)
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let id = user
        .parse::<u64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| {
            FetchError::config(
                "Stack Overflow needs the numeric ID from stackoverflow.com/users/<id>",
            )
        })?;
    let url = format!(
        "https://api.stackexchange.com/2.3/users/{id}?site=stackoverflow&filter={}",
        http::encode(FILTER)
    );
    parse(&http::get(&url, None).await?, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_user_id_and_totals_badges() {
        let json = r#"{"backoff":15,"items":[{"user_id":7,"reputation":15,"question_count":2,"answer_count":3,"view_count":1,
            "badge_counts":{"bronze":2,"silver":1,"gold":0}}]}"#;
        let stats = parse(json, 7).unwrap();
        assert_eq!(stats.values["badges"], "3");
        assert_eq!(stats.backoff, Some(15));
        assert!(parse(json, 8).is_err());
        assert!(parse(r#"{"items":[]}"#, 7).is_err());
    }
}
