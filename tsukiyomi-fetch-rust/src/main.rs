mod cache;
mod cli;
mod config;
mod constants;
mod error;
mod fetchers;
mod http;
mod wrapper;

use cli::{Action, Cli};
use config::{Config, Profile};
use error::{FetchError, Result};
use fetchers::{Provider, Report};
use futures_util::{StreamExt, stream};
use std::{process::ExitCode, time::Instant};

const CONCURRENCY: usize = 4;

struct Outcome<'a> {
    provider: &'static Provider,
    profile: Option<&'a Profile>,
    report: Report,
    elapsed: u128,
}

async fn run(cli: &Cli, config: &Config) -> Result<bool> {
    let selection = cli.selection(config)?;
    let action = selection.action;
    let targets = selection.providers;
    let jobs = targets
        .iter()
        .copied()
        .enumerate()
        .map(|(index, provider)| async move {
            let profile = config.get(provider);
            let start = Instant::now();
            let mut report = Report::default();
            if let Some(profile) = profile {
                let metrics: &[&str] = match action {
                    Action::Doctor | Action::Refresh => &[],
                    Action::Metric(name) => &[name],
                    _ => provider.defaults,
                };
                match provider.collect(profile, metrics, selection.mode).await {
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
                }
            }
            (
                index,
                Outcome {
                    provider,
                    profile,
                    report,
                    elapsed: start.elapsed().as_millis(),
                },
            )
        });
    // Let fast providers free their slot immediately, then restore display order.
    let mut results = stream::iter(jobs)
        .buffer_unordered(CONCURRENCY)
        .collect::<Vec<_>>()
        .await;
    results.sort_unstable_by_key(|(index, _)| *index);
    let mut success = true;
    for (_, outcome) in results {
        success &= display(cli, action, outcome);
    }
    Ok(success)
}

fn display(cli: &Cli, action: Action, out: Outcome<'_>) -> bool {
    let Outcome {
        provider: p,
        profile,
        report,
        elapsed,
    } = out;
    let Some(profile) = profile else {
        if action == Action::Doctor && cli.words.len() == 1 {
            println!("{:<16} SKIP   Not configured", p.label);
            return true;
        }
        if action == Action::Wrapper {
            return true;
        }
        eprintln!("Missing {} profile. Run --setup", p.label);
        return false;
    };
    let ok = report.errors.is_empty();
    if matches!(action, Action::Doctor | Action::Refresh) {
        let status = if !ok {
            "ERROR"
        } else if !report.notes.is_empty() {
            "WARN"
        } else {
            "OK"
        };
        let info = report
            .notes
            .into_iter()
            .chain(report.errors)
            .collect::<Vec<_>>()
            .join("; ");
        println!("{:<16} {status:<6} {elapsed:>5}ms {info}", p.label);
        return ok;
    }
    if action != Action::Wrapper {
        if report.stale {
            eprintln!("{}: using stale data", p.label);
        }
        for error in &report.errors {
            eprintln!("{}: {error}", p.label);
        }
    }
    if let Action::Metric(metric) = action {
        if let Some(value) = report.values.get(metric) {
            println!("{value}");
        }
    } else {
        let color = cli
            .color
            .as_deref()
            .or(profile.color.as_deref())
            .unwrap_or("cyan");
        let icons = if cli.icons.is_empty() {
            &profile.icons
        } else {
            &cli.icons
        };
        let value = wrapper::render(p, &report.values, color, icons);
        if !value.is_empty() {
            if action == Action::Batch {
                println!("{:<16} {value}", p.label);
            } else {
                println!("{value}");
            }
        }
    }
    ok || action == Action::Wrapper
}

fn execute() -> Result<bool> {
    let cli = Cli::read();
    if cli.list || (cli.words.is_empty() && !cli.setup && !cli.all) {
        println!("{}", cli::catalog());
        return Ok(true);
    }
    config::load_env();
    if cli.setup || cli.words == ["migrate"] {
        if cli.setup && !cli.words.is_empty() {
            return Err(FetchError::config("Run --setup by itself"));
        }
        config::configure(!cli.setup)?;
        return Ok(true);
    }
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
