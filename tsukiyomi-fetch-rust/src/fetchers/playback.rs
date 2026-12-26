//! Metadata only. Don't treat a recent listen as proof of current playback.
use crate::cache::Snapshot;

pub fn idle(status: &str) -> Snapshot {
    Snapshot::new(vec![
        ("status", status.into()),
        ("now_playing", status.into()),
    ])
}

pub fn playing(artist: String, track: String, album: Option<String>) -> Snapshot {
    let mut stats = vec![
        ("status", "Playing".into()),
        ("now_playing", format!("{artist} — {track}")),
        ("artist", artist),
        ("track", track),
    ];
    if let Some(album) = album.filter(|s| !s.is_empty()) {
        stats.push(("album", album));
    }
    Snapshot::new(stats)
}
