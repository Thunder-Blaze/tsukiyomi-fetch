//! CodeChef renders ratings on public profile pages.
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

pub fn fetch(metric: &str) -> Result<String> {
    super::cached("CodeChef", "cc", metric, &["rating", "maxrating"], |user| {
        let url = format!("https://www.codechef.com/users/{}", http::encode(user));
        ratings(&http::get(&url, None)?)
    })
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
