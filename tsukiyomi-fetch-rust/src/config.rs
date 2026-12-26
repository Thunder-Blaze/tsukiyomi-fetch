//! Read the legacy file until a TOML profile file exists. Migration never removes
//! or writes the old file, and setup edits only the selected username fields.
use crate::{
    constants,
    error::{FetchError, Result},
    fetchers::{self, PROVIDERS, Provider},
};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::PathBuf,
};
use tempfile::NamedTempFile;
use toml_edit::{DocumentMut, value};

const TOML: &str = "tsukiyomi-fetch.toml";

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    #[serde(default)]
    pub username: String,
    pub cache: Option<String>,
    pub color: Option<String>,
    pub format: Option<String>,
    #[serde(default)]
    pub icons: Vec<String>,
}

#[derive(Default, Debug)]
pub struct Config {
    profiles: BTreeMap<String, Profile>,
}

impl Profile {
    pub fn ttl(&self, p: &Provider) -> Result<u64> {
        match &self.cache {
            Some(duration) => parse_ttl(duration).ok_or_else(|| {
                FetchError::config(format!(
                    "Invalid cache duration for {}. Use 15s, 5m, 1h, or 1d",
                    p.id
                ))
            }),
            None => Ok(p.ttl),
        }
    }
}

fn parse_ttl(raw: &str) -> Option<u64> {
    let (digits, unit) = raw.split_at_checked(raw.len().checked_sub(1)?)?;
    let factor = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86400,
        _ => return None,
    };
    digits.parse::<u64>().ok()?.checked_mul(factor)
}

pub fn home_dir() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("TSUKIYOMI_HOME") {
        return Some(PathBuf::from(path))
            .filter(|p| p.is_absolute())
            .ok_or_else(|| FetchError::config("TSUKIYOMI_HOME must be an absolute path"));
    }
    dirs::home_dir().ok_or_else(|| FetchError::config("Could not determine home directory"))
}

fn directory() -> Result<PathBuf> {
    Ok(home_dir()?.join(constants::CONFIG_DIR))
}

fn optional_read(path: PathBuf) -> Result<Option<String>> {
    match fs::read_to_string(&path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(FetchError::config(format!(
            "Cannot read {}: {e}",
            path.display()
        ))),
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let dir = directory()?;
        if let Some(text) = optional_read(dir.join(TOML))? {
            Self::parse(&text)
        } else {
            Ok(Self::legacy(
                &optional_read(dir.join(constants::CONFIG_FILE))?.unwrap_or_default(),
            ))
        }
    }

    fn parse(text: &str) -> Result<Self> {
        let profiles: BTreeMap<String, Profile> = toml_edit::de::from_str(text)
            .map_err(|e| FetchError::config(format!("{TOML}: {}", e.message())))?;
        for (id, profile) in &profiles {
            let provider = fetchers::find(id)?;
            if id != provider.id {
                return Err(FetchError::config(format!(
                    "Use [{}] in {TOML}",
                    provider.id
                )));
            }
            profile.ttl(provider)?;
            if profile.username.chars().any(char::is_control)
                || profile
                    .icons
                    .iter()
                    .any(|icon| icon.chars().any(char::is_control))
            {
                return Err(FetchError::config(format!(
                    "Control character in {id} profile"
                )));
            }
            if let Some(color) = &profile.color
                && crate::output::icons::color_code(color).is_none()
            {
                return Err(FetchError::config(format!("Invalid color for {id}")));
            }
        }
        Ok(Self { profiles })
    }

    fn legacy(text: &str) -> Self {
        let mut config = Self::default();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or_default();
            if let Some((key, user)) = line.split_once('=')
                && let Ok(provider) = fetchers::find(key.trim())
                && !user.trim().is_empty()
                && !user.trim().chars().any(char::is_control)
            {
                config.profiles.insert(
                    provider.id.into(),
                    Profile {
                        username: user.trim().into(),
                        ..Profile::default()
                    },
                );
            }
        }
        config
    }

    pub fn get(&self, p: &Provider) -> Option<&Profile> {
        self.profiles
            .get(p.id)
            .filter(|profile| !profile.username.trim().is_empty())
    }

    fn document(&self) -> DocumentMut {
        let mut doc = DocumentMut::new();
        for (id, profile) in &self.profiles {
            set_username(&mut doc, id, &profile.username);
        }
        doc
    }
}

fn set_username(doc: &mut DocumentMut, id: &str, user: &str) {
    if !doc.contains_key(id) {
        doc[id] = toml_edit::table();
    }
    doc[id]["username"] = value(user);
}

pub fn configure(migrate_only: bool) -> Result<()> {
    let dir = directory()?;
    let path = dir.join(TOML);
    let prior = optional_read(path.clone())?;
    if migrate_only && prior.is_some() {
        return Err(FetchError::config(format!(
            "{} already exists",
            path.display()
        )));
    }
    let config = Config::load()?;
    let mut doc = match &prior {
        Some(text) => text
            .parse::<DocumentMut>()
            .map_err(|e| FetchError::config(e.message()))?,
        None => config.document(),
    };
    if migrate_only {
        if config.profiles.is_empty() {
            return Err(FetchError::config("No legacy profiles found"));
        }
    } else {
        println!("Press Enter to skip a profile or keep its current setting.");
        for provider in PROVIDERS {
            let current = config.get(provider).map_or("", |p| p.username.as_str());
            print!("{} {} [{}]: ", provider.label, provider.prompt, current);
            io::stdout().flush()?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            if !input.trim().is_empty() {
                set_username(&mut doc, provider.id, input.trim());
            }
        }
    }
    let output = doc.to_string();
    Config::parse(&output)?;
    fs::create_dir_all(&dir)?;
    let mut file = NamedTempFile::new_in(&dir)?;
    file.write_all(output.as_bytes())?;
    if prior.is_none() {
        file.persist_noclobber(&path)
    } else {
        file.persist(&path)
    }
    .map_err(|e| FetchError::config(format!("Saving {}: {}", path.display(), e.error)))?;
    println!("Saved {}", path.display());
    Ok(())
}

pub fn load_env() {
    if let Ok(path) = directory() {
        let _ = dotenv::from_path(path.join(".env"));
    }
    if std::env::var_os("TSUKIYOMI_HOME").is_none() {
        let _ = dotenv::dotenv();
    }
}

pub fn token(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

pub fn required_token(name: &str) -> Result<String> {
    token(name).ok_or_else(|| FetchError::config(format!("Set {name} in ~/.config/fastfetch/.env")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrates_legacy_names_and_preserves_ids_as_strings() {
        let old = Config::legacy("GitHub=octocat\nSteam=00123 # test\nAniList=\n");
        let doc = old.document().to_string();
        let cfg = Config::parse(&doc).unwrap();
        assert_eq!(cfg.profiles["steam"].username, "00123");
        assert_eq!(cfg.profiles["github"].username, "octocat");
        assert_eq!(cfg.profiles.len(), 2);
    }
    #[test]
    fn validates_profiles_and_durations() {
        for (spec, seconds) in [
            ("15s", 15),
            ("2m", 120),
            ("6h", 21600),
            ("1d", 86400),
            ("0s", 0),
        ] {
            assert_eq!(parse_ttl(spec), Some(seconds));
        }
        for invalid in ["", "15", "3週間", "-1m", "9999999999999999999d"] {
            assert!(parse_ttl(invalid).is_none());
        }
        for text in [
            "[unknown]",
            "[github]\ncache = 'xx'",
            "[github]\ncolour='green'",
        ] {
            assert!(Config::parse(text).is_err());
        }
    }
}
