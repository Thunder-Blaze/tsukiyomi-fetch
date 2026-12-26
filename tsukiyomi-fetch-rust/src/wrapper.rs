//! # Wrapper Mode for System Integration
//!
//! This module implements the wrapper mode functionality that allows Tsukiyomi-Fetch
//! to integrate seamlessly with system information tools like fastfetch, neofetch,
//! and other system fetch utilities.
//!
//! ## Features
//!
//! - **Formatted output**: Produces output specifically designed for system fetch tools
//! - **Color customization**: Supports ANSI color codes for text styling
//! - **Icon support**: Configurable Unicode icons for each platform
//! - **Error tolerance**: Gracefully handles API failures without breaking the output
//! - **Platform filtering**: Only displays platforms with valid configuration
//!
//! ## Usage
//!
//! The wrapper mode is activated when Tsukiyomi-Fetch is called with specific arguments:
//! - `--color <color>`: Sets the text color (black, red, green, yellow, blue, magenta, cyan, white)
//! - `--icon <icon>`: Overrides default platform icons
//!
//! ## Output Format
//!
//! The wrapper mode produces output in the format:
//! ```text
//! \033[<color>m<icon> <platform>: <value>\033[0m
//! ```
//!
//! This format is specifically designed to integrate with system information displays.

use crate::fetchers::{
    anilist, codechef, codeforces, discord, github, instagram, leetcode, myanimelist, reddit,
    simkl, steam, twitter,
};
use crate::{
    constants,
    error::{FetchError, Result},
};

/// Parse color name to ANSI color code
///
/// Converts human-readable color names to ANSI escape sequence color codes
/// for terminal text coloring. Defaults to cyan for unknown colors.
///
/// # Arguments
/// * `color` - Color name string (case-insensitive)
///
/// # Returns
/// ANSI color code as a string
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

/// Runs the wrapper mode for a specified platform, producing formatted output for system fetch tools.
///
/// This function fetches platform-specific data, applies color and icon customizations based on
/// command-line arguments, and formats the output for integration with system information utilities
/// like fastfetch and neofetch. It gracefully handles API failures by returning an empty string
/// if required data cannot be fetched. GitHub metrics use independent endpoints.
///
/// # Arguments
/// * `platform` - The name of the platform to fetch data for (e.g., "github", "reddit").
/// * `args` - A slice of command-line arguments for customizing color and icons.
///
/// # Returns
/// * `Ok(String)` - Formatted output string for the specified platform, or an empty string if data is unavailable.
/// * `Err(FetchError)` - If the platform is not recognized.
///
/// # Example
/// ```
/// let args = vec!["--color".to_string(), "blue".to_string(), "--icon".to_string(), "🐙".to_string()];
/// let output = run_wrapper("github", &args)?;
/// println!("{}", output);
/// ```
pub fn run_wrapper(platform: &str, args: &[String]) -> Result<String> {
    let (color_code, icons) = parse_args(args);
    let platform_defaults = constants::get_platform_icons(platform);

    let icon = |i: usize| {
        let glyph = icons
            .get(i)
            .map(String::as_str)
            .or_else(|| platform_defaults.get(i).copied())
            .unwrap_or_default();
        format!("\x1b[0;{color_code}m{glyph}\x1b[0m")
    };

    // Each group comes from one request. Stop on failure instead of retrying
    // the same unavailable endpoint once per metric.
    let group = |fetch: fn(&str) -> Result<String>, metrics: &[&str]| {
        metrics
            .iter()
            .enumerate()
            .map(|(i, metric)| fetch(metric).map(|value| format!("{} {value}", icon(i))))
            .collect::<Result<Vec<_>>>()
            .map(|values| values.join(" "))
    };
    let output = match platform {
        "codeforces" | "codechef" => {
            let fetch: fn(&str) -> Result<String> = if platform == "codeforces" {
                codeforces::fetch
            } else {
                codechef::fetch
            };
            fetch("rating").and_then(|rating| {
                fetch("maxrating").map(|max| format!("{rating} {} {max}", icon(0)))
            })
        }
        "github" => {
            // Search and repository listing have separate limits. Keep available metrics.
            let values = ["repos", "prs", "stars", "followers"]
                .iter()
                .enumerate()
                .filter_map(|(i, metric)| {
                    github::fetch(metric)
                        .ok()
                        .map(|value| format!("{} {value}", icon(i)))
                })
                .collect::<Vec<_>>();
            Ok(values.join(" "))
        }
        "anilist" => group(
            anilist::fetch,
            &["anime_count", "episodes", "manga_count", "chapters"],
        ),
        "myanimelist" => group(
            myanimelist::fetch,
            &[
                "anime_total",
                "anime_episodes",
                "manga_total",
                "manga_chapters",
            ],
        ),
        "simkl" => group(
            |stat| simkl::fetch("movies", Some(stat)),
            &["completed", "hours"],
        )
        .map(|value| format!("{value}h")),
        "leetcode" => group(leetcode::fetch, &["rank"]),
        "instagram" => group(instagram::fetch, &["followers", "following"]),
        "reddit" => group(reddit::fetch, &["link_karma", "comment_karma"]),
        "steam" => group(steam::fetch, &["total_games", "total_hours"]),
        "twitter" => group(twitter::fetch, &["followers"]),
        "discord" => discord::fetch("status").map(|status| {
            let index = match status.as_str() {
                "Online" => 1,
                "Idle" => 2,
                "DoNotDisturb" => 3,
                "Offline" => 4,
                _ => 0,
            };
            format!("{} {status}", icon(index))
        }),
        _ => return Err(FetchError::platform_not_found(platform)),
    };
    Ok(output.unwrap_or_default())
}
