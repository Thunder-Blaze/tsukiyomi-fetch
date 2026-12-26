//! Codeforces handles without rated contests do not have ratings or ranks.
use crate::{
    cache::Snapshot,
    error::{FetchError, Result},
    http,
};
use serde::Deserialize;

/// Codeforces API response wrapper
#[derive(Deserialize)]
struct CFApi {
    /// API response status ("OK" or "FAILED")
    status: String,
    /// Array of user objects (should contain exactly one user)
    #[serde(default)]
    result: Vec<CFUser>,
}

/// Codeforces user information structure
#[derive(Deserialize)]
struct CFUser {
    /// Current contest rating (None if user hasn't participated in rated contests)
    rating: Option<i32>,
    rank: Option<String>,
    #[serde(rename = "maxRank")]
    max_rank: Option<String>,
    /// Maximum rating ever achieved (None if user hasn't participated in rated contests)
    #[serde(rename = "maxRating")]
    max_rating: Option<i32>,
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let url = format!(
        "https://codeforces.com/api/user.info?handles={}",
        http::encode(user)
    );
    parse(&http::get(&url, None).await?)
}

fn parse(body: &str) -> Result<Snapshot> {
    let response: CFApi = serde_json::from_str(body)?;
    let info = response
        .result
        .first()
        .filter(|_| response.status == "OK")
        .ok_or_else(|| FetchError::api("Codeforces", "No user data"))?;
    let rating = |value: Option<i32>| value.map_or_else(|| "Unrated".into(), |r| r.to_string());
    Ok(Snapshot::new(vec![
        (
            "rank",
            info.rank.clone().unwrap_or_else(|| "Unrated".into()),
        ),
        (
            "maxrank",
            info.max_rank.clone().unwrap_or_else(|| "Unrated".into()),
        ),
        ("rating", rating(info.rating)),
        ("maxrating", rating(info.max_rating)),
    ]))
}

#[cfg(test)]
mod tests {
    #[test]
    fn missing_ratings_are_valid_only_for_a_real_account() {
        let response = super::parse(r#"{"status":"OK","result":[{"handle":"new"}]}"#).unwrap();
        assert_eq!(response.values["maxrating"], "Unrated");
        assert_eq!(response.values["rank"], "Unrated");
        assert!(super::parse(r#"{"status":"FAILED"}"#).is_err());
        assert!(super::parse(r#"{"status":"OK","result":[]}"#).is_err());
    }
}
