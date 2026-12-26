<div align="center">
  
# ⚡ Tsukiyomi Fetch

*A personalized Fastfetch configuration with dynamic online statistics*

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![GitHub stars](https://img.shields.io/github/stars/Thunder-Blaze/Tsukiyomi-Fetch?style=social)](https://github.com/Thunder-Blaze/Tsukiyomi-Fetch/stargazers)
[![GitHub forks](https://img.shields.io/github/forks/Thunder-Blaze/Tsukiyomi-Fetch?style=social)](https://github.com/Thunder-Blaze/Tsukiyomi-Fetch/network/members)

Custom configuration and statistics script for [Fastfetch](https://github.com/fastfetch-cli/fastfetch), designed to display personalized system and online profile stats in a clean and minimal way with beautiful anime-themed visuals.

<img src="assets/Preview4.webp" width="80%" alt="Fastfetch Preview"/>

</div>

---

## What is Tsukiyomi Fetch?

Tsukiyomi Fetch transforms your terminal into a beautiful and informative dashboard that displays:

- **Visual Appeal**: an optional pack of 50+ anime images with clean, minimal layouts
- **Live Statistics**: Real-time stats from your favorite coding and social platforms
- **Performance**: Rust-powered backend with per-provider caching
- **Customization**: Easy configuration and modular design
- **Simplicity**: One-command installation and setup

## Features

- **Beautiful Interface**: Minimal and clean Fastfetch configuration with an optional pack of 50+ anime images
- **Multi-Platform Stats**: Statistics from 20 platforms
- **Performance Optimized**: 
  - Rust-powered backend for blazing fast execution
  - Atomic cache files with provider-specific lifetimes
  - HTTP client with timeouts and retries for transient errors
- **Easy Setup**: 
  - One-command installation script
  - Automated configuration management
  - Cross-platform compatibility (Linux focus)
- **Modular Design**: 
  - Add/remove platforms easily
  - Customizable display formats
  - Extensible architecture

---

## Project Structure

```
Tsukiyomi-Fetch/
├── assets/                     # Preview images and documentation media
│   ├── Preview1.webp             # Red theme preview
│   ├── Preview2.webp             # Green theme preview
│   └── Preview3.webp             # Main preview image
├── fastfetch/                  # Core Fastfetch configuration
│   ├── pngs/                     # One bundled image, with optional extras from the installer
│   ├── config.jsonc              # Primary Fastfetch configuration
│   ├── config2.jsonc             # Alternative configuration
│   └── tsukiyomi-fetch           # Compiled Rust binary
├── tsukiyomi-fetch-rust/       # Rust implementation (current)
│   ├── Cargo.toml                # Rust dependencies and metadata
│   ├── Cargo.lock                # Locked dependency versions
│   └── src/                      # Source code
│       ├── fetchers/               # Platform-specific API fetchers
│       │   ├── mod.rs                # Shared metric validation and caching
│       │   ├── anilist.rs            # AniList API integration
│       │   ├── codechef.rs           # CodeChef statistics
│       │   ├── codeforces.rs         # Codeforces rating system
│       │   ├── discord.rs            # Discord online status
│       │   ├── instagram.rs          # Instagram follower data
│       │   ├── github.rs             # GitHub profile stats
│       │   ├── leetcode.rs           # LeetCode ranking and contest rating
│       │   ├── myanimelist.rs        # MyAnimeList integration
│       │   ├── reddit.rs             # Reddit Karma
│       │   ├── simkl.rs              # Simkl watch time statistics
│       │   ├── steam.rs              # Game library and playtime
│       │   └── twitter.rs            # Twitter followers
│       ├── cli.rs                  # Command parsing and selection
│       ├── config.rs               # TOML profiles and migration
│       ├── cache.rs                # Intelligent caching system
│       ├── http.rs                 # HTTP client and utilities
│       ├── error.rs                # Error handling and types
│       ├── wrapper.rs              # Output formatting utilities
│       └── main.rs                 # Application entry point
├── tsukiyomi-fetch-bash/       # Legacy Bash implementation (deprecated)
│   ├── fastfetch-scripts.sh      # Core statistics fetcher
│   └── fastfetch-wrapper.sh      # Bash wrapper utilities
├── installer.sh                # Automated installation script
├── uninstaller.sh              # Clean removal script
└── README.md                   # This comprehensive guide
```

### Key Components

| Component | Language | Status | Purpose |
|-----------|----------|--------|---------|
| **tsukiyomi-fetch** | Rust | Active | High-performance statistics fetcher with caching |
| **fastfetch config** | Plain Text | Active | Beautiful terminal display configuration |
| **Bash scripts** | Bash | Deprecated | Legacy implementation (not recommended) |

---

## 🚀 Quick Start

### Prerequisites
- ***`Fastfetch`***

Note - `Curl` and `jq` are required for older bash scripts, but the Rust implementation uses its own HTTP client.

### Installation

The installer copies the bundled Linux executable, which predates the recent scraper fixes. To use the current version, complete either installation option below, then build from source as shown under **Use the current Rust version**.

**Option 1: Automated Installation (Recommended)**

```bash
# Clone and install in one go
git clone https://github.com/Thunder-Blaze/Tsukiyomi-Fetch /tmp/fastfetch --depth 1
cd /tmp/fastfetch
chmod +x ./installer.sh
./installer.sh
```

**Option 2: Manual Installation**

```bash
# Clone the repository
git clone https://github.com/Thunder-Blaze/Tsukiyomi-Fetch /tmp/Tsukiyomi-Fetch --depth 1

# Copy configuration files
cp -r /tmp/Tsukiyomi-Fetch/fastfetch/* ~/.config/fastfetch/

# Make scripts executable
chmod +x ~/.config/fastfetch/tsukiyomi-fetch

# Setup the config file
~/.config/fastfetch/tsukiyomi-fetch --setup
```

### Use the current Rust version

From the repository root on Linux, with Rust 1.89 or newer installed, run

```bash
cargo build --release --locked --manifest-path tsukiyomi-fetch-rust/Cargo.toml
install -m 755 tsukiyomi-fetch-rust/target/release/tsukiyomi-fetch ~/.config/fastfetch/tsukiyomi-fetch
~/.config/fastfetch/tsukiyomi-fetch --version
```

### First Run

After installation, simply run:

```bash
fastfetch
```

---

## 🔧 Configuration & Usage

### Configuration File

Run `tsukiyomi-fetch --version` to check which binary is installed. For an isolated Rust configuration and cache, export `TSUKIYOMI_HOME` with an absolute directory path. The CLI will use that directory in place of your home directory for the paths below.

Run `tsukiyomi-fetch --setup` to create or update `~/.config/fastfetch/tsukiyomi-fetch.toml`. Legacy `tsukiyomi-fetch.conf` profiles still work when there is no TOML file. Run `tsukiyomi-fetch migrate` to copy recognized profiles into a new TOML file. Migration leaves the original intact and refuses to overwrite an existing TOML file.

```toml
[github]
username = "octocat"
cache = "1h"
color = "green"
icons = ["repos", "PRs", "stars", "followers"]

[leetcode]
username = "neal_wu"
cache = "6h"
```

Use lowercase provider names and quote usernames, including numeric IDs. The optional `cache` field takes a whole number followed by `s`, `m`, `h`, or `d`. Set `cache = "0s"` to require a live request on normal reads.

### Batch commands

```bash
tsukiyomi-fetch --list
tsukiyomi-fetch all
tsukiyomi-fetch fetch github leetcode
tsukiyomi-fetch refresh --all
tsukiyomi-fetch all --offline
```

Batch requests run up to four providers concurrently. Output follows the requested order and includes successful results even when another provider fails. Refresh checks every endpoint for the selected profiles and respects rate-limit cooldowns.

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

#### 📝 Getting Your Simkl User ID
- Visit `https://simkl.com/profile`, the URL becomes `simkl.com/XXXXXXX/` where XXXXXXX is your user ID.

#### 📝 Getting Your Steam User ID
- Visit `https://store.steampowered.com/account/`, you'll see the numeric Steam ID below the heading `<username>'s Account`.

#### 📝 Getting Your Discord User ID and Making Discord Work
- Open your profile and you'll see a `Copy User ID` button, click that to copy your user ID, put it in --setup when asked.
- Join the following Server for Discord Online Status Support: [Discord Server](https://discord.gg/863bbH2YZ9)
- Change your status once for it to start tracking.

#### 📝 Getting Your AniList Token (For Private AniList Profiles)
- For Quick setup
  1. Visit `https://anilist.co/api/v2/oauth/authorize?client_id=29217&response_type=token`
  2. Click "Authorize" to get your token and paste it in .env file in "~/.config/fastfetch/.env"
- For Extra Privacy Lovers
  1. Go to [AniList settings](https://anilist.co/settings/developer).
  2. Click on "Create New Client".
  3. Use this URL as your client's "Redirect URL":
  ```
  https://anilist.co/api/v2/oauth/pin
  ```

  4. Click "Save"
  5. Then go to https://anilist.co/api/v2/oauth/authorize?client_id={clientID}&response_type=token, replace the `{clientID}` with the client ID you get. It will ask you to log in and then provide you with the token to use.
  6. Copy the generated token and use it in your `.env` file or environment variables.


### 🧠 Available Commands

The Rust-powered `tsukiyomi-fetch` script supports the following commands:

#### Wrapper Commands (Recommended)
These commands fetch and format common available stats for a platform:

```bash
~/.config/fastfetch/tsukiyomi-fetch wrapper github      # All GitHub stats

# Some Available Customizations to Wrappers are
~/.config/fastfetch/tsukiyomi-fetch wrapper github --color green (change icon color to green color corresponding to the green keycolor in fastfetch config)
~/.config/fastfetch/tsukiyomi-fetch wrapper github --icons a --icons b (change default icon glyphs [1st one becomes a, 2nd one becomes b])
```

#### Individual Stat Commands

<details>
  
| Command | Output | Description |
|---------|--------|-------------|
| `codeforces rating` | `1547` | Current Codeforces rating |
| `codeforces maxrating` | `1698` | Highest achieved rating |
| `codechef rating` | `1834` | Current CodeChef rating |
| `codechef maxrating` | `1902` | Peak CodeChef rating |
| `discord status` | `Online` | Current Discord status |
| `leetcode rating` | `1654` | Current LeetCode rating |
| `leetcode rank` | `54231` | Global LeetCode ranking |
| `github repos` | `42` | Public repository count |
| `github followers` | `156` | GitHub followers |
| `github following` | `87` | Users you're following |
| `github prs` | `234` | Total pull requests |
| `github stars` | `1247` | Stars across all repos |
| `github forks` | `89` | Total repository forks |
| `anilist anime_count` | `387` | Anime entries watched |
| `anilist episodes` | `4823` | Total episodes viewed |
| `anilist manga_count` | `156` | Manga entries read |
| `anilist chapters` | `2847` | Total chapters read |
| `simkl totalhours` | `1247` | Total watch time (hours) |
| `simkl anime completed` | `234` | Completed anime count |
| `simkl anime hours` | `567` | Anime watch hours |
| `myanimelist anime_count` | `298` | MAL anime entries |
| `myanimelist anime_episodes` | `3456` | MAL episodes watched |
| `instagram followers` | `2847` | Instagram followers |
| `instagram following` | `456` | Instagram following |
| `reddit link_karma` | `100` | Link Karma earned |
| `reddit comment_karma` | `298` | Comment Karma Earned |
| `steam total_games` | `85` | Games in the visible Steam library |
| `steam total_hours` | `512.50` | Total hours played |
| `twitter followers` | `323` | Twitter followers |

</details>

LeetCode rank is the global profile ranking. Contest rating is unavailable until the user has a rating. Instagram may display rounded counts such as `1.2M` when only public page metadata is available. MyAnimeList accepts `anime_count` and `manga_count` as aliases for `anime_total` and `manga_total`.

If a wrapper is blank, run the individual command to see the error. GitHub can display partial results when one API request fails.

### 🚀 Usage Examples

```bash
# Display GitHub repository count in your Fastfetch config
~/.config/fastfetch/tsukiyomi-fetch github repos

# Show current Codeforces rating
~/.config/fastfetch/tsukiyomi-fetch codeforces rating

# Get all AniList statistics at once
~/.config/fastfetch/tsukiyomi-fetch wrapper anilist
```

### ⚡ Performance & Caching

Run `tsukiyomi-fetch doctor` to check all configured profiles live, or `tsukiyomi-fetch doctor instagram` for one service. It reports elapsed time, fallback data, missing credentials, and failures. A failed check exits with a nonzero status.

- `--offline` reads the last saved data for the current username without making requests. `--refresh` forces a new request.
- The CLI stores one JSON snapshot per API response in `~/.cache/fastfetch/tsukiyomi/`. It ignores the old whitespace-delimited cache. Locks and atomic writes protect simultaneous Fastfetch processes.
- Default lifetimes are 15 seconds for Discord, one hour for GitHub, six hours for coding and social profiles, 12 hours for AniList and MyAnimeList, and 24 hours for Steam and Simkl.
- On temporary network failures, slower-changing profiles can use stale results. Explicit refresh and doctor always report the failure.

Use `--help` for the complete metric list. LeetCode `acceptance` counts accepted submissions as a percentage of all submissions. GitHub `language` counts the most common primary language across public repositories. Instagram `bio` and `verified` require the full profile response.

---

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

## 🛠️ Troubleshooting

<details>
<summary> Common Issues & Solutions</summary>

### Script Not Executable
```bash
chmod +x ~/.config/fastfetch/tsukiyomi-fetch
```

### Cache Issues
```bash
# Refresh a single provider
tsukiyomi-fetch wrapper github --refresh
```

### API Rate Limiting
- Caching reduces requests to rate-limited APIs
- If you encounter issues, wait for cache to expire or clear it manually

### Configuration Not Loading
- Ensure `~/.config/fastfetch/fastfetch_scripts.conf` exists
- Check file permissions: `chmod 644 ~/.config/fastfetch/fastfetch_scripts.conf`
- Verify username formats match platform requirements

</details>

---

## 🚀 Advanced Usage

### Custom Fastfetch Integration

Add the following to your `~/.config/fastfetch/config.jsonc`:

```jsonc
{
  "modules": [
    // ...existing modules...
    {
      "type": "custom",
      "key": "GitHub Repos",
      "command": "~/.config/fastfetch/tsukiyomi-fetch github repos"
    },
    {
      "type": "custom", 
      "key": "Codeforces",
      "command": "~/.config/fastfetch/tsukiyomi-fetch codeforces rating"
    }
    // Add more as needed...
  ]
}
```

### Building from Source

```bash
# Clone the repository
git clone https://github.com/Thunder-Blaze/Tsukiyomi-Fetch --depth 1
cd Tsukiyomi-Fetch/tsukiyomi-fetch-rust

# Build the Rust binary
cargo build --release

# Copy to Fastfetch directory
cp target/release/tsukiyomi-fetch ~/.config/fastfetch/
```

---

## 🤝 Contributing

We welcome contributions! Here's how you can help:

### 🎯 Areas for Contribution

- **New Platform Integrations**: Add support for more APIs (Discord, Steam, etc.)
- **Visual Improvements**: Create new themes and image collections
- **Bug Fixes**: Report and fix issues
- **Documentation**: Improve guides and examples
- **Performance**: Optimize caching and API calls

### 📝 Development Setup

```bash
# Fork the repository on GitHub
git clone https://github.com/YOUR-USERNAME/Tsukiyomi-Fetch
cd Tsukiyomi-Fetch

# Create a feature branch
git checkout -b feature/new-platform-support

# Make your changes
# ...

# Test your changes
cargo test  # For Rust changes
./installer.sh  # Test installation

# Commit and push
git add .
git commit -m "Add support for XYZ platform"
git push origin feature/new-platform-support

# Create a Pull Request on GitHub
```

---

## 🌟 Support

If you find this project helpful, please consider:

- **Star this repository** to show your support
- **Report bugs** via GitHub Issues  
- **Suggest features** for future development
- **Contribute** to the codebase
- **Share** with the community

Special thanks to:
- [**Zero**](https://github.com/GraveEaterMadison) - Instagram, Reddit, Twitter fetcher implementation
- [**Insane**](https://github.com/In-Saiyan) - CodeChef fetcher implementation

<div align="center">

---

**Made with ❤️ by [Thunder-Blaze](https://github.com/Thunder-Blaze)**

*Transform your terminal into a beautiful, informative dashboard*

</div>
