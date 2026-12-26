//! Waybar's custom module reads one line of JSON and interprets Pango markup.
use crate::{
    Outcome,
    cli::{Action, Cli},
};
use serde_json::{Value, json};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn tooltip(row: &Outcome<'_>) -> String {
    let request = &row.request;
    let mut lines = vec![request.provider.label.to_owned()];
    if let Some(profile) = request.profile {
        lines[0].push_str(&format!(" · {}", profile.username.trim()));
    }
    if row.report.stale {
        lines.push("Using stale data".to_owned());
    }
    // Limit the tooltip to fields the user requested, even when an endpoint
    // returns additional profile data such as a biography.
    for &key in &request.metrics {
        if let Some(value) = row.report.values.get(key) {
            lines.push(format!("{key}: {value}"));
        }
    }
    lines.extend(row.report.notes.iter().chain(&row.report.errors).cloned());
    lines.join("\n")
}

pub fn render(cli: &Cli, action: Action, rows: &[Outcome<'_>]) -> Value {
    let mut text = Vec::new();
    let mut tips = Vec::new();
    for row in rows {
        let value = row.text(cli, action);
        if row.status() == "error" || value.is_empty() {
            text.push(format!("{} —", row.request.provider.label));
        } else {
            text.push(value);
        }
        tips.push(tooltip(row));
    }
    let class = if rows.iter().all(|r| r.status() == "error") {
        "error"
    } else if rows.iter().any(|r| !r.report.errors.is_empty()) {
        "partial"
    } else if rows.iter().any(|r| r.report.stale) {
        "stale"
    } else if rows.iter().any(|r| !r.report.notes.is_empty()) {
        "warn"
    } else {
        "ok"
    };
    json!({
        "text":escape(&text.join("  ·  ")),
        "tooltip":escape(&tips.join("\n\n")),
        "class":class,
        "alt": if rows.len()==1 { rows[0].request.provider.id } else { "batch" }
    })
}
