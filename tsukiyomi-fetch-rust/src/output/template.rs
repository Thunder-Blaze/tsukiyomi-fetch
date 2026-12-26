//! Parse a template once, before starting any provider requests. Data is inserted
//! literally. Braces in a username, biography or title are never reinterpreted.
use crate::{
    error::{FetchError, Result},
    fetchers::{Provider, Report},
};

#[derive(Debug)]
enum Part {
    Literal(String),
    Platform,
    Username,
    Metric(&'static str),
}

#[derive(Debug)]
pub struct Template(Vec<Part>);

impl Template {
    pub fn parse(provider: &Provider, source: &str) -> Result<Self> {
        let error =
            |reason: &str| FetchError::config(format!("Invalid {} format: {reason}", provider.id));
        if source.trim().is_empty() || source.chars().any(char::is_control) {
            return Err(error("expected a nonempty, single line of text"));
        }
        let mut parts = Vec::new();
        let mut literal = String::new();
        let mut chars = source.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '{' | '}' if chars.peek() == Some(&ch) => {
                    chars.next();
                    literal.push(ch);
                }
                '}' => return Err(error("unmatched '}' (use '}}' for a literal brace)")),
                '{' => {
                    if !literal.is_empty() {
                        parts.push(Part::Literal(std::mem::take(&mut literal)));
                    }
                    let mut name = String::new();
                    loop {
                        match chars.next() {
                            Some('}') => break,
                            Some('{') | None => return Err(error("unmatched '{'")),
                            Some(c) => name.push(c),
                        }
                    }
                    parts.push(match name.as_str() {
                        "username" => Part::Username,
                        "platform" => Part::Platform,
                        "" => return Err(error("empty field")),
                        key => {
                            Part::Metric(provider.canonical(key).map_err(|_| {
                                error(&format!("unknown field {{{key}}}. See --list"))
                            })?)
                        }
                    });
                }
                c => literal.push(c),
            }
        }
        if !literal.is_empty() {
            parts.push(Part::Literal(literal));
        }
        Ok(Self(parts))
    }

    pub fn metrics(&self) -> Vec<&'static str> {
        let mut keys = Vec::new();
        for part in &self.0 {
            if let Part::Metric(key) = part
                && !keys.contains(key)
            {
                keys.push(*key);
            }
        }
        keys
    }

    pub fn render(&self, p: &Provider, user: &str, report: &Report) -> String {
        let mut text = String::new();
        for part in &self.0 {
            text.push_str(match part {
                Part::Literal(s) => s,
                Part::Platform => p.id,
                Part::Username => user.trim(),
                Part::Metric(key) => report.values.get(*key).map_or("—", String::as_str),
            });
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetchers::find;
    #[test]
    fn handles_unicode_braces_aliases_and_unavailable_fields() {
        let p = find("myanimelist").unwrap();
        let t = Template::parse(
            p,
            "★ {{{username}}} {platform} {anime_count} • {manga_count}",
        )
        .unwrap();
        assert_eq!(t.metrics(), ["anime_total", "manga_total"]);
        let mut report = Report::default();
        report.values.insert("anime_total".into(), "5".into());
        assert_eq!(
            t.render(p, "{user}", &report),
            "★ {{user}} myanimelist 5 • —"
        );
    }
    #[test]
    fn rejects_malformed_templates() {
        let p = find("github").unwrap();
        for bad in [
            "",
            " ",
            "{}",
            "{stars",
            "a}",
            "{stars}}",
            "{rank}",
            "{stars}\n",
            "\x1b[91m",
        ] {
            assert!(Template::parse(p, bad).is_err(), "{bad:?}");
        }
    }
}
