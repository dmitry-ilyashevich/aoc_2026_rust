#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${AOC_SESSION:?set AOC_SESSION to your adventofcode.com session cookie}"

n=$(find . -maxdepth 1 -type d -name 'day_*' | cut -d_ -f2 | sort -n | tail -1)
day=$((10#${n:-0} + 1))
next=$(printf 'day_%02d' "$day")
cargo generate --path template --name "$next" --force --vcs none

curl -fsS -A 'github.com/dmitry-ilyashevich/aoc_2026_rust by dzmitry@ilyashevich.net' --cookie "session=$AOC_SESSION" \
  -o "$next/input.txt" "https://adventofcode.com/2026/day/$day/input"
