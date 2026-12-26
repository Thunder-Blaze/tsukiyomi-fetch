# tsukiyomi-fetch

A Rust CLI for profile statistics in Fastfetch, Waybar, and shell scripts. See the [user guide](https://github.com/Thunder-Blaze/Tsukiyomi-Fetch#configuration) for profile examples, credentials, outputs, and migration.

## Run from this directory

Use Rust 1.89 or newer and the platform dependencies for reqwest's native TLS backend.

```sh
cargo run --locked -- --setup
cargo run --locked -- --list
cargo run --locked -- github --format '{username} • {stars} stars'
cargo run --locked -- fetch github leetcode --json
cargo run --locked -- all --offline --plain
cargo run --locked -- doctor
```

Install this checkout as a CLI with `cargo install --locked --path .`.

## Adding a provider

1. Add a module in `src/fetchers`. Write an async loader taking `&str` and returning `Result<Snapshot>`. Keep response parsing separate so a small fixture can exercise it offline.
2. Register the provider in `src/fetchers/mod.rs` with its CLI name, label, username prompt, required environment variables, icons, default lifetime in seconds, and summary fields. Each loader owns a disjoint group of metrics. Its first metric names the cache file.
3. Use `http` for shared requests and `config::required_token` for required credentials. Build a `Snapshot` with the available values. Omit absent fields and use a note to identify a fallback.
4. Confirm the metric types in `src/output/json.rs`. A text field that can look numeric needs to retain its string type. Add parser fixtures and update the provider table in the main README.

The registry supplies the CLI catalog, setup prompts, template validation, and source selection. `main.rs` validates requests before scheduling up to four providers. `cache.rs` handles locking, atomic writes, expiry, fallback, and rate-limit cooldowns. `src/output` handles terminal, template, JSON, and Waybar rendering.

## Verify changes

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

Tests use fixtures, loopback HTTP, and temporary homes. They require no external accounts. From the repository root, `bash tests/install.sh` builds a release and tests setup, backups, migration, and removal in a disposable directory under the Cargo target directory.

For a live check, point `TSUKIYOMI_HOME` at an absolute test directory, set up a public username, and run `tsukiyomi-fetch doctor <platform>`. Use `--offline` afterward to check the saved response.

## License

MIT.
