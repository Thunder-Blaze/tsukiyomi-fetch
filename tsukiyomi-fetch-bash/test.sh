#!/usr/bin/env bash
# Run with bash test.sh. All network calls use local fixtures.
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -f "$work/.config/fastfetch/"{fastfetch-scripts.conf,.env,.cache} "$work/calls"; rmdir "$work/.config/fastfetch" "$work/.config" "$work"' EXIT
export HOME="$work"
unset SIMKL_CLIENT_ID SIMKL_TOKEN ANILIST
conf="$HOME/.config/fastfetch"
mkdir -p "$conf"
cat > "$conf/fastfetch-scripts.conf" <<'EOF'
Simkl=999 # numeric ID
CodeChef=chef
GitHub=octocat
LeetCode=lc
Codeforces=cf
AniList=al
EOF
printf 'SIMKL_CLIENT_ID=fixture-id\nSIMKL_TOKEN=fixture-token\n' > "$conf/.env"

curl() {
    echo request >> "$HOME/calls"
    case "$*" in
        *simkl.com*)
            [[ "$*" == *"Authorization: Bearer fixture-token"* && "$*" == *"client_id=fixture-id"* ]] || return 22
            echo '{"total_mins":78230,"movies":{"total_mins":18000,"completed":{"count":200}},"tv":{"total_mins":35000}}' ;;
        */repos*'&page=1') jq -cn '[range(100) | {forks_count:1,stargazers_count:2}]' ;;
        */repos*'&page=2') echo '[{"forks_count":3,"stargazers_count":5}]' ;;
        *leetcode*) echo '{"data":{"matchedUser":{"profile":{"ranking":500}},"userContestRanking":{"rating":1550.74}}}' ;;
        *anilist*) echo '{"data":{"User":null},"errors":[{"message":"Not Found"}]}' ;;
        *codeforces*) echo '{"status":"OK","result":[{}]}' ;;
        *codechef*) printf '<div class="rating-number">\n 1,456 </div>\n<small>(Highest Rating 1,500)</small>\n' ;;
        *) return 22 ;;
    esac
}
export -f curl

expect() {
    local expected="$1" actual
    shift
    actual=$(./fastfetch-scripts.sh "$@")
    if [[ "$actual" != "$expected" ]]; then
        echo "$* expected $expected, got $actual" >&2
        exit 1
    fi
}

# A partial cache must trigger exactly one fetch for the missing stats.
echo "sk_anime_hours 13 $(date +%s) 999" > "$conf/.cache"
expect 300 simkl movies hours
expect 200 simkl movies
expect 1303 simkl totalhours
expect 583 simkl tv hours
[[ $(wc -l < "$HOME/calls") -eq 1 ]]

expect 205 github stars
expect 103 github forks
[[ $(wc -l < "$HOME/calls") -eq 3 ]]
expect 1551 leetcode rating
expect 500 leetcode rank
expect 1456 codechef rating
expect 1500 codechef maxrating
expect Unrated codeforces maxrating

if ./fastfetch-scripts.sh anilist anime_count 2>/dev/null; then exit 1; fi
if grep -q '^al_' "$conf/.cache"; then exit 1; fi
if ./fastfetch-scripts.sh simkl movies foo 2>/dev/null; then exit 1; fi
if ./fastfetch-scripts.sh github prs 2>/dev/null; then exit 1; fi
echo "Bash scraper tests passed"
