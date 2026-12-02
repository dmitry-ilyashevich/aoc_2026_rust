#! /usr/env zsh

n=$(find . -maxdepth 1 -type d -name 'day_*' | cut -d_ -f2 | sort -n | tail -1)
next=$(printf 'day_%02d' $((10#$n + 1)))
cargo generate --path template --name "$next" --force --vcs none
