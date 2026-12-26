# Release notes

## v0.3.0

- Use `--format` or the TOML `format` field to select metrics and arrange them in a line. Only referenced endpoints are fetched.
- Use `--plain`, `--json`, and `--waybar` for scripts and status bars. JSON includes cache state, warnings, and errors per provider.
- Try the [sample profiles and command modules](examples). The Linux installer now builds from source by default and backs up existing files. The bundled executable remains available with `--bundled`.
- Validate the HTTP retry path, output formats, and installation with isolated tests.

## v0.2.2

- Add Last.fm, ListenBrainz, Spotify, and WakaTime. Cache playback metadata for at most 15 seconds and report idle states.
- Configure credentials in environment variables or the Fastfetch `.env` file. See the [provider guide](README.md#providers).

## v0.2.1

- Add public Chess.com, Stack Overflow, AtCoder, and Monkeytype profiles. Missing ratings and personal bests stay unavailable.

## v0.2.0

- Register each provider's metrics, API sources, defaults, and setup information in one place.
- Run `fetch` and `all` concurrently with ordered output. Use `refresh --all` to warm the configured caches.
- Store profiles in TOML. Run `migrate` to import the legacy file without overwriting either file. The CLI still reads `.conf` when TOML is absent.

## v0.1.4

- Add `doctor`, `--offline`, and `--refresh`, along with atomic per-source caches and locks for concurrent calls.
- Expand coding, social, gaming, and media statistics and distinguish fallback data from live API results.
