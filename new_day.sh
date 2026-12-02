#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

n=$(find . -maxdepth 1 -type d -name 'day_*' | cut -d_ -f2 | sort -n | tail -1)
next=$(printf 'day_%02d' $((10#${n:-0} + 1)))
cargo generate --path template --name "$next" --force --vcs none
