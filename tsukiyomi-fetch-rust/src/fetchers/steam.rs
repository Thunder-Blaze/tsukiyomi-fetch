//! Steam GetOwnedGames can omit the games array for an empty library.
use crate::{
    config,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Response {
    response: Library,
}
#[derive(Deserialize)]
struct Library {
    game_count: u64,
    games: Option<Vec<Game>>,
}
#[derive(Deserialize)]
struct Game {
    playtime_forever: u64,
}

fn stats(body: &str) -> Result<super::Stats> {
    let library = serde_json::from_str::<Response>(body)?.response;
    let games = library.games.unwrap_or_default();
    if games.len() as u64 != library.game_count {
        return Err(FetchError::api("Steam", "Incomplete game library"));
    }
    let minutes = games.iter().map(|g| g.playtime_forever).sum::<u64>();
    Ok(vec![
        ("total_games", library.game_count.to_string()),
        ("total_hours", format!("{:.2}", minutes as f64 / 60.0)),
    ])
}

pub fn fetch(metric: &str) -> Result<String> {
    super::cached(
        "Steam",
        "steam",
        metric,
        &["total_games", "total_hours"],
        |user| {
            let key = http::encode(&config::required_token("STEAM")?);
            let id = http::encode(user);
            let url = format!(
                "https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/?key={key}&steamid={id}&format=json"
            );
            stats(&http::get(&url, None)?)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_and_private_libraries_differ() {
        assert_eq!(
            stats(r#"{"response":{"game_count":0}}"#).unwrap()[1].1,
            "0.00"
        );
        assert!(stats(r#"{"response":{}}"#).is_err());
    }
}
