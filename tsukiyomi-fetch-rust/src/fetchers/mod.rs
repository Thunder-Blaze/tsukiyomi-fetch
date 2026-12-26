mod anilist;
mod atcoder;
mod chess;
mod codechef;
mod codeforces;
mod discord;
mod github;
mod instagram;
mod lastfm;
mod leetcode;
mod listenbrainz;
mod monkeytype;
mod myanimelist;
mod playback;
mod reddit;
mod simkl;
mod spotify;
mod stackoverflow;
mod steam;
mod twitter;
mod wakatime;

use crate::{
    cache::{Cache, Mode, Origin, Snapshot},
    config::Profile,
    error::{FetchError, Result},
};
use futures_util::future::LocalBoxFuture;
use std::collections::BTreeMap;

type Stats = Vec<(&'static str, String)>;

pub struct Source {
    pub metrics: &'static [&'static str],
    pub load: for<'u> fn(&'u str) -> LocalBoxFuture<'u, Result<Snapshot>>,
}

pub struct Provider {
    pub id: &'static str,
    pub label: &'static str,
    pub ttl: u64,
    pub icons: &'static [&'static str],
    pub prompt: &'static str,
    pub required: &'static [&'static str],
    pub defaults: &'static [&'static str],
    pub sources: &'static [Source],
}

macro_rules! provider {
    ($id:ident, $label:literal, $prompt:literal, $required:expr, $icons:expr, $ttl:expr, [$($default:literal),*], $( $fetch:ident => [$($metric:literal),+] ),+ $(,)?) => {
        Provider { id: stringify!($id), label: $label, prompt:$prompt, required:$required, icons:$icons, ttl:$ttl, defaults: &[$($default),*],
            sources:&[$(Source {metrics:&[$($metric),+],load: |user| Box::pin($id::$fetch(user))}),+] }
    };
}

const HOUR: u64 = 3600;
pub static PROVIDERS: &[Provider] = &[
    provider!(github, "GitHub", "username", &[], &["", "", "", ""],
        HOUR,["repos","prs","stars","followers"],
        load => ["repos","followers","following"],
        prs => ["prs"], repositories => ["stars","forks","language"], issues => ["issues"]),
    provider!(codeforces, "Codeforces", "username", &[], &[""],
        6*HOUR,["rating","maxrating"],
        load => ["rating","maxrating","rank","maxrank"]),
    provider!(codechef, "CodeChef", "username", &[], &[""],
        6*HOUR,["rating","maxrating"],
        load => ["rating","maxrating","stars","global_rank","country_rank"]),
    provider!(leetcode, "LeetCode", "username", &[], &["󰆥"],
        6*HOUR,["rank"],
        load => ["rank","rating","easy","medium","hard","solved","acceptance","top_percent","contests"]),
    provider!(anilist, "AniList", "username", &[], &["󰑈", "󰈈", "󰂺", "󰈈"],
        12*HOUR,["anime_count","episodes","manga_count","chapters"],
        load => ["anime_count","episodes","manga_count","chapters","watch_hours","anime_score","manga_score","favorite_genre"]),
    provider!(simkl, "Simkl", "numeric ID", &["SIMKL_CLIENT_ID"], &["", "󰈈"],
        24*HOUR,["movies_completed","movies_hours"],
        load => ["totalhours","movies_completed","movies_hours","anime_completed","anime_hours","tv_completed","tv_hours"]),
    provider!(myanimelist, "MyAnimeList", "username", &[], &["", "󰈈", "󰂺", "󰈈"],
        12*HOUR,["anime_total","anime_episodes","manga_total","manga_chapters"],
        load => ["anime_total","anime_episodes","anime_completed","anime_days","anime_score","anime_watching","anime_planned","anime_dropped",
                "manga_total","manga_chapters","manga_volumes","manga_completed","manga_days","manga_score","manga_reading","manga_planned","manga_dropped"]),
    provider!(instagram, "Instagram", "username", &[], &["", ""],
        6*HOUR,["followers","following"],
        load => ["followers","following","posts","verified","bio"]),
    provider!(reddit, "Reddit", "username", &[], &["", ""],
        6*HOUR,["link_karma","comment_karma"],
        load => ["link_karma","comment_karma","total_karma","age_days"]),
    provider!(steam, "Steam", "numeric ID", &["STEAM"], &["󰊖", "󰥔"],
        24*HOUR,["total_games","total_hours"],
        load => ["total_games","total_hours"], level => ["level"],recent => ["recent_games","top_recent_game"]),
    provider!(twitter, "Twitter", "username", &["TWITTER"], &[""],
        6*HOUR,["followers"],load => ["followers"]),
    provider!(chess, "Chess.com", "username", &[], &["♔","♞","♟","♜"],
        6*HOUR,["rapid","blitz","bullet","daily"],
        load => ["rapid","rapid_best","blitz","blitz_best","bullet","bullet_best","daily","daily_best"]),
    provider!(stackoverflow, "Stack Overflow", "numeric user ID", &[], &["★","✓","◆"],
        6*HOUR,["reputation","answers","badges"],
        load => ["reputation","answers","questions","views","badges","gold","silver","bronze"]),
    provider!(atcoder, "AtCoder", "username", &[], &["","↑"],
        6*HOUR,["rating","maxrating"],
        load => ["rating","maxrating","rank","contests"]),
    provider!(monkeytype, "Monkeytype", "username", &[], &["WPM","ACC","Tests"],
        6*HOUR,["wpm","accuracy","tests"],
        load => ["tests","hours","streak","wpm","accuracy","wpm15","wpm30","wpm60","wpm120"]),
    provider!(lastfm, "Last.fm", "username", &["LASTFM_API_KEY"], &["♫","▶"],
        HOUR,["scrobbles","now_playing"],
        count => ["scrobbles"], playing => ["now_playing","status","artist","track","album"], top => ["top_artist"]),
    provider!(listenbrainz, "ListenBrainz", "username", &[], &["♫","▶"],
        HOUR,["listens","now_playing"],
        count => ["listens"], playing => ["now_playing","status","artist","track","album"]),
    provider!(spotify, "Spotify", "account (me)", &["SPOTIFY_ACCESS_TOKEN"], &["♫"],
        6*HOUR,["now_playing"],
        playing => ["now_playing","status","artist","track","album"],
        artists => ["top_artist","top_artists"], tracks => ["top_track","top_tracks"]),
    provider!(wakatime, "WakaTime", "username (or current)", &["WAKATIME_API_KEY"], &["Hours","Language"],
        HOUR,["hours","language"],
        load => ["hours","seconds","daily_hours","language","editor"]),
    provider!(discord, "Discord", "numeric ID", &[], &["", "", "", "", ""],
        15,["status"],load => ["status"]),
];

