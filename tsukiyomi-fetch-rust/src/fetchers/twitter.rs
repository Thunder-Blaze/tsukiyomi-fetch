//! X exposes public metrics directly in the username lookup.
use crate::cache::Snapshot;
use crate::{config, error::Result, http};
use serde::Deserialize;

#[derive(Deserialize)]
struct Response {
    data: Profile,
}
#[derive(Deserialize)]
struct Profile {
    public_metrics: Metrics,
}
#[derive(Deserialize)]
struct Metrics {
    followers_count: u64,
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let token = config::required_token("TWITTER")?;
    let username = http::encode(user.trim_start_matches('@'));
    let url =
        format!("https://api.x.com/2/users/by/username/{username}?user.fields=public_metrics");
    parse(&http::get(&url, Some(&token)).await?)
}

fn parse(body: &str) -> Result<Snapshot> {
    let response: Response = serde_json::from_str(body)?;
    Ok(Snapshot::new(vec![(
        "followers",
        response.data.public_metrics.followers_count.to_string(),
    )]))
}

#[cfg(test)]
mod tests {
    #[test]
    fn distinguishes_zero_followers_from_a_missing_profile() {
        let response =
            super::parse(r#"{"data":{"public_metrics":{"followers_count":0}}}"#).unwrap();
        assert_eq!(response.values["followers"], "0");
        assert!(super::parse(r#"{"errors":[{"detail":"user not found"}]}"#).is_err());
    }
}
