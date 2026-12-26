//! Public Reddit profiles may require an OAuth access token.
use crate::cache::Snapshot;
use crate::{
    config,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Response {
    data: Karma,
}
#[derive(Deserialize)]
struct Karma {
    link_karma: i64,
    comment_karma: i64,
    total_karma: Option<i64>,
    created_utc: Option<f64>,
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let name = http::encode(user);
    let body = if let Some(token) = config::token("REDDIT_TOKEN") {
        http::get(
            &format!("https://oauth.reddit.com/user/{name}/about"),
            Some(&token),
        )
        .await?
    } else {
        match http::get(
            &format!("https://www.reddit.com/user/{name}/about.json"),
            None,
        )
        .await
        {
            Err(FetchError::Network(e))
                if matches!(e.status().map(|s| s.as_u16()), Some(401 | 403)) =>
            {
                return Err(FetchError::config(
                    "Reddit rejected anonymous access. Set REDDIT_TOKEN to an OAuth access token",
                ));
            }
            result => result?,
        }
    };
    let data = serde_json::from_str::<Response>(&body)?.data;
    let mut stats = vec![
        ("link_karma", data.link_karma.to_string()),
        ("comment_karma", data.comment_karma.to_string()),
    ];
    if let Some(total) = data.total_karma {
        stats.push(("total_karma", total.to_string()));
    }
    if let Some(created) = data.created_utc {
        stats.push((
            "age_days",
            ((chrono::Utc::now().timestamp() - created as i64) / 86400).to_string(),
        ));
    }
    Ok(Snapshot::new(stats))
}

#[cfg(test)]
mod tests {
    #[test]
    fn supports_negative_karma() {
        let response: super::Response =
            serde_json::from_str(r#"{"data":{"comment_karma":-5,"link_karma":1}}"#).unwrap();
        assert_eq!(response.data.comment_karma, -5);
    }
}
