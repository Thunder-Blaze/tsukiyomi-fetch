mod cache;
mod cli;
mod config;
mod constants;
mod error;
mod fetchers;
mod http;
mod output;

use cache::Mode;
use cli::{Action, Cli};
use config::{Config, Profile};
use error::{FetchError, Result};
use fetchers::{Provider, Report};
use futures_util::{StreamExt, stream};
use output::template::Template;
use std::{process::ExitCode, time::Instant};

const CONCURRENCY: usize = 4;

struct Request<'a> {
    provider: &'static Provider,
    profile: Option<&'a Profile>,
    template: Option<Template>,
    metrics: Vec<&'static str>,
}

struct Outcome<'a> {
    request: Request<'a>,
    report: Report,
    elapsed: u128,
}

impl<'a> Request<'a> {
    fn prepare(
        cli: &Cli,
        action: Action,
        provider: &'static Provider,
        config: &'a Config,
    ) -> Result<Self> {
        let profile = config.get(provider);
        let template =
            if !cli.json && matches!(action, Action::Summary | Action::Wrapper | Action::Batch) {
                cli.format
                    .as_deref()
                    .or_else(|| profile.and_then(|p| p.format.as_deref()))
                    .map(|s| Template::parse(provider, s))
                    .transpose()?
            } else {
                None
            };
        let metrics = match action {
            Action::Metric(name) => vec![name],
            Action::Doctor | Action::Refresh => provider.metrics().collect(),
            _ if cli.json => provider.metrics().collect(),
            _ => template
                .as_ref()
                .map_or_else(|| provider.defaults.to_vec(), Template::metrics),
        };
        Ok(Self {
            provider,
            profile,
            template,
            metrics,
        })
    }

    async fn execute(self, action: Action, mode: Mode, skip_missing: bool) -> Outcome<'a> {
        let start = Instant::now();
        let mut report = Report::default();
        if let Some(profile) = self.profile {
            match self.provider.collect(profile, &self.metrics, mode).await {
                Ok(data) => report = data,
                Err(e) => report.errors.push(e.to_string()),
            }
            if let Action::Metric(name) = action
                && report.errors.is_empty()
                && !report.values.contains_key(name)
            {
                report
                    .errors
                    .push(format!("No {name} available for this account"));
            } else if self.template.is_none()
                && report.errors.is_empty()
                && report.values.is_empty()
            {
                report
                    .errors
                    .push("No summary data available for this account".into());
            }
        } else if !skip_missing {
            report.errors.push(format!(
                "Missing {} profile. Run --setup",
                self.provider.label
            ));
        }
        Outcome {
            request: self,
            report,
            elapsed: start.elapsed().as_millis(),
        }
    }
}

async fn run(cli: &Cli, config: &Config) -> Result<bool> {
    let selection = cli.selection(config)?;
    let action = selection.action;
    let skip_missing = action == Action::Doctor && cli.words.len() == 1;
    // Validate every field before issuing the first request, including in batches.
    let requests = selection
        .providers
        .into_iter()
        .map(|provider| Request::prepare(cli, action, provider, config))
        .collect::<Result<Vec<_>>>()?;
    let jobs = requests
        .into_iter()
        .enumerate()
        .map(|(index, job)| async move {
            (
                index,
                job.execute(action, selection.mode, skip_missing).await,
            )
        });
    // Let fast providers free their slot immediately, then restore display order.
    let mut results = stream::iter(jobs)
        .buffer_unordered(CONCURRENCY)
        .collect::<Vec<_>>()
        .await;
    results.sort_unstable_by_key(|(index, _)| *index);
    let rows: Vec<_> = results.into_iter().map(|(_, row)| row).collect();
    Ok(output::display(cli, action, &rows))
}

fn execute() -> Result<bool> {
    let cli = Cli::read();
    if cli.setup || cli.words == ["migrate"] {
        if (cli.setup && !cli.words.is_empty())
            || cli.list
            || cli.plain
            || cli.json
            || cli.waybar
            || cli.format.is_some()
            || cli.all
            || cli.offline
            || cli.refresh
            || cli.color.is_some()
            || !cli.icons.is_empty()
        {
            return Err(FetchError::config("Run --setup or migrate by itself"));
        }
        config::configure(!cli.setup)?;
        return Ok(true);
    }
    if cli.list || (cli.words.is_empty() && !cli.all) {
        if cli.waybar || cli.format.is_some() || !cli.words.is_empty() {
            return Err(FetchError::config(
                "Expected a platform or --list. See --help",
            ));
        }
        if cli.json {
            println!("{}", output::catalog());
        } else {
            println!("{}", cli::catalog());
        }
        return Ok(true);
    }
    config::load_env();
    let config = Config::load()?;
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(run(&cli, &config))
}

fn main() -> ExitCode {
    match execute() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
