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
        let now = chrono::Utc::now().timestamp() as u64;
        let seconds = header("retry-after")
            .or_else(|| {
                let date = headers.get("retry-after")?.to_str().ok()?;
                let until = chrono::DateTime::parse_from_rfc2822(date).ok()?.timestamp();
                Some((until.max(0) as u64).saturating_sub(now))
            })
            .or_else(|| Some(header("x-ratelimit-reset")?.saturating_sub(now)))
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
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    #[test]
    fn profile_names_are_one_url_component() {
        assert_eq!(super::encode("foo-bar_1&a/b#"), "foo-bar_1%26a%2Fb%23");
    }

    // Exercise the same request and error paths as a provider without a remote API.
    fn fixture(replies: Vec<String>) -> (Client, String) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!(
            "http://{}/stats?key=private-value",
            server.local_addr().unwrap()
        );
        std::thread::spawn(move || {
            for reply in replies {
                let (mut conn, _) = server.accept().unwrap();
                conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                for line in BufReader::new(&conn).lines() {
                    if line.unwrap().is_empty() {
                        break;
                    }
                }
                write!(
                    conn,
                    "HTTP/1.1 {reply}\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
                )
                .unwrap();
            }
        });
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(4))
            .build()
            .unwrap();
        (client, url)
    }

    #[tokio::test]
    async fn retries_transient_status_and_redacts_credentials() {
        let (client, url) = fixture(vec![
            "503 Unavailable".into(),
            "200 OK".into(),
            "401 Unauthorized".into(),
        ]);
        let build = || client.get(&url);
        assert_eq!(request(build, None).await.unwrap(), "ok");
        let err = request(build, None).await.unwrap_err();
        assert!(!err.to_string().contains("private-value"));
        assert!(
            matches!(err, FetchError::Network(e) if e.status()==Some(StatusCode::UNAUTHORIZED) && e.url().is_none())
        );
    }

    #[tokio::test]
    async fn respects_both_retry_after_forms_and_github_quota() {
        let later = chrono::Utc::now() + chrono::Duration::minutes(10);
        let (client, url) = fixture(vec![
            "429 Slow Down\r\nRetry-After: 17".into(),
            format!(
                "429 Slow Down\r\nRetry-After: {}",
                later.format("%a, %d %b %Y %T GMT")
            ),
            format!(
                "403 Forbidden\r\nX-RateLimit-Remaining: 0\r\nX-RateLimit-Reset: {}",
                later.timestamp()
            ),
        ]);
        for expected in [17..=17, 570..=600, 570..=600] {
            let result = request(|| client.get(&url), None).await;
            assert!(
                matches!(result, Err(FetchError::RateLimited { seconds }) if expected.contains(&seconds)),
                "{result:?}"
            );
        }
    }
}
