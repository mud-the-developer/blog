#!/usr/bin/env bash
# Generate this week's news picks in a clone of its own and push the one new file to main.
# TimelyAI refuses GitHub's runners, so this runs on a workstation. See docs/news-automation.md.
set -euo pipefail

state="${NEWS_PICKS_HOME:-$HOME/.local/share/mud-blog/news-publisher}"
remote="${NEWS_PICKS_REMOTE:-https://github.com/mud-the-developer/blog.git}"
export TZ=Asia/Seoul GIT_TERMINAL_PROMPT=0 CARGO_TARGET_DIR="$state/target"

sync() { git fetch --quiet origin main && git reset --quiet --hard origin/main; }
published() { git cat-file -e "HEAD:$1" 2>/dev/null; }

# A function, because syncing may replace this very file while it runs.
main() {
  mkdir -p "$state"
  exec 9>"$state/lock"
  flock -n 9 || { echo "another run is in progress"; exit 0; }

  local site="$state/site"
  [[ -d "$site/.git" ]] || git clone --quiet --branch main "$remote" "$site"
  cd "$site"

  local day file paid
  # The issue is dated on Monday, so a later run in the week still publishes the same one.
  day="$(date -d "-$(($(date +%u) - 1)) days" +%F)"
  file="data/news/picks/$day.json"
  paid="$state/$day.json" # Survives a failed push, so a rerun spends no credits.

  sync
  if published "$file"; then
    echo "$day is already published"
    exit 0
  fi
  mkdir -p "$(dirname "$file")"
  rm -f "$file"
  if [[ -f "$paid" ]]; then
    cp "$paid" "$file"
  else
    python3 scripts/news_picks.py --date "$day"
    [[ -f "$file" ]] || exit 0
    cp "$file" "$paid"
  fi

  # The deploy job builds again; this keeps a file it would reject off main.
  cargo run --quiet --locked -- build

  local attempt
  for attempt in 1 2 3; do
    sync
    if published "$file"; then
      rm -f "$paid"
      echo "$day was published meanwhile"
      exit 0
    fi
    mkdir -p "$(dirname "$file")"
    cp "$paid" "$file"
    git add -- "$file"
    git commit --quiet -m "Add news picks for $day"
    if git push --quiet origin HEAD:main; then
      rm -f "$paid"
      echo "published $day"
      exit 0
    fi
    sleep $((attempt * ${NEWS_PICKS_RETRY_SECONDS:-20}))
  done
  echo "push failed three times; the picks are kept in $paid" >&2
  exit 1
}

main "$@"
