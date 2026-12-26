use crate::{
    cache::Mode,
    config::Config,
    error::{FetchError, Result},
    fetchers::{self, PROVIDERS, Provider},
};
use clap::{CommandFactory, FromArgMatches, Parser};

#[derive(Parser)]
#[command(
    name = "tsukiyomi-fetch",
    version,
    about = "Profile statistics for Fastfetch and the terminal",
    override_usage = "tsukiyomi-fetch <platform> [metric] [OPTIONS]
       tsukiyomi-fetch wrapper <platform> [OPTIONS]
       tsukiyomi-fetch all | fetch <platform>...
       tsukiyomi-fetch refresh <platform>... | refresh --all
       tsukiyomi-fetch doctor [platform] | migrate | --setup"
)]
pub struct Cli {
    /// Show available providers, credentials and metrics
    #[arg(long)]
    pub list: bool,
    /// Configure usernames interactively
    #[arg(long)]
    pub setup: bool,
    /// Use saved data without any network requests
    #[arg(long, conflicts_with = "refresh")]
    pub offline: bool,
    /// Fetch fresh data, bypassing cached values
    #[arg(long)]
    pub refresh: bool,
    /// Select every configured profile with refresh or fetch
    #[arg(long)]
    pub all: bool,
    /// Print typed statistics as JSON (an array for batch commands)
    #[arg(long, group = "output", conflicts_with = "format")]
    pub json: bool,
    /// Print text without automatic icons or colors
    #[arg(long, group = "output")]
    pub plain: bool,
    /// Print a single JSON object for a Waybar custom module
    #[arg(long, group = "output", conflicts_with = "list")]
    pub waybar: bool,
    /// Render a summary with fields such as "{username} {stars} stars"
    #[arg(long, value_name = "TEMPLATE", conflicts_with = "list")]
    pub format: Option<String>,
    /// Override icon or template color
    #[arg(long, value_name = "NAME")]
    pub color: Option<String>,
    /// Override successive icons
    #[arg(long = "icon", visible_alias = "icons", value_name = "GLYPH")]
    pub icons: Vec<String>,
    /// Command or platform followed by its arguments
    #[arg(value_name = "ARGS")]
    pub words: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Summary,
    Wrapper,
    Metric(&'static str),
    Batch,
    Refresh,
    Doctor,
}

pub struct Selection {
    pub action: Action,
    pub providers: Vec<&'static Provider>,
    pub mode: Mode,
}

pub fn catalog() -> String {
    let mut help = String::from("Providers and metrics\n");
    for p in PROVIDERS {
        help.push_str(&format!(
            "  {:<14} {}{}\n",
            p.id,
            p.metrics().collect::<Vec<_>>().join(", "),
            p.hint()
        ));
    }
    help.push_str("\nSimkl also accepts simkl <movies|tv|anime> [hours|completed].");
    help
}

fn metric(p: &Provider, args: &[String]) -> Result<&'static str> {
    match args {
        [media, ..]
            if p.id == "simkl"
                && matches!(media.as_str(), "tv" | "movies" | "anime")
                && args.len() <= 2 =>
        {
            let stat = args.get(1).map_or("completed", String::as_str);
            p.canonical(&format!("{media}_{stat}"))
        }
        [name] => p.canonical(name),
        _ => Err(FetchError::config("Expected one metric. See --help")),
    }
}

impl Cli {
    pub fn read() -> Self {
        let mut command = Self::command().after_help(catalog());
        let matches = command.get_matches_mut();
        Self::from_arg_matches(&matches).unwrap_or_else(|err| err.exit())
    }

    pub fn selection(&self, config: &Config) -> Result<Selection> {
        let command = self.words.first().map_or("", String::as_str);
        let args = self.words.get(1..).unwrap_or_default();
        let mut providers = Vec::new();
        let configured = || PROVIDERS.iter().filter(|p| config.get(p).is_some());
        let action = match command {
            "doctor" if !self.all && args.len() <= 1 => {
                if let Some(id) = args.first() {
                    providers.push(fetchers::find(id)?);
                } else {
                    providers.extend(PROVIDERS);
                }
                Action::Doctor
            }
            "wrapper" if !self.all && args.len() == 1 => {
                providers.push(fetchers::find(&args[0])?);
                Action::Wrapper
            }
            "all" if args.is_empty() => {
                providers.extend(configured());
                Action::Batch
            }
            "fetch" | "refresh" => {
                if self.all && args.is_empty() {
                    providers.extend(configured());
                } else if !self.all && !args.is_empty() {
                    for id in args {
                        let provider = fetchers::find(id)?;
                        if !providers.iter().any(|p| p.id == provider.id) {
                            providers.push(provider);
                        }
                    }
                } else {
                    return Err(FetchError::config("Choose --all or a list of platforms"));
                }
                if command == "refresh" {
                    Action::Refresh
                } else {
                    Action::Batch
                }
            }
            "" | "wrapper" | "doctor" | "all" => {
                return Err(FetchError::config("Invalid arguments. See --help"));
            }
            _ if self.all => return Err(FetchError::config("--all requires fetch or refresh")),
            id => {
                let p = fetchers::find(id)?;
                providers.push(p);
                if args.is_empty() {
                    Action::Summary
                } else {
                    Action::Metric(metric(p, args)?)
                }
            }
        };
        if providers.is_empty() {
            return Err(FetchError::config("No profiles configured. Run --setup"));
        }
        if self.icons.iter().any(|s| s.chars().any(char::is_control)) {
            return Err(FetchError::config("Control character in icon"));
        }
        if let Some(name) = &self.color
            && crate::output::icons::color_code(name).is_none()
        {
            return Err(FetchError::config(format!("Unknown color {name}")));
        }
        if self.format.is_some()
            && !matches!(action, Action::Wrapper | Action::Summary | Action::Batch)
        {
            return Err(FetchError::config(
                "--format requires a summary, wrapper or batch request",
            ));
        }
        if self.waybar && matches!(action, Action::Doctor | Action::Refresh) {
            return Err(FetchError::config("--waybar requires profile data"));
        }
        let live = self.refresh || matches!(action, Action::Doctor | Action::Refresh);
        if live && self.offline {
            return Err(FetchError::config("Live requests cannot run offline"));
        }
        let mode = if live {
            Mode::Refresh
        } else if self.offline {
            Mode::Offline
        } else {
            Mode::Normal
        };
        Ok(Selection {
            action,
            providers,
            mode,
        })
    }
}
