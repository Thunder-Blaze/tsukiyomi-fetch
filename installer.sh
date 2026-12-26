#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
dest="${HOME:?HOME is required}/.config/fastfetch"
rust="$root/tsukiyomi-fetch-rust"

if (( $# > 1 )); then
    echo "Usage: bash installer.sh [--bundled]" >&2
    exit 2
fi
case "${1:-}" in
    "")
        # Complete the build before touching an existing installation.
        cargo build --locked --release --manifest-path "$rust/Cargo.toml" --target-dir "$rust/target"
        binary="$rust/target/release/tsukiyomi-fetch"
        ;;
    --bundled)
        echo "Installing the legacy Linux binary. It lacks the current providers and output modes." >&2
        binary="$root/fastfetch/tsukiyomi-fetch"
        ;;
    *)
        echo "Usage: bash installer.sh [--bundled]" >&2
        exit 2
        ;;
esac

mkdir -p "$dest/pngs"
backup=""
for file in config.jsonc config2.jsonc tsukiyomi-fetch tsukiyomi-fetch.toml tsukiyomi-fetch.conf pngs/Miku.png; do
    if [[ -f "$dest/$file" ]]; then
        if [[ -z "$backup" ]]; then
            backup=$(mktemp -d "$dest/backup.XXXXXXXX")
            echo "Backing up existing files to $backup"
        fi
        mkdir -p "$backup/$(dirname -- "$file")"
        cp -p -- "$dest/$file" "$backup/$file"
    fi
done

install -m 755 "$binary" "$dest/tsukiyomi-fetch"
install -m 644 "$root/fastfetch/config.jsonc" "$root/fastfetch/config2.jsonc" "$dest/"
install -m 644 "$root/fastfetch/pngs/Miku.png" "$dest/pngs/"

if read -r -p "Download optional Fastfetch images? (y/N) " choice && [[ $choice == [yY] ]]; then
    images=$(mktemp -d)
    trap 'rm -rf -- "$images"' EXIT
    git clone --depth 1 https://github.com/thunder-blaze/FastfetchPngs.git "$images"
    # Keep locally customized images with the same name.
    find "$images" -type f -iname '*.png' -exec cp -n -- {} "$dest/pngs/" \;
fi

"$dest/tsukiyomi-fetch" --setup
echo "Installed $dest/tsukiyomi-fetch"
