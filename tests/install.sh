#!/usr/bin/env bash
# Isolated end-to-end smoke test of the installer, configuration and removal.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
target="$root/tsukiyomi-fetch-rust/target"
mkdir -p "$target"
sandbox=$(mktemp -d "$target/install test.XXXXXXXX")
export HOME="$sandbox"
export TSUKIYOMI_HOME="$sandbox"
dir="$sandbox/.config/fastfetch"
mkdir -p "$dir"
cd "$sandbox"
echo "keep" > "$dir/config.jsonc"
echo "# keep" > "$dir/.env"
echo "GitHub=octocat" > "$dir/tsukiyomi-fetch.conf"

bash "$root/installer.sh" <<< 'n'
grep -qx keep "$dir"/backup.*/config.jsonc
grep -q octocat "$dir/tsukiyomi-fetch.toml"
cmp "$dir/config.jsonc" "$root/fastfetch/config.jsonc"
cmp "$dir/pngs/Miku.png" "$root/fastfetch/pngs/Miku.png"
"$dir/tsukiyomi-fetch" --version
[[ $("$dir/tsukiyomi-fetch" github --offline --format '{username}') == octocat ]]

bash "$root/uninstaller.sh"
[[ ! -e "$dir/tsukiyomi-fetch" && -f "$dir/tsukiyomi-fetch.toml" ]]
cache="$sandbox/.cache/fastfetch/tsukiyomi"
mkdir -p "$cache"
touch "$sandbox/.cache/fastfetch/tsukiyomi.cache"
touch "$cache/github-repos.json" "$cache/github-repos.lock" "$cache/github-repos.retry" "$cache/keep.txt"
bash "$root/uninstaller.sh" --purge
[[ ! -e "$dir/tsukiyomi-fetch.toml" && ! -e "$dir/tsukiyomi-fetch.conf" ]]
[[ ! -e "$sandbox/.cache/fastfetch/tsukiyomi.cache" ]]
[[ ! -e "$cache/github-repos.json" && ! -e "$cache/github-repos.lock" && ! -e "$cache/github-repos.retry" ]]
[[ -f "$cache/keep.txt" && -f "$dir/config.jsonc" && -f "$dir/pngs/Miku.png" ]]
grep -qx "# keep" "$dir/.env"
echo "Installer checks passed."
