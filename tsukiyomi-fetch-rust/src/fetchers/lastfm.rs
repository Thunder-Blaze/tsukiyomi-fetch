//! Last.fm Web Services. The API can return errors inside successful HTTP responses.
use super::playback;
use crate::{
    cache::Snapshot,
    config,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct UserInfo {
    user: User,
}
#[derive(Deserialize)]
struct User {
    playcount: String,
}
#[derive(Deserialize)]
struct Top {
    topartists: Artists,
}
#[derive(Deserialize)]
struct Artists {
    artist: Vec<Artist>,
}
#[derive(Deserialize)]
struct Artist {
    name: String,
}
#[derive(Deserialize)]
struct Recent {
    recenttracks: Tracks,
}
#[derive(Deserialize)]
struct Tracks {
    track: Vec<Track>,
}
#[derive(Deserialize)]
struct Track {
    name: String,
    artist: Text,
    album: Option<Text>,
    #[serde(rename = "@attr")]
    attributes: Option<Attributes>,
}
#[derive(Deserialize)]
struct Text {
    #[serde(rename = "#text")]
    text: String,
}
#[derive(Deserialize)]
struct Attributes {
    nowplaying: Option<String>,
}

fn decode<T: serde::de::DeserializeOwned>(body: &str) -> Result<T> {
    let value: serde_json::Value = serde_json::from_str(body)?;
    if let Some(code) = value["error"].as_u64() {
        if code == 29 {
            return Err(FetchError::RateLimited { seconds: 60 });
        }
        let reason = match code {
            6 => "Unknown user or invalid parameters",
            10 | 26 => "Check LASTFM_API_KEY",
            17 => "This profile is private",
            _ => "Service error",
        };
        return Err(FetchError::api("Last.fm", format!("{reason} ({code})")));
    }
    Ok(serde_json::from_value(value)?)
}

async fn request(user: &str, method: &str) -> Result<String> {
    let api_key = http::encode(&config::required_token("LASTFM_API_KEY")?);
    let user = http::encode(user);
    let url = format!(
        "https://ws.audioscrobbler.com/2.0/?method=user.{method}&user={user}&api_key={api_key}&limit=1&format=json"
    );
    http::get(&url, None).await
}

pub async fn count(user: &str) -> Result<Snapshot> {
    let data: UserInfo = decode(&request(user, "getinfo").await?)?;
    let count = data
        .user
        .playcount
        .parse::<u64>()
        .map_err(|_| FetchError::api("Last.fm", "Invalid play count"))?;
    Ok(Snapshot::new(vec![("scrobbles", count.to_string())]))
}

pub async fn top(user: &str) -> Result<Snapshot> {
    let data: Top = decode(&request(user, "gettopartists").await?)?;
    let artist = data
        .topartists
        .artist
        .into_iter()
        .next()
        .ok_or_else(|| FetchError::api("Last.fm", "No listening history"))?;
    Ok(Snapshot::new(vec![("top_artist", artist.name)]))
}

fn current(body: &str) -> Result<Snapshot> {
    let data: Recent = decode(body)?;
    let Some(track) =
        data.recenttracks.track.into_iter().next().filter(|t| {
            t.attributes.as_ref().and_then(|a| a.nowplaying.as_deref()) == Some("true")
        })
    else {
        return Ok(playback::idle("Not playing"));
    };
    Ok(playback::playing(
        track.artist.text,
        track.name,
        track.album.map(|a| a.text),
    ))
}

pub async fn playing(user: &str) -> Result<Snapshot> {
    current(&request(user, "getrecenttracks").await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_active_and_historical_scrobbles() {
        let active = r##"{"recenttracks":{"track":[{"artist":{"#text":"Test Artist"},"name":"Example","@attr":{"nowplaying":"true"}}]}}"##;
        assert_eq!(current(active).unwrap().values["artist"], "Test Artist");
        let history = r##"{"recenttracks":{"track":[{"artist":{"#text":"Test Artist"},"name":"Example","date":{"uts":"123"}}]}}"##;
        assert_eq!(current(history).unwrap().values["status"], "Not playing");
    }
    #[test]
    fn api_errors_never_echo_server_input() {
        let err = current(r#"{"error":10,"message":"secret-value"}"#)
            .unwrap_err()
            .to_string();
        assert!(err.contains("LASTFM_API_KEY") && !err.contains("secret-value"));
    }
}
