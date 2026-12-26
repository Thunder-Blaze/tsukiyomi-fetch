//! The presence bot returns plain text, including HTTP 404 for unknown IDs.
use crate::{
    config,
    error::{FetchError, Result},
    http,
};

fn status(body: &str) -> Result<String> {
    match body.trim().to_ascii_lowercase().as_str() {
        "online" => Ok("Online".into()),
        "idle" => Ok("Idle".into()),
        "dnd" | "donotdisturb" => Ok("DoNotDisturb".into()),
        "offline" | "invisible" => Ok("Offline".into()),
        "notfound" => Ok("NotFound".into()),
        _ => Err(FetchError::api("Discord", "Invalid presence response")),
    }
}

pub fn fetch(metric: &str) -> Result<String> {
    if metric != "status" {
        return Err(FetchError::invalid_param("Discord", metric));
    }
    let id = config::get_config_value("Discord")
        .ok_or_else(|| FetchError::config("Missing Discord ID. Run with --setup"))?;
    let url = format!(
        "https://tsukiyomi-bot.onrender.com/presences/{}",
        http::encode(&id)
    );
    match http::get(&url, None) {
        Err(FetchError::Network(e)) if e.status() == Some(reqwest::StatusCode::NOT_FOUND) => {
            Ok("NotFound".into())
        }
        result => status(&result?),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn normalizes_status_for_wrapper_icons() {
        assert_eq!(super::status("dnd\n").unwrap(), "DoNotDisturb");
        assert!(super::status("<html>Unavailable</html>").is_err());
    }
}
