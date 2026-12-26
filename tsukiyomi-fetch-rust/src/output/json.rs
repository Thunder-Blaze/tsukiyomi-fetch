use crate::{Outcome, cli::Action, fetchers::PROVIDERS};
use serde_json::{Map, Number, Value, json};

pub fn catalog() -> Value {
    Value::Array(
        PROVIDERS
            .iter()
            .map(|p| {
                json!({
                    "platform":p.id, "label":p.label, "username_hint":p.prompt,
                    "metrics":p.metrics().collect::<Vec<_>>(), "defaults":p.defaults,
                    "credentials":p.required, "cache_seconds":p.ttl
                })
            })
            .collect(),
    )
}

// Keep textual metadata such as a numeric song title intact. Counts can also
// arrive as rounded or unranked labels, which can't be converted losslessly.
fn typed(key: &str, value: &str) -> Value {
    match key {
        "verified" => {
            if let Ok(b) = value.parse::<bool>() {
                return Value::Bool(b);
            }
        }
        "artist" | "track" | "album" | "now_playing" | "status" | "top_artist" | "top_artists"
        | "top_track" | "top_tracks" | "language" | "editor" | "bio" | "top_recent_game"
        | "favorite_genre" => {}
        _ => {
            if let Ok(n) = value.parse::<Number>() {
                return Value::Number(n);
            }
        }
    }
    Value::String(value.to_owned())
}

fn record(action: Action, row: &Outcome<'_>) -> Value {
    let report = &row.report;
    let stats: Map<_, _> = row
        .request
        .metrics
        .iter()
        .filter_map(|&key| {
            report
                .values
                .get(key)
                .map(|s| (key.to_owned(), typed(key, s)))
        })
        .collect();
    let mut object = json!({
        "platform":row.request.provider.id,
        "username":row.request.profile.map(|p| p.username.trim()),
        "stats":stats, "status":row.status(),
        "cached":report.cached && !report.live, "stale":report.stale,
        "notes":report.notes, "errors":report.errors
    });
    if matches!(action, Action::Doctor | Action::Refresh) {
        object["elapsed_ms"] = json!(row.elapsed);
    }
    object
}

pub fn render(action: Action, batch: bool, rows: &[Outcome<'_>]) -> Value {
    if batch {
        Value::Array(rows.iter().map(|row| record(action, row)).collect())
    } else {
        record(action, &rows[0])
    }
}
