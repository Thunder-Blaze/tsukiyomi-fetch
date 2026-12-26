//! The presence bot returns plain text, including HTTP 404 for unknown IDs.
use crate::cache::Snapshot;
use crate::{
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

pub async fn load(user: &str) -> Result<Snapshot> {
    let url = format!(
        "https://tsukiyomi-bot.onrender.com/presences/{}",
        http::encode(user)
    );
    let state = match http::get(&url, None).await {
        Err(FetchError::Network(e)) if e.status() == Some(reqwest::StatusCode::NOT_FOUND) => {
            "NotFound".into()
        }
        result => status(&result?)?,
    };
    let unknown = state == "NotFound";
    let snapshot = Snapshot::new(vec![("status", state)]);
    Ok(if unknown {
        snapshot.with_note("Discord bot does not track this user")
    } else {
        snapshot
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn normalizes_status_for_wrapper_icons() {
        assert_eq!(super::status("dnd\n").unwrap(), "DoNotDisturb");
        assert!(super::status("<html>Unavailable</html>").is_err());
    }
}
