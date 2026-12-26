#!/usr/bin/env bash
set -euo pipefail

config="${HOME:?HOME is required}/.config/fastfetch"
cache="$HOME/.cache/fastfetch/tsukiyomi"
if (( $# > 1 )) || [[ -n "${1:-}" && "$1" != "--purge" ]]; then
    echo "Usage: bash uninstaller.sh [--purge]" >&2
    exit 2
fi

rm -f -- "$config/tsukiyomi-fetch"
if [[ "${1:-}" == "--purge" ]]; then
    rm -f -- "$config/tsukiyomi-fetch.conf" "$config/tsukiyomi-fetch.toml" "$config/tsukiyomi.cache" "$HOME/.cache/fastfetch/tsukiyomi.cache"
    if [[ -d "$cache" && ! -L "$cache" ]]; then
        find "$cache" -maxdepth 1 -type f \( -name '*.json' -o -name '*.lock' -o -name '*.retry' \) -delete
        rmdir --ignore-fail-on-non-empty -- "$cache"
    fi
else
    echo "Kept profiles and cache. Run with --purge to remove them."
fi
echo "Removed Tsukiyomi Fetch. Fastfetch layouts, images, backups and .env are unchanged."
echo "Remove the tsukiyomi-fetch commands from your Fastfetch configuration."
