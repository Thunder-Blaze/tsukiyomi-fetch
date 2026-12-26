use crate::fetchers::Provider;
use std::collections::BTreeMap;

pub fn color_code(name: &str) -> Option<&'static str> {
    match name.to_ascii_lowercase().as_str() {
        "black" => Some("30"),
        "red" => Some("31"),
        "green" => Some("32"),
        "yellow" => Some("33"),
        "blue" => Some("34"),
        "magenta" => Some("35"),
        "cyan" => Some("36"),
        "white" => Some("37"),
        _ => None,
    }
}

pub fn render(
    p: &Provider,
    values: &BTreeMap<String, String>,
    color: Option<&str>,
    icons: &[String],
) -> String {
    let platform_defaults = p.icons;
    let icon = |i: usize| {
        let glyph = icons
            .get(i)
            .map(String::as_str)
            .or_else(|| platform_defaults.get(i).copied())
            .unwrap_or_default();
        match color.and_then(color_code) {
            Some(code) => format!("\x1b[0;{code}m{glyph}\x1b[0m"),
            None => glyph.to_owned(),
        }
    };

    if matches!(p.id, "codeforces" | "codechef") {
        return match (values.get("rating"), values.get("maxrating")) {
            (Some(rating), Some(max)) => format!("{rating} {} {max}", icon(0)),
            _ => String::new(),
        };
    }
    p.defaults
        .iter()
        .enumerate()
        .filter_map(|(i, &metric)| {
            let value = values.get(metric)?;
            let index = if p.id == "discord" {
                match value.as_str() {
                    "Online" => 1,
                    "Idle" => 2,
                    "DoNotDisturb" => 3,
                    "Offline" => 4,
                    _ => 0,
                }
            } else {
                i
            };
            let suffix = if metric == "movies_hours" { "h" } else { "" };
            Some(format!("{} {value}{suffix}", icon(index)))
        })
        .collect::<Vec<_>>()
        .join(" ")
}
