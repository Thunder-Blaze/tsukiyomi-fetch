//! Public ListenBrainz listening statistics and current track metadata.
use super::playback;
use crate::{cache::Snapshot, error::Result, http};
use serde::Deserialize;

#[derive(Deserialize)]
struct Response<T> {
    payload: T,
}
#[derive(Deserialize)]
struct Count {
    count: u64,
}
#[derive(Deserialize)]
struct Playing {
    playing_now: Option<bool>,
    listens: Vec<Listen>,
}
#[derive(Deserialize)]
struct Listen {
    track_metadata: Metadata,
}
#[derive(Deserialize)]
struct Metadata {
    artist_name: String,
    track_name: String,
    release_name: Option<String>,
}

fn current(body: &str) -> Result<Snapshot> {
    let data: Response<Playing> = serde_json::from_str(body)?;
    if data.payload.playing_now == Some(false) {
        return Ok(playback::idle("Not playing"));
    }
    // The service can send playing_now=true with an empty listens array.
    let Some(listen) = data.payload.listens.into_iter().next() else {
        return Ok(playback::idle("Not playing"));
    };
    let track = listen.track_metadata;
    Ok(playback::playing(
        track.artist_name,
        track.track_name,
        track.release_name,
    ))
}

async fn request(user: &str, endpoint: &str) -> Result<String> {
    let url = format!(
        "https://api.listenbrainz.org/1/user/{}/{endpoint}",
        http::encode(user)
    );
    http::get(&url, None).await
}

pub async fn count(user: &str) -> Result<Snapshot> {
    let data: Response<Count> = serde_json::from_str(&request(user, "listen-count").await?)?;
    Ok(Snapshot::new(vec![(
        "listens",
        data.payload.count.to_string(),
    )]))
}

pub async fn playing(user: &str) -> Result<Snapshot> {
    current(&request(user, "playing-now").await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_list_is_idle_even_when_playing_now_is_true() {
        let data = current(r#"{"payload":{"count":0,"listens":[],"playing_now":true}}"#).unwrap();
        assert_eq!(data.values["now_playing"], "Not playing");
        assert!(!data.values.contains_key("track"));
    }
    #[test]
    fn an_explicit_idle_flag_takes_precedence_over_track_metadata() {
        let data = current(r#"{"payload":{"playing_now":false,"listens":[{"track_metadata":{"artist_name":"Artist","track_name":"Last track"}}]}}"#).unwrap();
        assert_eq!(data.values["status"], "Not playing");
    }

    #[test]
    fn preserves_multilingual_track_names_on_one_line() {
        let data=current(r#"{"payload":{"listens":[{"track_metadata":{"artist_name":"星","track_name":"One\nTwo","release_name":"EP"}}]}}"#).unwrap();
        assert_eq!(data.values["now_playing"], "星 — One Two");
        assert_eq!(data.values["album"], "EP");
    }
}
