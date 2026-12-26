mod anilist;
mod codechef;
mod codeforces;
mod discord;
mod github;
mod instagram;
mod leetcode;
mod myanimelist;
mod reddit;
mod simkl;
mod steam;
mod twitter;

use crate::{
    cache::{Cache, Mode, Origin, Snapshot},
    error::{FetchError, Result},
};
use std::collections::BTreeMap;

type Stats = Vec<(&'static str, String)>;

pub struct Source {
    pub metrics: &'static [&'static str],
    pub load: fn(&str) -> Result<Snapshot>,
}

pub struct Provider {
    pub id: &'static str,
    pub label: &'static str,
    pub ttl: u64,
    pub defaults: &'static [&'static str],
    pub sources: &'static [Source],
}

macro_rules! provider {
    ($id:ident, $label:literal, $ttl:expr, [$($default:literal),*], $( $fetch:ident => [$($metric:literal),+] ),+ $(,)?) => {
        Provider { id: stringify!($id), label: $label, ttl:$ttl, defaults: &[$($default),*],
            sources:&[$(Source {metrics:&[$($metric),+],load:$id::$fetch}),+] }
    };
}

const HOUR: u64 = 3600;
pub static PROVIDERS: &[Provider] = &[
    provider!(github,"GitHub",HOUR,["repos","prs","stars","followers"],
        load => ["repos","followers","following"],
        prs => ["prs"], repositories => ["stars","forks","language"], issues => ["issues"]),
    provider!(codeforces,"Codeforces",6*HOUR,["rating","maxrating"],
        load => ["rating","maxrating","rank","maxrank"]),
    provider!(codechef,"CodeChef",6*HOUR,["rating","maxrating"],
        load => ["rating","maxrating","stars","global_rank","country_rank"]),
    provider!(leetcode,"LeetCode",6*HOUR,["rank"],
        load => ["rank","rating","easy","medium","hard","solved","acceptance","top_percent","contests"]),
    provider!(anilist,"AniList",12*HOUR,["anime_count","episodes","manga_count","chapters"],
        load => ["anime_count","episodes","manga_count","chapters","watch_hours","anime_score","manga_score","favorite_genre"]),
    provider!(simkl,"Simkl",24*HOUR,["movies_completed","movies_hours"],
        load => ["totalhours","movies_completed","movies_hours","anime_completed","anime_hours","tv_completed","tv_hours"]),
    provider!(myanimelist,"MyAnimeList",12*HOUR,["anime_total","anime_episodes","manga_total","manga_chapters"],
        load => ["anime_total","anime_episodes","anime_completed","anime_days","anime_score","anime_watching","anime_planned","anime_dropped",
                "manga_total","manga_chapters","manga_volumes","manga_completed","manga_days","manga_score","manga_reading","manga_planned","manga_dropped"]),
    provider!(instagram,"Instagram",6*HOUR,["followers","following"],
        load => ["followers","following","posts","verified","bio"]),
    provider!(reddit,"Reddit",6*HOUR,["link_karma","comment_karma"],
        load => ["link_karma","comment_karma","total_karma","age_days"]),
    provider!(steam,"Steam",24*HOUR,["total_games","total_hours"],
        load => ["total_games","total_hours"], level => ["level"],recent => ["recent_games","top_recent_game"]),
    provider!(twitter,"Twitter",6*HOUR,["followers"],load => ["followers"]),
    provider!(discord,"Discord",15,["status"],load => ["status"]),
];

pub fn find(id: &str) -> Result<&'static Provider> {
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
    pub stale: bool,
}

impl Provider {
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

    pub fn collect(&self, user: &str, metrics: &[&str], mode: Mode) -> Result<Report> {
        let mut report = Report::default();
        for source in self.sources {
            if !metrics.is_empty() && !metrics.iter().any(|name| source.metrics.contains(name)) {
                continue;
            }
            let resource = source.metrics[0];
            let cache = Cache::new(self.id, resource, self.ttl)?;
            match cache.fetch(user, mode, || (source.load)(user)) {
                Ok(result) => {
                    report.cached |= result.origin != Origin::Live;
                    report.stale |= result.origin == Origin::Stale;
                    report.notes.extend(result.data.note);
                    report.notes.extend(result.warning);
                    report.values.extend(result.data.values);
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
