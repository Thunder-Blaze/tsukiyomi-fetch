use crate::{constants, fetchers::Provider};
use std::collections::BTreeMap;

fn parse_color_code(color: &str) -> &str {
    match color.to_lowercase().as_str() {
        "black" => "30",
        "red" => "31",
        "green" => "32",
        "yellow" => "33",
        "blue" => "34",
        "magenta" => "35",
        "cyan" => "36",
        "white" => "37",
        _ => "36", // default to cyan
    }
}

/// Extract --color and --icon values from command line arguments
///
/// Parses the command line arguments to extract color and icon customizations
/// for the wrapper mode output formatting.
///
/// # Arguments
/// * `args` - Command line arguments as a slice of strings
///
/// # Returns
/// A tuple containing:
/// * `String` - ANSI color code for text coloring
/// * `Vec<String>` - List of custom icons to use
fn parse_args(args: &[String]) -> (String, Vec<String>) {
    let mut color = String::from("36"); // default to cyan
    let mut icons = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--color" => {
                if let Some(c) = args.get(i + 1) {
                    color = parse_color_code(c).to_string();
                    i += 1;
                }
            }
            "--icon" | "--icons" => {
                if let Some(icon) = args.get(i + 1) {
                    icons.push(icon.clone());
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    (color, icons)
}

pub fn render(p: &Provider, values: &BTreeMap<String, String>, args: &[String]) -> String {
    let (color_code, icons) = parse_args(args);
    let platform_defaults = constants::get_platform_icons(p.id);

    let icon = |i: usize| {
        let glyph = icons
            .get(i)
            .map(String::as_str)
            .or_else(|| platform_defaults.get(i).copied())
            .unwrap_or_default();
        format!("\x1b[0;{color_code}m{glyph}\x1b[0m")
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
