//! # GitHub Statistics Fetcher
//!
//! This module handles fetching user statistics from the GitHub API.
//! It retrieves various metrics including repository counts, follower/following counts,
//! total stars received, and pull request counts.
//!
//! ## Supported Parameters
//!
//! - `repos`: Number of public repositories
//! - `followers`: Number of followers
//! - `following`: Number of users being followed
//! - `stars`: Total stars received across all repositories
//! - `forks`: Total forks received across all repositories
//! - `prs`: Number of pull requests created by the user
//!
//! ## Configuration
//!
//! Requires a GitHub username to be set in the configuration file.
//! The GitHub API has rate limits for unauthenticated requests,
//! but basic user information is typically available without authentication.
//!
//! ## API Endpoints
//!
//! - User profile: `https://api.github.com/users/{username}`
//! - Star count: `https://api.github.com/users/{username}/repos`
//! - Pull requests: `https://api.github.com/search/issues?q=author:{username}+type:pr`

use crate::{error::Result, http};
use serde::Deserialize;

/// GitHub user profile response structure
#[derive(Deserialize)]
struct GHUser {
    /// Number of public repositories
    public_repos: u32,
    /// Number of followers
    followers: u32,
    /// Number of users being followed
    following: u32,
}

#[derive(Deserialize)]
struct Repository {
    stargazers_count: u64,
    forks_count: u64,
    language: Option<String>,
}

fn totals(mut page: impl FnMut(usize) -> Result<String>) -> Result<super::Stats> {
    let mut languages = std::collections::BTreeMap::<String, usize>::new();
    let (mut stars, mut forks) = (0, 0);
    for number in 1.. {
        let repos: Vec<Repository> = serde_json::from_str(&page(number)?)?;
        for repo in &repos {
            if let Some(language) = &repo.language {
                *languages.entry(language.clone()).or_default() += 1;
            }
            stars += repo.stargazers_count;
            forks += repo.forks_count;
        }
        if repos.len() < 100 {
            break;
        }
    }
    let mut stats = vec![("stars", stars.to_string()), ("forks", forks.to_string())];
    if let Some((lang, _)) = languages.into_iter().max_by_key(|(_, n)| *n) {
        stats.push(("language", lang));
    }
    Ok(stats)
}

#[derive(Deserialize)]
struct Search {
    total_count: u64,
}

use crate::cache::Snapshot;

pub fn load(user: &str) -> Result<Snapshot> {
    let user = http::encode(user);
    let url = format!("https://api.github.com/users/{user}");
    let profile: GHUser = serde_json::from_str(&http::get(&url, None)?)?;
    Ok(Snapshot::new(vec![
        ("repos", profile.public_repos.to_string()),
        ("followers", profile.followers.to_string()),
        ("following", profile.following.to_string()),
    ]))
}

pub fn repositories(user: &str) -> Result<Snapshot> {
    let user = http::encode(user);
    totals(|page| {
        let url = format!(
            "https://api.github.com/users/{user}/repos?type=owner&per_page=100&page={page}"
        );
        http::get(&url, None)
    })
    .map(Snapshot::new)
}

fn search(user: &str, kind: &str, metric: &str) -> Result<Snapshot> {
    let user = http::encode(user);
    let url =
        format!("https://api.github.com/search/issues?q=author:{user}+type:{kind}&per_page=1");
    let data: Search = serde_json::from_str(&http::get(&url, None)?)?;
    Ok(Snapshot::new(vec![(metric, data.total_count.to_string())]))
}

pub fn prs(user: &str) -> Result<Snapshot> {
    search(user, "pr", "prs")
}
pub fn issues(user: &str) -> Result<Snapshot> {
    search(user, "issue", "issues")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sums_every_page_and_rejects_partial_results() {
        let repo = serde_json::json!({"stargazers_count": 3, "forks_count": 2});
        let first = serde_json::to_string(&vec![&repo; 100]).unwrap();
        let stats = totals(|page| match page {
            1 => Ok(first.clone()),
            2 => Ok(format!("[{repo}]")),
            _ => panic!("past final page"),
        })
        .unwrap();
        assert_eq!(
            stats,
            [
                ("stars", String::from("303")),
                ("forks", String::from("202"))
            ]
        );
        assert!(
            totals(|page| Ok(if page == 1 {
                first.clone()
            } else {
                "{}".into()
            }))
            .is_err()
        );
    }
}
