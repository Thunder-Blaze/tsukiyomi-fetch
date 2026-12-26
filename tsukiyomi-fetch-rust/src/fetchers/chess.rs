//! Chess.com publishes separate current and peak ratings for each time control.
use crate::{
    cache::Snapshot,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Rating {
    rating: u32,
}
#[derive(Deserialize)]
struct Control {
    last: Option<Rating>,
    best: Option<Rating>,
}
#[derive(Deserialize)]
struct Player {
    chess_rapid: Option<Control>,
    chess_blitz: Option<Control>,
    chess_bullet: Option<Control>,
    chess_daily: Option<Control>,
}

fn parse(body: &str) -> Result<Snapshot> {
    let player: Player = serde_json::from_str(body)?;
    let mut stats = Vec::new();
    for (current, peak, control) in [
        ("rapid", "rapid_best", player.chess_rapid),
        ("blitz", "blitz_best", player.chess_blitz),
        ("bullet", "bullet_best", player.chess_bullet),
        ("daily", "daily_best", player.chess_daily),
    ] {
        if let Some(control) = control {
            if let Some(last) = control.last {
                stats.push((current, last.rating.to_string()));
            }
            if let Some(best) = control.best {
                stats.push((peak, best.rating.to_string()));
            }
        }
    }
    if stats.is_empty() {
        return Err(FetchError::api("Chess.com", "No rated games available"));
    }
    Ok(Snapshot::new(stats))
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let username = http::encode(&user.to_ascii_lowercase());
    parse(
        &http::get(
            &format!("https://api.chess.com/pub/player/{username}/stats"),
            None,
        )
        .await?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supports_one_control_without_fabricating_the_others() {
        let data =
            parse(r#"{"chess_bullet":{"last":{"rating":1432},"best":{"rating":1510}}}"#).unwrap();
        assert_eq!(data.values["bullet"], "1432");
        assert_eq!(data.values["bullet_best"], "1510");
        assert!(!data.values.contains_key("blitz"));
        assert!(parse("{}").is_err());
    }
}
