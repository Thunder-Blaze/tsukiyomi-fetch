pub mod icons;
mod json;
pub mod template;
mod waybar;
pub use json::catalog;

use crate::{
    Outcome,
    cli::{Action, Cli},
};

impl Outcome<'_> {
    fn status(&self) -> &'static str {
        let report = &self.report;
        if !report.errors.is_empty() {
            if report.values.is_empty() {
                "error"
            } else {
                "partial"
            }
        } else if self.request.profile.is_none() {
            "skip"
        } else if report.stale {
            "stale"
        } else if !report.notes.is_empty() {
            "warn"
        } else {
            "ok"
        }
    }

    fn text(&self, cli: &Cli, action: Action) -> String {
        let p = self.request.provider;
        let Some(profile) = self.request.profile else {
            return String::new();
        };
        let values = &self.report.values;
        if let Action::Metric(key) = action {
            return values.get(key).cloned().unwrap_or_default();
        }
        let color = cli.color.as_deref().or(profile.color.as_deref());
        if let Some(template) = &self.request.template {
            let text = template.render(p, &profile.username, &self.report);
            if !cli.plain
                && !cli.waybar
                && let Some(code) = color.and_then(icons::color_code)
            {
                return format!("\x1b[0;{code}m{text}\x1b[0m");
            }
            return text;
        }
        if cli.plain {
            return p
                .defaults
                .iter()
                .filter_map(|&key| values.get(key).map(|value| format!("{key}={value}")))
                .collect::<Vec<_>>()
                .join(" ");
        }
        let glyphs = if cli.icons.is_empty() {
            &profile.icons
        } else {
            &cli.icons
        };
        icons::render(
            p,
            values,
            (!cli.waybar).then_some(color.unwrap_or("cyan")),
            glyphs,
        )
    }

    fn print(&self, cli: &Cli, action: Action) {
        let label = self.request.provider.label;
        let report = &self.report;
        if matches!(action, Action::Doctor | Action::Refresh) {
            if self.request.profile.is_none() && report.errors.is_empty() {
                println!("{label:<16} SKIP   Not configured");
                return;
            }
            let info = report
                .notes
                .iter()
                .chain(&report.errors)
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join("; ");
            println!(
                "{label:<16} {:<7} {:>5}ms {info}",
                self.status().to_uppercase(),
                self.elapsed
            );
            return;
        }
        if action != Action::Wrapper {
            if report.stale {
                eprintln!("{label}: using stale data");
            }
            for error in &report.errors {
                eprintln!("{label}: {error}");
            }
        }
        if self.status() == "error" {
            return;
        }
        let text = self.text(cli, action);
        if !text.is_empty() {
            if action == Action::Batch {
                println!("{label:<16} {text}");
            } else {
                println!("{text}");
            }
        }
    }
}

pub fn display(cli: &Cli, action: Action, rows: &[Outcome<'_>]) -> bool {
    if cli.json {
        let batch = matches!(action, Action::Batch | Action::Refresh)
            || (action == Action::Doctor && cli.words.len() == 1);
        println!("{}", json::render(action, batch, rows));
    } else if cli.waybar {
        // Waybar hides nonzero exits. Encode fetch failures in the class and tooltip.
        println!("{}", waybar::render(cli, action, rows));
        return true;
    } else {
        for row in rows {
            row.print(cli, action);
        }
        if action == Action::Wrapper {
            return true;
        }
    }
    rows.iter().all(|row| row.report.errors.is_empty())
}
