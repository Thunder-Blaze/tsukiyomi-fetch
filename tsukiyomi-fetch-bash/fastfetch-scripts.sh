#!/bin/bash

VERSION=0.1.3
TTL=$(( 60 * 60 * 24 ))  # Cache TTL: 1 day

CONFIG_DIR="$HOME/.config/fastfetch"
mkdir -p "$CONFIG_DIR"
CONFIG="$CONFIG_DIR/fastfetch-scripts.conf"
CACHE_FILE="$CONFIG_DIR/.cache"
touch "$CONFIG"
touch "$CACHE_FILE"

save_cache() {
    local key="$1"
    local val="$2"
    local username="$3"
    echo "$key $val $(date +%s) $username" >> "$CACHE_FILE"
}

get_cached() {
    local key="$1"
    local current_user="$2"
    local now=$(date +%s)
    local entry
    entry=$(grep "^$key " "$CACHE_FILE" | tail -n1)

    if [[ -n "$entry" ]]; then
        local value=$(echo "$entry" | awk '{print $2}')
        local timestamp=$(echo "$entry" | awk '{print $3}')
        local stored_user=$(echo "$entry" | awk '{print $4}')
        if [[ "$stored_user" == "$current_user" && $((now - timestamp)) -lt $TTL ]]; then
            echo "$value"
            return 0
        fi
    fi
    return 1
}

get_config_value() {
    awk -F= -v key="$1" '$1 == key {sub(/^[^=]*=/, ""); sub(/[[:space:]]*#.*/, ""); sub(/[[:space:]]+$/, ""); print; exit}' "$CONFIG"
}

handle_error() {
    echo "$platform: ${1:-request failed or data unavailable}" >&2
    exit 1
}

print_help() {
    cat <<EOF
Usage:
  $0 <platform> <subparam>

Platforms and Subparams:

  codeforces
    rating        → Current rating
    maxrating     → Highest rating

  codechef
    rating        → Current rating
    maxrating     → Highest rating

  leetcode
    rank          → Global ranking
    rating        → Current contest rating

  github
    repos         → Public repositories
    followers     → Followers
    following     → Following
    prs           → Pull requests authored
    stars         → User repository stars
    forks         → User repository forks

  anilist
    anime_count   → Anime watched
    episodes      → Episodes watched
    manga_count   → Manga read
    chapters      → Chapters read

  simkl
    anime         → Anime stats
      hours        → Total hours watched
      completed    → Completed anime count
    tv           → TV stats
      hours        → Total hours watched
      completed    → Completed TV count
    movies       → Movies stats
      hours        → Total hours watched
      completed    → Completed movies count
    totalhours   → Total hours across all media

Other Options:
  --setup         → Configure your usernames
  --help          → Show this help

Examples:
  $0 codeforces rating
  $0 github stars
  $0 anilist chapters
EOF
    exit 0
}

[[ "$1" == "--help" || "$#" -eq 0 ]] && print_help

if [[ "$1" == "--setup" ]]; then
    read -p "Codeforces Username: " cf
    read -p "CodeChef Username: " cc
    read -p "LeetCode Username: " lc
    read -p "GitHub Username: " gh
    read -p "AniList Username: " al
    read -p "Simkl User ID: " sk
    {
        echo "Codeforces=$cf"
        echo "CodeChef=$cc"
        echo "LeetCode=$lc"
        echo "GitHub=$gh"
        echo "AniList=$al"
        echo "Simkl=$sk"
    } > "$CONFIG"
    echo "Setup complete!"
    exit 0
fi

platform="$1"
subparam="$2"

# Values are read as data. Never source a user-provided .env as a script.
get_setting() {
    local value="${!1}"
    if [[ -z "$value" && -f "$CONFIG_DIR/.env" ]]; then
        value=$(awk -v key="$1" 'index($0, key "=") == 1 {sub(/^[^=]*=/, ""); sub(/[[:space:]]+$/, ""); print; exit}' "$CONFIG_DIR/.env")
    fi
    printf '%s' "$value"
}

request() {
    curl -fsS --connect-timeout 5 --max-time 30 -A "tsukiyomi-fetch/$VERSION" "$@"
}

case "$platform" in
    codeforces) name=Codeforces; prefix=cf ;;
    codechef) name=CodeChef; prefix=cc ;;
    leetcode) name=LeetCode; prefix=lc ;;
    github) name=GitHub; prefix=gh ;;
    anilist) name=AniList; prefix=al ;;
    simkl) name=Simkl; prefix=sk ;;
    *) print_help ;;
esac
user=$(get_config_value "$name")
[[ -n "$user" ]] || handle_error "Missing $name username or ID. Run with --setup"

case "$platform:$subparam" in
    codeforces:rating|codeforces:maxrating|codechef:rating|codechef:maxrating|\
    leetcode:rank|leetcode:rating|github:repos|github:followers|github:following|\
    github:stars|github:forks|github:prs|anilist:anime_count|anilist:episodes|\
    anilist:manga_count|anilist:chapters) ;;
    simkl:totalhours) [[ -z "$3" ]] || handle_error "Unknown metric" ;;
    simkl:anime|simkl:tv|simkl:movies)
        case "${3:-completed}" in
            hours|completed) subparam="${subparam}_${3:-completed}" ;;
            *) handle_error "Unknown metric" ;;
        esac ;;
    *) handle_error "Unknown metric" ;;
esac

key="${prefix}_${subparam}"
if cached=$(get_cached "$key" "$user"); then
    echo "$cached"
    exit 0
fi
encoded=$(jq -nr --arg name "$user" '$name | @uri') || handle_error

