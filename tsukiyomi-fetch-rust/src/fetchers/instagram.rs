//! Use exact profile counts when available. Public pages can show rounded labels.
use crate::cache::Snapshot;
use crate::{
    error::{FetchError, Result},
    http,
};
use regex::Regex;
use serde::Deserialize;

#[derive(Deserialize)]
struct Response {
    data: Data,
}
#[derive(Deserialize)]
struct Data {
    user: Profile,
}
#[derive(Deserialize)]
struct Profile {
    edge_followed_by: Count,
    edge_follow: Count,
    edge_owner_to_timeline_media: Option<Count>,
    is_verified: Option<bool>,
    biography: Option<String>,
}
#[derive(Deserialize)]
struct Count {
    count: u64,
}

fn public_counts(html: &str) -> Result<super::Stats> {
    // Only inspect the profile description, never arbitrary numbers in a bio.
    let tag = Regex::new(r#"(?i)<meta\s+[^>]*property=["']og:description["'][^>]*>"#)?;
    let counts = Regex::new(
        r#"(?i)\scontent=["']\s*([0-9][0-9,.]*[KMB]?)\s+Followers?,\s*([0-9][0-9,.]*[KMB]?)\s+Following\b(?:,\s*([0-9][0-9,.]*[KMB]?)\s+Posts?)?"#,
    )?;
    let values = tag
        .find(html)
        .and_then(|m| counts.captures(m.as_str()))
        .ok_or_else(|| FetchError::api("Instagram", "Public profile counts unavailable"))?;
    let mut stats = vec![
        ("followers", values[1].replace(',', "")),
        ("following", values[2].replace(',', "")),
    ];
    if let Some(posts) = values.get(3) {
        stats.push(("posts", posts.as_str().replace(',', "")));
    }
    Ok(stats)
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let name = http::encode(user.trim_start_matches('@'));
    let api = format!("https://i.instagram.com/api/v1/users/web_profile_info/?username={name}");
    if let Some(profile) = http::get_with_headers(&api, &[("x-ig-app-id", "936619743392459")])
        .await
        .ok()
        .and_then(|raw| serde_json::from_str::<Response>(&raw).ok())
        .map(|r| r.data.user)
    {
        let mut stats = vec![
            ("followers", profile.edge_followed_by.count.to_string()),
            ("following", profile.edge_follow.count.to_string()),
        ];
        if let Some(posts) = profile.edge_owner_to_timeline_media {
            stats.push(("posts", posts.count.to_string()));
        }
        if let Some(verified) = profile.is_verified {
            stats.push(("verified", verified.to_string()));
        }
        if let Some(bio) = profile.biography {
            stats.push(("bio", bio));
        }
        return Ok(Snapshot::new(stats));
    }
    let url = format!("https://www.instagram.com/{name}/");
    public_counts(&http::get_with_headers(&url, &[("Accept-Language", "en-US")]).await?).map(
        |stats| Snapshot::new(stats).with_note("Public profile fallback; counts may be rounded"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_rounded_counts() {
        let page = r#"<meta property="og:description" content="1.2M Followers, 1,234 Following, 3 Posts">"#;
        assert_eq!(
            public_counts(page).unwrap(),
            [
                ("followers", "1.2M".into()),
                ("following", "1234".into()),
                ("posts", "3".into())
            ]
        );
        assert!(public_counts("Login to see 100 Followers, 2 Following").is_err());
    }
}
