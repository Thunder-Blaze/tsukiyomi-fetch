#!/bin/bash

if [[ -z "$1" ]]; then
    echo "Usage: $0 <platform>"
    exit 1
fi

PLATFORM="$1"
script="$(dirname "$0")/fastfetch-scripts.sh"
set -e

case "$PLATFORM" in
    "codeforces")
        a=$("$script" codeforces rating)
        b=$("$script" codeforces maxrating)
        printf '%s \033[0;36m\033[0m %s\n' "$a" "$b"
        ;;
    "codechef")
        a=$("$script" codechef rating)
        b=$("$script" codechef maxrating)
        printf '%s \033[0;36m\033[0m %s\n' "$a" "$b"
        ;;
    "leetcode")
        rank=$("$script" leetcode rank)
        printf '\033[0;36m󰆥\033[0m %s\n' "$rank"
        ;;
    "github")
        repos=$("$script" github repos)
        prs=$("$script" github prs)
        stars=$("$script" github stars)
        followers=$("$script" github followers)
        printf '\033[0;36m\033[0m %s \033[0;36m\033[0m %s \033[0;36m\033[0m %s \033[0;36m\033[0m %s\n' "$repos" "$prs" "$stars" "$followers"
        ;;
    "anilist")
        anime=$("$script" anilist anime_count)
        manga=$("$script" anilist manga_count)
        episodes=$("$script" anilist episodes)
        chapters=$("$script" anilist chapters)
        printf '\033[0;36m\033[0m %s \033[0;36m\033[0m %s \033[0;36m󰂺\033[0m %s \033[0;36m\033[0m %s\n' "$anime" "$episodes" "$manga" "$chapters"
        ;;
    "simkl")
        simkl_movies_hours=$("$script" simkl movies hours)
        simkl_movies=$("$script" simkl movies completed)
        printf '\033[0;36m\033[0m %s \033[0;36m\033[0m %sh\n' "$simkl_movies" "${simkl_movies_hours}"
        ;;
    *)
        echo "Unknown platform: $PLATFORM"
        exit 1
        ;;
esac
