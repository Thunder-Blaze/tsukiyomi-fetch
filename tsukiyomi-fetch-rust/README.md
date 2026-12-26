# tsukiyomi-fetch

`tsukiyomi-fetch` is a performance-optimized Rust-powered stats fetcher with per-provider caching and HTTP retries.
It is designed to integrate seamlessly with [Fastfetch](https://github.com/fastfetch-cli/fastfetch), providing wrappers for fetching and formatting platform statistics with minimal latency.

---

## Features

- Rust-powered backend for blazing fast execution  
- Atomic snapshots, offline reads, and provider diagnostics
- Timeouts and retries for transient HTTP errors
- Wrapper commands for easy usage  
- Customizable output formatting (icon colors, glyphs, etc.)  
- Supports multiple platforms out of the box

---

## Installation

Add to your Cargo project:

```bash
cargo add tsukiyomi-fetch
```

Or install globally:

```bash
cargo install tsukiyomi-fetch
```

---

## Usage

Run `tsukiyomi-fetch --setup` to edit TOML profiles. A legacy `.conf` is supported until you run `tsukiyomi-fetch migrate`. Run `tsukiyomi-fetch --list` to see all metrics or `tsukiyomi-fetch doctor` for live diagnostics.

```bash
tsukiyomi-fetch all
tsukiyomi-fetch fetch github leetcode
tsukiyomi-fetch refresh --all
tsukiyomi-fetch all --offline
```

### Wrapper Commands

Wrappers provide ready-to-use commands for fetching and formatting stats from supported platforms.

```bash
~/.config/fastfetch/tsukiyomi-fetch wrapper github
# Fetches and displays all GitHub stats
```

### Customization

You can customize wrapper output with flags:

```bash
# Change icon color (matches Fastfetch keycolor "green")
~/.config/fastfetch/tsukiyomi-fetch wrapper github --color green  

# Override default glyphs/icons
~/.config/fastfetch/tsukiyomi-fetch wrapper github --icons a --icons b  
```

---

## Supported Platforms

- GitHub  
- Discord  
- Codeforces  
- CodeChef  
- LeetCode, AtCoder, Stack Overflow, Chess.com, and Monkeytype
- AniList, MyAnimeList, and Simkl
- Instagram, Reddit, Steam, and X (Twitter)
- Last.fm, ListenBrainz, Spotify, and WakaTime

See the [configuration guide](https://github.com/Thunder-Blaze/Tsukiyomi-Fetch#configuration-file) for credentials and supported metrics.

---

## License

This project is licensed under the MIT License.
