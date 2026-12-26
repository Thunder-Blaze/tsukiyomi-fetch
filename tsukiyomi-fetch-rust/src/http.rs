//! One client per process. Retry only transient errors for these read-only queries.
use crate::{
    constants::{APP_USER_AGENT, HTTP_TIMEOUT_SECONDS, MAX_RETRIES},
    error::{FetchError, Result},
};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::{Client, RequestBuilder, StatusCode};
use serde_json::json;
use std::{sync::LazyLock, time::Duration};

static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .user_agent(APP_USER_AGENT)
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(HTTP_TIMEOUT_SECONDS))
        .build()
        .expect("Failed to create HTTP client")
});

pub fn encode(value: &str) -> String {
    const ESCAPE: &percent_encoding::AsciiSet =
        &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.');
    utf8_percent_encode(value, ESCAPE).to_string()
}

pub async fn get(url: &str, token: Option<&str>) -> Result<String> {
    request(|| CLIENT.get(url), token).await
}

pub async fn get_with_headers(url: &str, headers: &[(&'static str, &str)]) -> Result<String> {
    request(
        || {
            let mut req = CLIENT.get(url);
            for &(key, value) in headers {
                req = req.header(key, value);
            }
            req
        },
        None,
    )
    .await
}

pub async fn graphql(url: &str, query: &str, user: &str, token: Option<&str>) -> Result<String> {
    let payload = json!({"query": query, "variables": {"name": user}});
    request(|| CLIENT.post(url).json(&payload), token).await
}

async fn send(req: RequestBuilder) -> Result<String> {
    let response = req.send().await.map_err(reqwest::Error::without_url)?;
    let headers = response.headers();
    let header = |key: &str| headers.get(key)?.to_str().ok()?.parse::<u64>().ok();
    let quota_exhausted =
        response.status() == StatusCode::FORBIDDEN && header("x-ratelimit-remaining") == Some(0);
    if quota_exhausted || response.status() == StatusCode::TOO_MANY_REQUESTS {
        let seconds = header("retry-after")
            .or_else(|| {
                Some(
                    header("x-ratelimit-reset")?
                        .saturating_sub(chrono::Utc::now().timestamp() as u64),
                )
            })
            .unwrap_or(60)
            .clamp(1, 86_400);
        return Err(FetchError::RateLimited { seconds });
    }
    // API keys can be part of the URL. Never include one in diagnostics.
    let response = response
        .error_for_status()
        .map_err(reqwest::Error::without_url)?;
    Ok(response.text().await.map_err(reqwest::Error::without_url)?)
}

async fn request(build: impl Fn() -> RequestBuilder, token: Option<&str>) -> Result<String> {
    for attempt in 0..=MAX_RETRIES {
        let mut req = build();
        if let Some(token) = token {
            req = req.bearer_auth(token);
        }
        match send(req).await {
            Err(FetchError::Network(err))
                if attempt < MAX_RETRIES
                    && (err.status().is_some_and(|s| s.is_server_error())
                        || err.is_body()
                        || (err.is_connect() && !err.is_timeout())) =>
            {
                tokio::time::sleep(Duration::from_millis(150 << attempt)).await;
            }
            other => return other,
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    #[test]
    fn profile_names_are_one_url_component() {
        assert_eq!(super::encode("foo-bar_1&a/b#"), "foo-bar_1%26a%2Fb%23");
    }
}
