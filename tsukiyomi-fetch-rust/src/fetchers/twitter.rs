//! X exposes public metrics directly in the username lookup.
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

pub fn fetch(metric: &str) -> Result<String> {
    super::cached("Twitter", "twitter", metric, &["followers"], |user| {
        let token = config::required_token("TWITTER")?;
        let username = http::encode(user.trim_start_matches('@'));
        let url =
            format!("https://api.x.com/2/users/by/username/{username}?user.fields=public_metrics");
        let response: Response = serde_json::from_str(&http::get(&url, Some(&token))?)?;
        Ok(vec![(
            "followers",
            response.data.public_metrics.followers_count.to_string(),
        )])
    })
}
