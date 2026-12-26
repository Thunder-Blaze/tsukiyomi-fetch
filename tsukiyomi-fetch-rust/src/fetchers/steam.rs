//! Steam GetOwnedGames can omit the games array for an empty library.
use crate::cache::Snapshot;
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

pub async fn load(user: &str) -> Result<Snapshot> {
    let key = http::encode(&config::required_token("STEAM")?);
    let id = http::encode(user);
    let url = format!(
        "https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/?key={key}&steamid={id}&format=json"
    );
    stats(&http::get(&url, None).await?).map(Snapshot::new)
}

#[derive(Deserialize)]
struct Level {
    response: LevelData,
}
#[derive(Deserialize)]
struct LevelData {
    player_level: u32,
}

pub async fn level(user: &str) -> Result<Snapshot> {
    let key = http::encode(&config::required_token("STEAM")?);
    let id = http::encode(user);
    let url = format!(
        "https://api.steampowered.com/IPlayerService/GetSteamLevel/v1/?key={key}&steamid={id}"
    );
    let data: Level = serde_json::from_str(&http::get(&url, None).await?)?;
    Ok(Snapshot::new(vec![(
        "level",
        data.response.player_level.to_string(),
    )]))
}

#[derive(Deserialize)]
struct Recent {
    response: RecentGames,
}
#[derive(Deserialize)]
struct RecentGames {
    total_count: u32,
    games: Option<Vec<RecentGame>>,
}
#[derive(Deserialize)]
struct RecentGame {
    name: String,
    playtime_2weeks: u64,
}

pub async fn recent(user: &str) -> Result<Snapshot> {
    let key = http::encode(&config::required_token("STEAM")?);
    let id = http::encode(user);
    let url = format!(
        "https://api.steampowered.com/IPlayerService/GetRecentlyPlayedGames/v1/?key={key}&steamid={id}"
    );
    let data: Recent = serde_json::from_str(&http::get(&url, None).await?)?;
    let games = data.response.games.unwrap_or_default();
    let mut stats = vec![("recent_games", data.response.total_count.to_string())];
    if let Some(game) = games.iter().max_by_key(|g| g.playtime_2weeks) {
        stats.push(("top_recent_game", game.name.clone()));
    }
    Ok(Snapshot::new(stats))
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
