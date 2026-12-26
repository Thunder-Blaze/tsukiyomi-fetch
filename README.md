<div align="center">

# ⚡ Tsukiyomi Fetch

*A personalized Fastfetch configuration with dynamic online statistics*

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![GitHub stars](https://img.shields.io/github/stars/Thunder-Blaze/Tsukiyomi-Fetch?style=social)](https://github.com/Thunder-Blaze/Tsukiyomi-Fetch/stargazers)
[![GitHub forks](https://img.shields.io/github/forks/Thunder-Blaze/Tsukiyomi-Fetch?style=social)](https://github.com/Thunder-Blaze/Tsukiyomi-Fetch/network/members)

Custom configuration and statistics script for [Fastfetch](https://github.com/fastfetch-cli/fastfetch), designed to display personalized system and online profile stats in a clean and minimal way with beautiful anime-themed visuals.

<img src="assets/Preview4.webp" width="80%" alt="Fastfetch Preview"/>

</div>

Tsukiyomi Fetch reads statistics from **20 services** and displays them in the terminal, [Fastfetch](https://github.com/fastfetch-cli/fastfetch), or [Waybar](https://github.com/Alexays/Waybar). Use the same profiles for an individual metric, a template, a batch of profiles, or structured JSON.

See the [release notes](CHANGELOG.md) for changes through v0.3.0 and the [Rust development guide](tsukiyomi-fetch-rust/README.md) for the provider architecture.

## Installation

### Fastfetch on Linux

Install Fastfetch, Git, Bash, and Rust 1.89 or newer with Cargo. The default Linux TLS backend also needs pkg-config and the OpenSSL development headers. A Nerd Font provides the default icons.

```bash
git clone --depth 1 https://github.com/Thunder-Blaze/Tsukiyomi-Fetch.git
cd Tsukiyomi-Fetch
bash installer.sh
"$HOME/.config/fastfetch/tsukiyomi-fetch" --version
fastfetch
```

The installer compiles the locked release, backs up the existing files it manages in `~/.config/fastfetch/backup.*`, installs both layouts and one image, then runs interactive setup. Extra images are optional. Decline the download to use the bundled image. The checked-in Linux executable is an older version. Only `bash installer.sh --bundled` selects it.

The commands below assume the executable is on your `PATH`. For the Linux installer, add the following line to your shell profile or use the full path.

```bash
export PATH="$HOME/.config/fastfetch:$PATH"
```

### CLI only, including Windows

From the repository root, use Cargo to install the current checkout into its normal binary directory. This leaves your Fastfetch layouts untouched.

```sh
cargo install --locked --path tsukiyomi-fetch-rust
tsukiyomi-fetch --setup
tsukiyomi-fetch --list
tsukiyomi-fetch doctor
```

### Upgrading or removing

If you already have a `tsukiyomi-fetch.conf` file, `tsukiyomi-fetch migrate` copies recognized profiles to TOML and leaves the old file in place. It refuses to replace an existing TOML file. Interactive setup also imports legacy profiles on first use.

For the Linux installer, run `bash uninstaller.sh` to remove the executable. Add `--purge` to remove profiles and the application's cache as well. Both preserve `.env`, backups, layouts, and images. Remove the command modules from your Fastfetch configuration if you no longer use them. For a Cargo installation, run `cargo uninstall tsukiyomi-fetch`.

## Configuration

The Rust CLI reads `~/.config/fastfetch/tsukiyomi-fetch.toml` and falls back to `tsukiyomi-fetch.conf` when TOML is absent. Use lowercase section names and quote numeric IDs. Only sections with a username are active. Press Enter at a setup prompt to keep its current setting.

```toml
[github]
username = "octocat"
format = " {repos}   {prs}   {stars}   {followers}"
color = "green"
cache = "1h"

[leetcode]
username = "neal_wu"
format = "Easy {easy} • Medium {medium} • Hard {hard}"
```

Copy selected sections from [the example profiles](examples/profiles.toml) and replace the usernames. For an isolated configuration and cache, set `TSUKIYOMI_HOME` to an absolute directory. The paths above and below will be relative to that directory.

### Commands

```bash
tsukiyomi-fetch --list
tsukiyomi-fetch github stars
tsukiyomi-fetch github --format '{username} has {stars} stars'
tsukiyomi-fetch wrapper github --color green
tsukiyomi-fetch leetcode --plain
tsukiyomi-fetch fetch github leetcode chess --json
tsukiyomi-fetch all --offline
tsukiyomi-fetch github --refresh
tsukiyomi-fetch refresh --all
tsukiyomi-fetch doctor instagram
```

- A single metric prints its value. A platform on its own uses the template or default summary. `wrapper` keeps unavailable profiles quiet for Fastfetch.
- `fetch` runs up to four providers at once, removes duplicates, and keeps the requested order. `all` uses configured profiles in catalog order. Successful rows are retained on partial failure.
- `--format` takes precedence over the profile template. Use `{platform}`, `{username}`, and any metric listed by `--list`. Only the needed endpoints are requested. Use `{{` and `}}` for literal braces. Missing optional values appear as `—`. Unknown fields fail before fetching.
- `--plain` removes automatic colors and icons. Default summaries use `key=value` pairs. Characters you put in a template are preserved.
- Without a template, set `icons = ["Repos", "PRs", "Stars", "Followers"]` or repeat `--icon` to change glyphs. `--color` selects black, red, green, yellow, blue, magenta, cyan, or white. Color applies to the icons or the whole template.

### JSON

Use `--json` for all published statistics, independently of the profile template. Add a metric to limit the response to one field. For example, `tsukiyomi-fetch github stars --json` can return

```json
{"platform":"github","username":"octocat","stats":{"stars":42},"cached":true,"stale":false,"status":"ok","notes":[],"errors":[]}
```

A single profile yields an object. `fetch`, `all`, `refresh`, and a full `doctor` report return ordered arrays. `--list --json` prints the provider catalog without reading credentials. Counts and scores use numbers when available. Rounded counts such as `1.2M` and textual labels stay strings. Optional fields may be absent. `cached` means all returned data came from disk. `stale` means at least one response expired.

Provider failures are included in `errors` and return a nonzero exit status. Use `status` to distinguish `ok`, `warn`, `stale`, `partial`, `error`, and `skip`. Invalid arguments and configuration errors go to standard error.

### Fastfetch and Waybar

Merge the `modules` in [the Linux example](examples/fastfetch.jsonc) or [the Windows example](examples/fastfetch-windows.jsonc) into your configuration. The Linux example uses the installer path. The Windows example uses `tsukiyomi-fetch.exe` from `PATH`. Two complete Linux layouts are in [fastfetch](fastfetch).

For Waybar, merge [the custom module](examples/waybar.jsonc) into your configuration and add `custom/tsukiyomi` to a module list. To inspect it directly, run

```bash
tsukiyomi-fetch github --waybar --format '★ {stars}  •  {repos} repos'
```

`--waybar` emits one line containing `text`, `tooltip`, `class`, and `alt`, even for a batch. Text and tooltips are escaped for Pango. Leave `escape` set to `false` as in the [custom module example](examples/waybar.jsonc). Fetch failures return a valid widget with an `error` or `partial` class and details in the tooltip so the module stays visible. See the [Waybar custom module manual](https://github.com/Alexays/Waybar/blob/master/man/waybar-custom.5.scd).

### Cache and diagnostics

Each API response has its own atomic snapshot under `~/.cache/fastfetch/tsukiyomi/`. Cache entries are checked against the username. Defaults vary by provider and appear in `--list --json`. Override `cache` with a whole number followed by `s`, `m`, `h`, or `d`. Use `"0s"` to disable fresh cache hits.

- `--offline` never makes requests. Expired snapshots are marked stale.
- `--refresh` fetches the requested data again. `refresh github leetcode` and `refresh --all` update every endpoint for those profiles. Rate-limit cooldowns still apply.
- `doctor` checks live endpoints and reports timing, fallback notes, and failures. Unconfigured profiles are skipped unless requested explicitly.
- Normal requests may reuse expired data after a transient failure when the configured lifetime exceeds one minute. Playback is capped at 15 seconds. If you change the account behind `me` or `current`, refresh that provider before using cached results.

## Providers

Run `tsukiyomi-fetch --list` for the complete metric catalog. Add credentials only for the profiles you use.

| Section | Username or ID | Selected statistics |
| --- | --- | --- |
| `[github]` | GitHub handle | `repos`, `prs`, `issues`, `stars`, `forks`, `language`, `followers`, `following` |
| `[codeforces]` | Handle | `rating`, `maxrating`, `rank`, `maxrank` |
| `[codechef]` | Handle | `rating`, `maxrating`, `stars`, `global_rank`, `country_rank` |
| `[leetcode]` | Handle | `rank`, `rating`, `easy`, `medium`, `hard`, `solved`, `acceptance`, `top_percent`, `contests` |
| `[anilist]` | Username | `anime_count`, `episodes`, `watch_hours`, `manga_count`, `chapters`, `favorite_genre` |
| `[myanimelist]` | Username | `anime_total`, `anime_watching`, `anime_episodes`, `manga_total`, `manga_chapters`, scores and plans |
| `[simkl]` | Numeric profile ID | `totalhours`, `movies_hours`, `tv_completed`, `anime_hours` |
| `[instagram]` | Username | `followers`, `following`, `posts`, plus `verified` and `bio` when available |
| `[reddit]` | Username | `link_karma`, `comment_karma`, `total_karma`, `age_days` |
| `[steam]` | Numeric Steam ID | `total_games`, `total_hours`, `level`, `recent_games`, `top_recent_game` |
| `[twitter]` | X handle | `followers` |
| `[discord]` | Numeric user ID | `status` from the presence bot |

Instagram and MyAnimeList can use public profile pages when the primary endpoint is unavailable. Instagram's public counts can be rounded. A private or restricted profile may yield no data. For Discord, use **Copy User ID**, join the [presence bot's server](https://discord.gg/863bbH2YZ9), and change your status once. `NotFound` means the bot does not track the account.

### Public coding and game profiles

| TOML section | `username` | Example metrics |
| --- | --- | --- |
| `[chess]` | [Chess.com](https://support.chess.com/en/articles/9650547-what-is-the-pubapi-and-how-do-i-use-it) handle | `rapid`, `blitz`, `bullet`, `daily`, and `_best` for each control |
| `[stackoverflow]` | Numeric ID from the [Stack Overflow user page](https://api.stackexchange.com/docs/users-by-ids) | `reputation`, `answers`, `questions`, `views`, `badges`, `gold`, `silver`, `bronze` |
| `[atcoder]` | [AtCoder](https://atcoder.jp/) handle | Algorithm `rating`, `maxrating`, `rank`, `contests` |
| `[monkeytype]` | [Monkeytype](https://api.monkeytype.com/docs/) username | `wpm`, `accuracy`, `wpm15`, `wpm30`, `wpm60`, `wpm120`, `tests`, `hours`, `streak` |

Monkeytype `wpm` is the fastest 60-second personal best across test settings. `accuracy` is the accuracy of that same attempt. If a profile has no result for a time control, the metric is unavailable.

### Music and coding time

| TOML section | `username` | Metrics and requirements |
| --- | --- | --- |
| `[listenbrainz]` | Public [ListenBrainz](https://listenbrainz.readthedocs.io/en/latest/users/api/core.html) handle | `listens` and playback metadata. No key required. |
| `[lastfm]` | [Last.fm](https://www.last.fm/api/show/user.getRecentTracks) handle | `scrobbles`, `top_artist` and playback metadata. Set `LASTFM_API_KEY`. |
| `[spotify]` | `"me"` | [Playback](https://developer.spotify.com/documentation/web-api/reference/get-the-users-currently-playing-track), [top artists and tracks](https://developer.spotify.com/documentation/web-api/reference/get-users-top-artists-and-tracks). Set `SPOTIFY_ACCESS_TOKEN`. |
| `[wakatime]` | `"current"` or a username | [Last seven days](https://wakatime.com/developers) of `hours`, `seconds`, `daily_hours`, `language` and `editor`. Set `WAKATIME_API_KEY`. |

For playback use `now_playing`, `status`, `artist`, `track` or `album`. Idle players have no track fields. Playback is cached for at most 15 seconds. Spotify accepts a user OAuth access token with `user-read-currently-playing` for playback and `user-top-read` for `top_artist`, `top_artists`, `top_track` and `top_tracks`. Replace expired tokens in the environment or the credentials file. Only text metadata is requested.

### Credentials

Set only the credentials you need in `~/.config/fastfetch/.env` or export them in your shell. Exported values take precedence. The Bash scripts read unquoted `NAME=value` lines for AniList and Simkl.

```dotenv
ANILIST=your_anilist_token
SIMKL_CLIENT_ID=your_simkl_client_id
SIMKL_TOKEN=your_simkl_access_token
REDDIT_TOKEN=your_reddit_oauth_access_token
TWITTER=your_x_bearer_token
STEAM=your_steam_api_key
LASTFM_API_KEY=your_lastfm_api_key
SPOTIFY_ACCESS_TOKEN=your_spotify_user_access_token
WAKATIME_API_KEY=your_wakatime_api_key
```

- Simkl requires a [client ID](https://simkl.com/settings/developer/new/) even for public profiles. Add `SIMKL_TOKEN` for a private profile you have permission to read. See [Simkl statistics](https://api.simkl.org/api-reference/simkl/get-user-stats).
- Reddit uses its public endpoint unless you set `REDDIT_TOKEN`. If anonymous requests return 401 or 403, provide a valid OAuth access token. Replace it when it expires.
- [X user lookup](https://docs.x.com/x-api/users/get-user-by-username) requires a bearer token. Steam requires a [Web API key](https://steamcommunity.com/dev/apikey) and a visible games library.
- Public AniList statistics work without a token. Leave unused variables unset.

## 🖼️ Gallery

<div align="center">

### Preview Gallery

<table>
  <tr>
    <td align="center">
      <img src="assets/Preview1.webp" width="400" alt="Red Theme Preview"/>
    </td>
    <td align="center">
      <img src="assets/Preview2.webp" width="400" alt="Green Theme Preview"/>
    </td>
  </tr>
</table>

### Main Preview
<img src="assets/Preview3.webp" width="80%" alt="Main Fastfetch Preview"/>

</div>

---

## Contributors

- [**Zero**](https://github.com/GraveEaterMadison) - Instagram, Reddit, Twitter fetcher implementation
- [**Insane**](https://github.com/In-Saiyan) - CodeChef fetcher implementation

<div align="center">

---

**Made with ❤️ by [Thunder-Blaze](https://github.com/Thunder-Blaze)**

*Transform your terminal into a beautiful, informative dashboard*

</div>
