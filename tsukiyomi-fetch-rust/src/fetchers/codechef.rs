//! CodeChef renders ratings on public profile pages.
use crate::cache::Snapshot;
use crate::{
    error::{FetchError, Result},
    http,
};
use regex::Regex;

fn ratings(html: &str) -> Result<super::Stats> {
    let current = Regex::new(
        r#"(?i)<div\b[^>]*\sclass=["'](?:[^"']*\s)?rating-number(?:\s[^"']*)?["'][^>]*>\s*([0-9,]+)"#,
    )?;
    let highest = Regex::new(r"(?i)Highest\s+Rating(?:\s|[:()]|<[^>]+>)*([0-9,]+)")?;
    let mut stats = Vec::new();
    for (key, pattern) in [("rating", current), ("maxrating", highest)] {
        if let Some(found) = pattern.captures(html) {
            stats.push((key, found[1].replace(',', "")));
        }
    }
    if let Some(stars) = Regex::new(r#"(?s)<div class="rating-star">(.*?)</div>"#)?.captures(html) {
        let count = stars[1].matches("&#9733;").count();
        if count > 0 {
            stats.push(("stars", count.to_string()));
        }
    }
    let ranks = Regex::new(
        r"(?i)<strong>\s*([0-9,]+|Inactive|Unranked)\s*</strong>\s*</a>\s*(Global|Country) Rank",
    )?;
    for found in ranks.captures_iter(html.split("rating-block-dsa").next().unwrap_or_default()) {
        let key = if found[2].eq_ignore_ascii_case("global") {
            "global_rank"
        } else {
            "country_rank"
        };
        stats.push((key, found[1].replace(',', "")));
    }
    if stats.is_empty() {
        if html.contains("var all_rating = [];") {
            return Ok(vec![
                ("rating", "Unrated".into()),
                ("maxrating", "Unrated".into()),
            ]);
        }
        return Err(FetchError::api("CodeChef", "No rating data on profile"));
    }
    Ok(stats)
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let url = format!("https://www.codechef.com/users/{}", http::encode(user));
    ratings(&http::get(&url, None).await?).map(Snapshot::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_multiline_profile() {
        let stats =
            ratings("<div class=\"rating-number\">\n  2350 </div>(Highest Rating 2,400)").unwrap();
        assert_eq!(
            stats,
            [("rating", "2350".into()), ("maxrating", "2400".into())]
        );
        assert!(ratings("<html>Sign in</html>").is_err());
    }
}
