//! End-to-end checks use a disposable home and never need live credentials.
use serde_json::json;
use std::{fs, process::Command};
use tempfile::TempDir;

struct Home(TempDir);

impl Home {
    fn new() -> Self {
        let home = Self(tempfile::tempdir().unwrap());
        for dir in [".config/fastfetch", ".cache/fastfetch/tsukiyomi"] {
            fs::create_dir_all(home.0.path().join(dir)).unwrap();
        }
        home
    }
    fn config(&self, text: &str) {
        fs::write(
            self.0.path().join(".config/fastfetch/tsukiyomi-fetch.toml"),
            text,
        )
        .unwrap();
    }
    fn save(&self, key: &str, user: &str, values: serde_json::Value) {
        let record = json!({"user":user,"timestamp":chrono::Utc::now().timestamp_millis(),
            "data":{"values":values,"note":null}});
        fs::write(
            self.0
                .path()
                .join(format!(".cache/fastfetch/tsukiyomi/{key}.json")),
            record.to_string(),
        )
        .unwrap();
    }
    fn run(&self, args: &[&str], success: bool) -> (String, String) {
        let result = Command::new(env!("CARGO_BIN_EXE_tsukiyomi-fetch"))
            .current_dir(self.0.path())
            .env("TSUKIYOMI_HOME", self.0.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.success(), success, "{args:?}: {result:?}");
        (
            String::from_utf8(result.stdout).unwrap(),
            String::from_utf8(result.stderr).unwrap(),
        )
    }
}

#[test]
fn migration_is_non_destructive_and_preserves_legacy_commands() {
    let home = Home::new();
    let original = "Simkl=42 # comment\nMyAnimeList=profile\n";
    let dir = home.0.path().join(".config/fastfetch");
    let legacy = dir.join("tsukiyomi-fetch.conf");
    let toml = dir.join("tsukiyomi-fetch.toml");
    fs::write(&legacy, original).unwrap();
    home.save(
        "simkl-totalhours",
        "42",
        json!({"movies_completed":"12","movies_hours":"30"}),
    );
    home.save(
        "myanimelist-anime_total",
        "profile",
        json!({"anime_total":"45"}),
    );
    assert_eq!(
        home.run(&["simkl", "movies", "hours", "--offline"], true)
            .0
            .trim(),
        "30"
    );
    home.run(&["migrate"], true);
    let converted = fs::read_to_string(&toml).unwrap();
    assert!(converted.contains("[myanimelist]"));
    home.run(&["migrate"], false);
    assert_eq!(fs::read_to_string(&legacy).unwrap(), original);
    assert_eq!(fs::read_to_string(&toml).unwrap(), converted);
    assert_eq!(
        home.run(&["myanimelist", "anime_count", "--offline"], true)
            .0
            .trim(),
        "45"
    );
    assert_eq!(
        home.run(&["simkl", "movies", "--offline"], true).0.trim(),
        "12"
    );
}

#[test]
fn batch_orders_and_deduplicates_while_preserving_partial_success() {
    let home = Home::new();
    home.config("[codechef]\nusername='chef'\n[leetcode]\nusername='user'\ncache='2h'\nicons=['rank']\ncolor='green'");
    home.save("leetcode-rank", "user", json!({"rank":"17"}));
    home.save(
        "codechef-rating",
        "chef",
        json!({"rating":"1456","maxrating":"1500"}),
    );
    let (output, err) = home.run(
        &[
            "fetch",
            "leetcode",
            "codechef",
            "leetcode",
            "github",
            "--offline",
        ],
        false,
    );
    assert_eq!(output.lines().count(), 2);
    assert!(output.starts_with("LeetCode") && output.contains("\x1b[0;32mrank"));
    assert!(output.contains("1456") && err.contains("GitHub"));
    let (output, _) = home.run(
        &["wrapper", "leetcode", "--icons", "custom", "--offline"],
        true,
    );
    assert!(output.contains("custom") && !output.contains("rank"));
}

#[test]
fn invalid_requests_fail_without_fetching_or_exposing_credentials() {
    let home = Home::new();
    home.config("[leetcode]\nusername='test'");
    home.run(&["leetcode", "bogus", "--offline"], false);
    home.run(&["doctor", "--offline"], false);
    home.run(&["refresh", "--all", "--offline"], false);
    home.run(&["fetch", "--all", "github"], false);
    home.config("[leetcode]\nusername='test'\napi_key = 'secret-value'");
    let (_, err) = home.run(&["all", "--offline"], false);
    assert!(!err.contains("secret-value"));
}

#[test]
fn diagnostics_report_a_missing_key_only_once_across_endpoints() {
    let home = Home::new();
    home.config("[lastfm]\nusername='example'");
    let result = Command::new(env!("CARGO_BIN_EXE_tsukiyomi-fetch"))
        .env("TSUKIYOMI_HOME", home.0.path())
        .env_remove("LASTFM_API_KEY")
        .args(["doctor", "lastfm"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let out = String::from_utf8(result.stdout).unwrap();
    assert_eq!(out.matches("LASTFM_API_KEY").count(), 1);
}
