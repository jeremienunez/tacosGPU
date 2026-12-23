#!/usr/bin/env bash
# Fetch the reference GGUF reader, gguf-py, from llama.cpp at the pinned
# revision, into a directory outside the repository. Only that folder of the
# project is downloaded. Install it with: pip install <directory>/gguf-py
set -euo pipefail

usage='usage: fetch_reference_reader.sh <directory outside the repository>'
dest=$(realpath -m "${1:?$usage}")
root=$(cd "$(dirname "$0")/.." && pwd -P)
case "$dest/" in
  "$root"/*) echo "choose a directory outside the repository" >&2; exit 2 ;;
esac

revision=868803eb50d0c014f8c68a6ab94a877e90920416
if [ "$(git -C "$dest" rev-parse HEAD 2>/dev/null)" != "$revision" ]; then
  # Never delete what is already there: a fresh fetch needs a new or empty directory.
  if [ -e "$dest" ] && [ -n "$(ls -A "$dest")" ]; then
    echo "$dest is not empty: choose a new directory" >&2
    exit 2
  fi
  git init --quiet "$dest"
  git -C "$dest" remote add origin https://github.com/ggml-org/llama.cpp
  git -C "$dest" fetch --quiet --depth 1 --filter=blob:none origin "$revision"
  git -C "$dest" sparse-checkout set gguf-py
  git -C "$dest" checkout --quiet FETCH_HEAD
fi
[ "$(git -C "$dest" rev-parse HEAD)" = "$revision" ]
echo "gguf-py of llama.cpp $revision is in $dest/gguf-py"
