//! HTTP transport for the read-only profile requests.

use crate::{
    constants::{APP_USER_AGENT, HTTP_TIMEOUT_SECONDS, MAX_RETRIES},
    error::{FetchError, Result},
};
use once_cell::sync::Lazy;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::json;
use std::{thread, time::Duration};

static CLIENT: Lazy<Client> = Lazy::new(|| {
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

pub fn get(url: &str, token: Option<&str>) -> Result<String> {
    request(|| CLIENT.get(url), token)
}

pub fn get_with_headers(url: &str, headers: &[(&'static str, &str)]) -> Result<String> {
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
}

pub fn graphql(url: &str, query: &str, user: &str, token: Option<&str>) -> Result<String> {
    let payload = json!({"query": query, "variables": {"name": user}});
    request(|| CLIENT.post(url).json(&payload), token)
}

fn request(build: impl Fn() -> RequestBuilder, token: Option<&str>) -> Result<String> {
    for attempt in 0..=MAX_RETRIES {
        let mut req = build();
        if let Some(token) = token {
            req = req.bearer_auth(token);
        }
        let result = req
            .send()
            .and_then(|response| response.error_for_status()?.text());
        match result {
            Ok(body) => return Ok(body),
            Err(err) => {
                // Never retry rejected credentials, unknown users or rate limits.
                let retry = err.status().is_some_and(|s| s.is_server_error())
                    || err.is_body()
                    || (err.is_connect() && !err.is_timeout());
                if !retry || attempt == MAX_RETRIES {
                    // Some APIs place keys in the query string.
                    return Err(FetchError::Network(err.without_url()));
                }
            }
        }
        thread::sleep(Duration::from_millis(100 << attempt));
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
