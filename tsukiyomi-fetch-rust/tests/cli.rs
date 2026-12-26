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

fn parse_line(text: &str) -> serde_json::Value {
    assert_eq!(text.lines().count(), 1);
    assert!(!text.contains('\x1b'));
    serde_json::from_str(text).unwrap()
}

#[test]
fn templates_select_sources_and_preserve_direct_values() {
    let home = Home::new();
    home.config(
        "[github]\nusername='octocat'\ncolor='green'\nformat='{{{username}}} ★ {stars} {language}'",
    );
    // Only the repository endpoint is cached. No profile, PR or issue calls are needed.
    home.save("github-stars", "octocat", json!({"stars":"42","forks":"4"}));
    let (output, err) = home.run(&["github", "--plain", "--offline"], true);
    assert_eq!(output.trim(), "{octocat} ★ 42 —");
    assert!(err.is_empty());
    let (output, _) = home.run(&["wrapper", "github", "--offline"], true);
    assert!(output.contains("\x1b[0;32m{octocat} ★ 42 —"));
    let (output, _) = home.run(
        &[
            "github",
            "--format",
            "{platform} {forks}/{stars}",
            "--plain",
            "--offline",
        ],
        true,
    );
    assert_eq!(output.trim(), "github 4/42");
    let (output, _) = home.run(&["github", "stars", "--offline"], true);
    assert_eq!(output.trim(), "42");
    let (output, _) = home.run(&["github", "stars", "--json", "--offline"], true);
    let obj = parse_line(&output);
    assert_eq!(obj["stats"], json!({"stars":42}));
    assert_eq!(obj["cached"], true);
    // A summary with no metric fields doesn't even need a saved response.
    home.config("[github]\nusername='other'");
    assert_eq!(
        home.run(&["github", "--format", "{username}", "--offline"], true)
            .0
            .trim(),
        "other"
    );
}

#[test]
fn plain_output_and_template_errors_are_predictable() {
    let home = Home::new();
    home.config("[codeforces]\nusername='tourist'\nicons=['#']\ncolor='blue'");
    home.save(
        "codeforces-rating",
        "tourist",
        json!({"rating":"3333","maxrating":"3999","rank":"legendary grandmaster"}),
    );
    let (out, _) = home.run(&["codeforces", "--plain", "--offline"], true);
    assert_eq!(out.trim(), "rating=3333 maxrating=3999");
    for args in [
        vec!["codeforces", "--offline", "--json", "--waybar"],
        vec!["codeforces", "--offline", "--plain", "--json"],
        vec!["codeforces", "--offline", "--format", "{unknown}"],
        vec!["codeforces", "rank", "--offline", "--format", "{rank}"],
        vec!["codeforces", "--offline", "--format", "{rank}", "--json"],
        vec![
            "fetch",
            "codeforces",
            "github",
            "--offline",
            "--format",
            "{rank}",
        ],
    ] {
        let (out, err) = home.run(&args, false);
        assert!(out.is_empty() && !err.is_empty());
    }
    home.config("[codeforces]\nusername='tourist'\nformat='{stars}'");
    assert!(
        home.run(&["codeforces", "--offline"], false)
            .1
            .contains("unknown field")
    );
}

#[test]
fn json_distinguishes_counts_text_booleans_stale_and_partial_results() {
    let home = Home::new();
    home.config("[instagram]\nusername='test'\ncache='0s'\n[github]\nusername='one'");
    home.save(
        "instagram-followers",
        "test",
        json!({"followers":"1.2M","following":"7","verified":"true","bio":"1975"}),
    );
    home.save(
        "github-repos",
        "one",
        json!({"repos":"3","followers":"0","unexpected":"ignored"}),
    );
    let (out, err) = home.run(
        &[
            "fetch",
            "instagram",
            "github",
            "chess",
            "--json",
            "--offline",
        ],
        false,
    );
    assert!(err.is_empty());
    let rows = parse_line(&out);
    assert_eq!(rows[0]["platform"], "instagram");
    assert_eq!(
        rows[0]["stats"],
        json!({"followers":"1.2M","following":7,"verified":true,"bio":"1975"})
    );
    assert_eq!(rows[0]["stale"], true);
    assert_eq!(rows[0]["status"], "stale");
    assert_eq!(rows[1]["platform"], "github");
    assert_eq!(rows[1]["stats"], json!({"repos":3,"followers":0}));
    assert_eq!(rows[1]["status"], "partial");
    assert_eq!(rows[2]["platform"], "chess");
    assert_eq!(rows[2]["status"], "error");
    assert!(rows[2]["username"].is_null());
    assert!(rows[2]["errors"][0].as_str().unwrap().contains("--setup"));
}