pub fn find(id: &str) -> Result<&'static Provider> {
    let id = match id {
        "chess.com" | "chesscom" => "chess",
        "last.fm" => "lastfm",
        _ => id,
    };
    PROVIDERS
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(id))
        .ok_or_else(|| FetchError::platform_not_found(id))
}

#[derive(Default)]
pub struct Report {
    pub values: BTreeMap<String, String>,
    pub notes: Vec<String>,
    pub errors: Vec<String>,
    pub cached: bool,
    pub live: bool,
    pub stale: bool,
}

impl Provider {
    pub fn hint(&self) -> String {
        if self.required.is_empty() {
            String::new()
        } else {
            format!(" [needs {}]", self.required.join(", "))
        }
    }

    pub fn metrics(&self) -> impl Iterator<Item = &'static str> {
        self.sources.iter().flat_map(|s| s.metrics.iter().copied())
    }

    pub fn canonical(&self, metric: &str) -> Result<&'static str> {
        let name = match (self.id, metric) {
            ("myanimelist", "anime_count") => "anime_total",
            ("myanimelist", "manga_count") => "manga_total",
            _ => metric,
        };
        self.metrics()
            .find(|m| *m == name)
            .ok_or_else(|| FetchError::invalid_param(self.label, metric))
    }

    pub async fn collect(&self, profile: &Profile, metrics: &[&str], mode: Mode) -> Result<Report> {
        let user = profile.username.trim();
        let ttl = profile.ttl(self)?;
        let mut report = Report::default();
        for source in self.sources {
            if !metrics.iter().any(|name| source.metrics.contains(name)) {
                continue;
            }
            let resource = source.metrics[0];
            // Playback changes much faster than listening totals and top artists.
            let lifetime = if resource == "now_playing" {
                ttl.min(15)
            } else {
                ttl
            };
            let cache = Cache::new(self.id, resource, lifetime)?;
            match cache.fetch(user, mode, || (source.load)(user)).await {
                Ok(result) => {
                    report.live |= result.origin == Origin::Live;
                    report.cached |= result.origin != Origin::Live;
                    report.stale |= result.origin == Origin::Stale;
                    report.notes.extend(result.data.note);
                    report.notes.extend(result.warning);
                    report.values.extend(
                        result
                            .data
                            .values
                            .into_iter()
                            .filter(|(key, _)| {
                                source.metrics.contains(&key.as_str())
                                    && metrics.contains(&key.as_str())
                            })
                            .map(|(key, value)| (key, crate::cache::clean(&value))),
                    );
                }
                Err(err @ FetchError::Config { .. }) => {
                    // Multiple endpoints can require the very same credential.
                    let message = err.to_string();
                    if !report.errors.contains(&message) {
                        report.errors.push(message);
                    }
                }
                Err(err) => report.errors.push(format!("{resource}: {err}")),
            }
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_definitions_are_consistent() {
        let mut ids = std::collections::HashSet::new();
        for provider in PROVIDERS {
            assert!(ids.insert(provider.id));
            let mut keys = std::collections::HashSet::new();
            assert!(provider.metrics().all(|m| keys.insert(m)));
            assert!(provider.defaults.iter().all(|m| keys.contains(m)));
        }
    }
}
