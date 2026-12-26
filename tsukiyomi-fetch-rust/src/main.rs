mod cache;
mod config;
mod constants;
mod error;
mod fetchers;
mod http;
mod wrapper;

use cache::Mode;
use error::{FetchError, Result};
use fetchers::{PROVIDERS, Provider};
use std::{env, time::Instant};

fn help() {
    println!(
        "tsukiyomi-fetch <platform> <metric> [--offline | --refresh]
tsukiyomi-fetch simkl <movies|tv|anime> [hours|completed]
tsukiyomi-fetch wrapper <platform> [--color NAME] [--icon GLYPH ...]
tsukiyomi-fetch doctor [platform]
tsukiyomi-fetch --setup | --version | --help\n"
    );
    for provider in PROVIDERS {
        println!(
            "  {:<14} {}",
            provider.id,
            provider.metrics().collect::<Vec<_>>().join(", ")
        );
    }
}

fn doctor(target: Option<&String>) -> Result<()> {
    let providers = match target {
        Some(id) => std::slice::from_ref(fetchers::find(id)?),
        None => PROVIDERS,
    };
    let mut failed = false;
    for p in providers {
        let Some(user) = config::get_config_value(p.label) else {
            println!("{:<16} SKIP   Not configured", p.label);
            failed |= target.is_some();
            continue;
        };
        let start = Instant::now();
        let report = p.collect(&user, &[], Mode::Refresh)?;
        let status = if !report.errors.is_empty() {
            failed = true;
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
        println!(
            "{:<16} {status:<6} {:>5}ms {info}",
            p.label,
            start.elapsed().as_millis()
        );
    }
    if failed {
        return Err(FetchError::config("Some provider checks failed"));
    }
    Ok(())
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

fn run() -> Result<()> {
    config::load_env();
    let mut args: Vec<_> = env::args().skip(1).collect();
    let offline = args.iter().any(|a| a == "--offline");
    let refresh = args.iter().any(|a| a == "--refresh");
    if offline && refresh {
        return Err(FetchError::config("Choose --refresh or --offline"));
    }
    args.retain(|a| a != "--offline" && a != "--refresh");
    let mode = if offline {
        Mode::Offline
    } else if refresh {
        Mode::Refresh
    } else {
        Mode::Normal
    };
    let command = args.first().map_or("--help", String::as_str);
    match command {
        "--help" | "-h" => {
            help();
            return Ok(());
        }
        "--version" | "-V" => {
            println!("tsukiyomi-fetch {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        "--setup" => return config::setup(),
        "doctor" if offline => return Err(FetchError::config("doctor requires a live connection")),
        "doctor" => return doctor(args.get(1)),
        _ => {}
    }
    let wrapper = command == "wrapper";
    let index = usize::from(wrapper);
    let platform = args
        .get(index)
        .ok_or_else(|| FetchError::config("Expected a platform"))?;
    let p = fetchers::find(platform)?;
    let rest = &args[index + 1..];
    let user = match config::get_config_value(p.label) {
        Some(user) => user,
        None if wrapper => return Ok(()),
        None => {
            return Err(FetchError::config(format!(
                "Missing {} profile. Run --setup",
                p.label
            )));
        }
    };
    if wrapper {
        let report = p.collect(&user, p.defaults, mode)?;
        println!("{}", wrapper::render(p, &report.values, rest));
    } else {
        let key = metric(p, rest)?;
        let report = p.collect(&user, &[key], mode)?;
        if report.stale {
            eprintln!("Using stale data for {}", p.label);
        }
        if let Some(value) = report.values.get(key) {
            println!("{value}");
        } else {
            return Err(FetchError::api(
                p.label,
                report
                    .errors
                    .first()
                    .cloned()
                    .unwrap_or_else(|| format!("No {key} available")),
            ));
        }
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