case "$platform" in
    codeforces)
        resp=$(request "https://codeforces.com/api/user.info?handles=$encoded") || handle_error
        stats=$(jq -ec 'select(.status == "OK") | .result[0] | objects |
            {rating: (.rating // "Unrated"), maxrating: (.maxRating // "Unrated")}' <<< "$resp") || handle_error
        ;;
    codechef)
        resp=$(request -L "https://www.codechef.com/users/$encoded") || handle_error
        html=${resp//$'\n'/ }
        rating_re='<div[^>]*class="rating-number"[^>]*>[[:space:]]*([0-9,]+)'
        max_re='Highest[[:space:]]+Rating([[:space:]():]|<[^>]*>)*([0-9,]+)'
        rating= maxrating=
        if [[ $html =~ $rating_re ]]; then rating=${BASH_REMATCH[1]//,/}; fi
        if [[ $html =~ $max_re ]]; then maxrating=${BASH_REMATCH[2]//,/}; fi
        if [[ -z "$rating$maxrating" && $html == *"var all_rating = [];"* ]]; then
            rating=Unrated
            maxrating=Unrated
        fi
        stats=$(jq -nc --arg rating "$rating" --arg maxrating "$maxrating" '{rating:$rating,maxrating:$maxrating}') || handle_error
        ;;
    leetcode|anilist)
        headers=(-H "Content-Type: application/json")
        if [[ $platform == leetcode ]]; then
            url=https://leetcode.com/graphql/
            query='query ($name: String!) { matchedUser(username: $name) { profile { ranking } } userContestRanking(username: $name) { rating } }'
            filter='.data | select(.matchedUser != null) | {rank:.matchedUser.profile.ranking, rating:(.userContestRanking.rating | if . == null then null else round end)}'
        else
            url=https://graphql.anilist.co
            query='query ($name: String) { User(name: $name) { statistics { anime { count episodesWatched } manga { count chaptersRead } } } }'
            filter='.data.User.statistics | objects | {anime_count:.anime.count, episodes:.anime.episodesWatched, manga_count:.manga.count, chapters:.manga.chaptersRead}'
            token=$(get_setting ANILIST)
            [[ -z "$token" ]] || headers+=(-H "Authorization: Bearer $token")
        fi
        body=$(jq -nc --arg name "$user" --arg query "$query" '{query:$query,variables:{name:$name}}') || handle_error
        resp=$(request "${headers[@]}" --data "$body" "$url") || handle_error
        stats=$(jq -ec "$filter" <<< "$resp") || handle_error
        ;;
    github)
        case "$subparam" in
            repos|followers|following)
                url="https://api.github.com/users/$encoded"
                filter='{repos:.public_repos, followers:.followers, following:.following}' ;;
            stars|forks)
                stars=0 forks=0 page=1
                while true; do
                    url="https://api.github.com/users/$encoded/repos?type=owner&per_page=100&page=$page"
                    resp=$(request "$url") || handle_error
                    totals=$(jq -er 'arrays | select(all(.[]; (.stargazers_count | type == "number") and (.forks_count | type == "number"))) |
                        [length, (map(.stargazers_count) | add // 0), (map(.forks_count) | add // 0)] | @tsv' <<< "$resp") || handle_error
                    read -r count page_stars page_forks <<< "$totals"
                    stars=$((stars + page_stars))
                    forks=$((forks + page_forks))
                    [[ $count -eq 100 ]] || break
                    page=$((page + 1))
                done
                stats=$(jq -nc --argjson stars "$stars" --argjson forks "$forks" '{stars:$stars,forks:$forks}') || handle_error
                ;;
            prs)
                url="https://api.github.com/search/issues?q=author:$encoded+type:pr&per_page=1"
                filter='{prs:.total_count}' ;;
        esac
        if [[ $subparam != stars && $subparam != forks ]]; then
            resp=$(request "$url") || handle_error
            stats=$(jq -ec "$filter" <<< "$resp") || handle_error
        fi
        ;;
    simkl)
        [[ $user =~ ^[1-9][0-9]*$ ]] || handle_error "Expected a numeric Simkl ID"
        client=$(get_setting SIMKL_CLIENT_ID)
        [[ -n "$client" ]] || handle_error "Set SIMKL_CLIENT_ID in ~/.config/fastfetch/.env"
        token=$(get_setting SIMKL_TOKEN)
        headers=()
        [[ -z "$token" ]] || headers+=(-H "Authorization: Bearer $token")
        resp=$(request "${headers[@]}" -G --data-urlencode "client_id=$client" \
            --data "app-name=tsukiyomi-fetch" --data "app-version=$VERSION" \
            "https://api.simkl.com/users/$user/stats") || handle_error
        stats=$(jq -ec 'select(.total_mins | type == "number") | . as $data |
            reduce ("anime","movies","tv") as $media
            ({totalhours:(.total_mins / 60 | floor)};
                .[$media+"_hours"] = (($data[$media].total_mins // 0) / 60 | floor) |
                .[$media+"_completed"] = ($data[$media].completed.count // 0))' <<< "$resp") || handle_error
        ;;
esac

# Ignore unavailable fields, including a missing contest rating on a valid profile.
values=$(jq -er 'to_entries[] | select(.value != null and (.value | tostring | test("^([0-9]+|Unrated)$"))) |
    [.key,.value] | @tsv' <<< "$stats") || handle_error
result=
while IFS=$'\t' read -r metric value; do
    value=${value%$'\r'}
    save_cache "${prefix}_$metric" "$value" "$user"
    if [[ $metric == "$subparam" ]]; then result=$value; fi
done <<< "$values"
[[ -n "$result" ]] || handle_error "No $subparam available"
echo "$result"
