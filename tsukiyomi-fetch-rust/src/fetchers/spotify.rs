//! Read-only Spotify Web API requests for the authorized account.
use super::playback;
use crate::{
    cache::Snapshot,
    config,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Item {
    name: String,
}
#[derive(Deserialize)]
struct List {
    items: Vec<Item>,
}
#[derive(Deserialize)]
struct Track {
    name: String,
    artists: Vec<Item>,
    album: Option<Item>,
}
#[derive(Deserialize)]
struct Playback {
    is_playing: bool,
    currently_playing_type: Option<String>,
    item: Option<serde_json::Value>,
}

fn current(body: &str) -> Result<Snapshot> {
    // HTTP 204 is a normal response when no device is active.
    if body.trim().is_empty() {
        return Ok(playback::idle("Not playing"));
    }
    let state: Playback = serde_json::from_str(body)?;
    if !state.is_playing {
        return Ok(playback::idle("Paused"));
    }
    match state.currently_playing_type.as_deref() {
        Some("ad") => return Ok(playback::idle("Advertisement")),
        Some("episode") => return Ok(playback::idle("Podcast")),
        _ => {}
    }
    let Some(item) = state.item else {
        return Ok(playback::idle("Not playing"));
    };
    let track: Track = serde_json::from_value(item)?;
    let artists = track
        .artists
        .into_iter()
        .map(|a| a.name)
        .collect::<Vec<_>>();
    Ok(playback::playing(
        artists.join(", "),
        track.name,
        track.album.map(|a| a.name),
    ))
}

async fn request(user: &str, endpoint: &str) -> Result<String> {
    if user != "me" {
        return Err(FetchError::config(
            "Set spotify.username to 'me' for the authorized Spotify account",
        ));
    }
    let token = config::required_token("SPOTIFY_ACCESS_TOKEN")?;
    let url = format!("https://api.spotify.com/v1/me/{endpoint}");
    match http::get(&url, Some(&token)).await {
        Err(FetchError::Network(e)) if e.status() == Some(reqwest::StatusCode::UNAUTHORIZED) => {
            Err(FetchError::config(
                "Spotify access token rejected or expired. Update SPOTIFY_ACCESS_TOKEN",
            ))
        }
        Err(FetchError::Network(e)) if e.status() == Some(reqwest::StatusCode::FORBIDDEN) => {
            let scope = if endpoint.starts_with("player/") {
                "user-read-currently-playing"
            } else {
                "user-top-read"
            };
            Err(FetchError::config(format!(
                "Spotify denied access. Check the {scope} scope"
            )))
        }
        result => result,
    }
}

pub async fn playing(user: &str) -> Result<Snapshot> {
    current(&request(user, "player/currently-playing").await?)
}

fn top(body: &str, first: &str, list: &str) -> Result<Snapshot> {
    let items: List = serde_json::from_str(body)?;
    let names: Vec<_> = items.items.into_iter().map(|item| item.name).collect();
    let name = names
        .first()
        .ok_or_else(|| FetchError::api("Spotify", "No top items available"))?;
    Ok(Snapshot::new(vec![
        (first, name.clone()),
        (list, names.join(", ")),
    ]))
}

pub async fn artists(user: &str) -> Result<Snapshot> {
    top(
        &request(user, "top/artists?time_range=medium_term&limit=5").await?,
        "top_artist",
        "top_artists",
    )
}

pub async fn tracks(user: &str) -> Result<Snapshot> {
    top(
        &request(user, "top/tracks?time_range=medium_term&limit=5").await?,
        "top_track",
        "top_tracks",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_idle_paused_and_playing() {
        assert_eq!(current("").unwrap().values["status"], "Not playing");
        assert_eq!(
            current(r#"{"is_playing":false,"item":null}"#)
                .unwrap()
                .values["status"],
            "Paused"
        );
        let data=current(r#"{"is_playing":true,"item":{"name":"Title","artists":[{"name":"A"},{"name":"B"}],"album":{"name":"EP"}}}"#).unwrap();
        assert_eq!(data.values["now_playing"], "A, B — Title");
        assert_eq!(data.values["album"], "EP");
    }
    #[test]
    fn top_items_keep_spotify_order() {
        let data = top(
            r#"{"items":[{"name":"B"},{"name":"A"}]}"#,
            "top_artist",
            "top_artists",
        )
        .unwrap();
        assert_eq!(data.values["top_artist"], "B");
        assert_eq!(data.values["top_artists"], "B, A");
        assert!(top(r#"{"items":[]}"#, "top_track", "top_tracks").is_err());
    }
}
