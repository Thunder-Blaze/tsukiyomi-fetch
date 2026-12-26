//! Extract only the English Algorithm contest table. Don't match rating trends in page scripts.
use crate::{
    cache::Snapshot,
    error::{FetchError, Result},
    http,
};
use regex::Regex;

fn parse(html: &str) -> Result<Snapshot> {
    let (_, status) = html
        .split_once("Contest Status")
        .ok_or_else(|| FetchError::api("AtCoder", "Missing contest profile"))?;
    let table = status.split("</table>").next().unwrap_or_default();
    let rows = Regex::new(
        r"(?i)<th\b[^>]*>\s*(Rank|Rating|Highest Rating|Rated Matches)\s*(?:<span[^>]*></span>)?\s*</th>\s*<td\b[^>]*>\s*(?:<span[^>]*>)?\s*(\d[\d,]*)",
    )?;
    let mut stats = Vec::new();
    for row in rows.captures_iter(table) {
        let key = match row[1].to_ascii_lowercase().as_str() {
            "rank" => "rank",
            "rating" => "rating",
            "highest rating" => "maxrating",
            "rated matches" => "contests",
            _ => continue,
        };
        stats.push((key, row[2].replace(',', "")));
    }
    if stats.is_empty() {
        return Err(FetchError::api("AtCoder", "No algorithm rating data found"));
    }
    Ok(Snapshot::new(stats))
}

pub async fn load(user: &str) -> Result<Snapshot> {
    let url = format!(
        "https://atcoder.jp/users/{}?contestType=algo&lang=en",
        http::encode(user)
    );
    parse(&http::get(&url, None).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_rank_suffix_and_handles_optional_markup() {
        let data = parse(
            r#"<h3>Contest Status</h3>
            <th class="no-break">Rank</th><td>1,206th</td>
            <th>Rating</th><td><span class='user-red'>3210</span></td>
            <th>Highest Rating</th><td>3412</td>
            <th>Rated Matches <span title="rated"></span></th><td>74</td></table>
            <th>Rating</th><td>99</td>"#,
        )
        .unwrap();
        assert_eq!(data.values["rating"], "3210");
        assert_eq!(data.values["rank"], "1206");
        assert_eq!(data.values["contests"], "74");
        assert!(parse("Please sign in").is_err());
    }
}
