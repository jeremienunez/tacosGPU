#!/usr/bin/env bash
# Fetch the pinned Bonsai files into a directory outside the repository.
# A file is refused unless its size and SHA-256 are the pinned ones.
# The pins are explained in docs/MODEL.md. Nothing fetched here goes into Git.
set -euo pipefail

usage='usage: fetch_pinned_model.sh <directory outside the repository>'
dest=$(realpath -m "${1:?$usage}")
root=$(cd "$(dirname "$0")/.." && pwd -P)
case "$dest/" in
  "$root"/*) echo "choose a directory outside the repository" >&2; exit 2 ;;
esac
mkdir -p "$dest"

# repository, revision, file, bytes, SHA-256
fetch() {
  local out="$dest/$3"
  if ! echo "$5  $out" | sha256sum --check --status 2>/dev/null; then
    curl --fail --location --silent --show-error --retry 2 --max-time 900 \
      --max-filesize "$4" --proto '=https' --proto-redir '=https' \
      "https://huggingface.co/$1/resolve/$2/$3" -o "$out"
  fi
  if [ "$(stat -c %s "$out")" != "$4" ]; then
    echo "$3: expected $4 bytes" >&2
    exit 1
  fi
  echo "$5  $out" | sha256sum --check
}

weights=prism-ml/Bonsai-1.7B-gguf
weights_revision=210a9e99f79cb184909d49595906526eb2b3dd9a
tokenizer=prism-ml/Bonsai-1.7B-unpacked
tokenizer_revision=a7f720bd688d7563714f3118edd97b83d06f0615

fetch "$weights" "$weights_revision" Bonsai-1.7B-Q1_0.gguf 248302272 \
  3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3
fetch "$tokenizer" "$tokenizer_revision" tokenizer.json 11422654 \
  aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4
fetch "$tokenizer" "$tokenizer_revision" chat_template.jinja 4063 \
  30a75d10e60b57e2f260420163dd59720dacf9f63b9a8de070d65dd80a7b30f7