#[test]
fn waybar_escapes_pango_and_exposes_unavailable_data() {
    let home = Home::new();
    home.config("[listenbrainz]\nusername='a&b'\nformat='{artist} • {track}'\ncolor='red'");
    home.save(
        "listenbrainz-now_playing",
        "a&b",
        json!({"artist":"A & B","track":"<i>2024</i>\nline two","album":"unrequested"}),
    );
    let (out, err) = home.run(&["listenbrainz", "--waybar", "--offline"], true);
    let obj = parse_line(&out);
    assert!(err.is_empty());
    assert_eq!(obj["text"], "A &amp; B • &lt;i&gt;2024&lt;/i&gt; line two");
    assert_eq!(obj["class"], "ok");
    let tip = obj["tooltip"].as_str().unwrap();
    assert!(tip.contains("a&amp;b") && !tip.contains("unrequested"));
    let (out, _) = home.run(
        &["fetch", "listenbrainz", "chess", "--waybar", "--offline"],
        true,
    );
    let batch = parse_line(&out);
    assert_eq!(batch["class"], "partial");
    assert_eq!(batch["alt"], "batch");
    let (out, _) = home.run(&["chess", "--waybar", "--offline"], true);
    let error = parse_line(&out);
    assert_eq!(error["class"], "error");
    assert!(error["tooltip"].as_str().unwrap().contains("--setup"));
}

#[test]
fn machine_readable_catalog_and_doctor_work_before_setup() {
    let home = Home::new();
    let list = parse_line(&home.run(&["--list", "--json"], true).0);
    let all = list.as_array().unwrap();
    assert_eq!(all.len(), 20);
    assert!(
        all.iter()
            .any(|p| p["platform"] == "lastfm" && p["credentials"] == json!(["LASTFM_API_KEY"]))
    );
    let doctor = parse_line(&home.run(&["doctor", "--json"], true).0);
    assert_eq!(doctor.as_array().unwrap().len(), all.len());
    assert!(
        doctor
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["status"] == "skip")
    );
}

#[test]
fn missing_direct_metric_is_an_error_without_unrelated_stats() {
    let home = Home::new();
    home.config("[instagram]\nusername='test'");
    home.save(
        "instagram-followers",
        "test",
        json!({"followers":"123","following":"7"}),
    );
    let (out, _) = home.run(&["instagram", "bio", "--json", "--offline"], false);
    let row = parse_line(&out);
    assert_eq!(row["stats"], json!({}));
    assert_eq!(row["status"], "error");
    assert!(row["errors"][0].as_str().unwrap().contains("No bio"));
}

#[test]
fn relative_home_never_falls_back_to_the_real_profile() {
    let home = Home::new();
    let output = Command::new(env!("CARGO_BIN_EXE_tsukiyomi-fetch"))
        .current_dir(home.0.path())
        .env("TSUKIYOMI_HOME", "relative")
        .args(["github", "--offline"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("absolute path")
    );
}

#[test]
fn reports_every_required_credential_without_network_access() {
    let home = Home::new();
    let list = parse_line(&home.run(&["--list", "--json"], true).0);
    let mut command = Command::new(env!("CARGO_BIN_EXE_tsukiyomi-fetch"));
    let mut profiles = String::new();
    let mut required = std::collections::BTreeMap::new();
    for p in list.as_array().unwrap() {
        if let Some(key) = p["credentials"][0].as_str() {
            let id = p["platform"].as_str().unwrap();
            let user = match id {
                "spotify" => "me",
                "wakatime" => "current",
                _ => "123",
            };
            profiles.push_str(&format!("[{id}]\nusername='{user}'\n"));
            required.insert(id, key);
            command.env_remove(key);
        }
    }
    home.config(&profiles);
    let output = command
        .env("TSUKIYOMI_HOME", home.0.path())
        .args(["refresh", "--all", "--json"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let rows = parse_line(&String::from_utf8(output.stdout).unwrap());
    assert_eq!(rows.as_array().unwrap().len(), required.len());
    for row in rows.as_array().unwrap() {
        let key = required[row["platform"].as_str().unwrap()];
        assert_eq!(row["errors"].as_array().unwrap().len(), 1);
        assert!(row["errors"][0].as_str().unwrap().contains(key));
    }
}

#[test]
fn summary_includes_players_who_only_play_daily_chess() {
    let home = Home::new();
    home.config("[chess]\nusername='test'");
    home.save("chess-rapid", "test", json!({"daily":"1201"}));
    let (out, _) = home.run(&["chess.com", "--plain", "--offline"], true);
    assert_eq!(out.trim(), "daily=1201");
}
