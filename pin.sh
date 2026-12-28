#!/bin/sh
# Puts the commits of ../potion and ../web into the Dockerfile. Run it after
# `check` has passed with them; GitHub must have them.
set -eu
cd "$(dirname "$0")"
for name in potion web; do
  rev=$(git -C "../$name" rev-parse HEAD)
  if [ -n "$(git -C "../$name" status --porcelain)" ]; then
    echo "error: ../$name has uncommitted changes" >&2
    exit 1
  fi
  git -C "../$name" fetch --quiet origin
  if [ -z "$(git -C "../$name" branch --remotes --contains "$rev")" ]; then
    echo "error: $rev of $name is not on GitHub yet; push it first" >&2
    exit 1
  fi
  key=$(printf %s "$name" | tr a-z A-Z)
  sed "s/^ARG $key=.*/ARG $key=$rev/" Dockerfile >Dockerfile.new
  mv Dockerfile.new Dockerfile
  echo "$name -> $rev"
done
