#!/usr/bin/env bash
# Fetch the pinned Bonsai files into a directory outside the repository.
# A file is refused unless its size and SHA-256 are the pinned ones.
# A download is written beside its target and takes its place only once
# verified: a failed or interrupted download leaves the previous file as it was.
# A directory, or a link to one, in the place of a file is refused and left alone.
# The pins are explained in docs/MODEL.md. Nothing fetched here goes into Git.
set -euo pipefail

usage='usage: fetch_pinned_model.sh <directory outside the repository>'
dest=$(realpath -m "${1:?$usage}")
root=$(cd "$(dirname "$0")/.." && pwd -P)
case "$dest/" in
  "$root"/*) echo "choose a directory outside the repository" >&2; exit 2 ;;
esac
mkdir -p "$dest"

# The download in progress, removed however the script ends.
partial=
trap '[ -z "$partial" ] || rm -f "$partial"' EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

# file, SHA-256
is_pinned() { echo "$2  $1" | sha256sum --check --status 2>/dev/null; }

# repository, revision, file, bytes, SHA-256
refuse_directory() {
  if [ -d "$dest/$3" ]; then
    echo "$dest/$3 is a directory, or a link to one: move it away or choose another directory" >&2
    exit 2
  fi
}

# repository, revision, file, bytes, SHA-256
fetch() {
  local out="$dest/$3" received
  if is_pinned "$out" "$5"; then
    echo "$out: OK, already there"
    return
  fi
  partial=$(mktemp "$dest/.$3.partial.XXXXXX")
  curl --fail --location --silent --show-error --retry 2 --max-time 900 \
    --max-filesize "$4" --proto '=https' --proto-redir '=https' \
    "https://huggingface.co/$1/resolve/$2/$3" -o "$partial"
  received=$(stat -c %s "$partial")
  if [ "$received" != "$4" ]; then
    echo "$3: expected $4 bytes, received $received" >&2
    exit 1
  fi
  if ! is_pinned "$partial" "$5"; then
    echo "$3: the SHA-256 is not the pinned one" >&2
    exit 1
  fi
  # mktemp made the file private; give it the usual permissions, then rename.
  # A rename inside one directory replaces the target in a single step.
  # -T: the target is the file itself, never a directory to move into.
  chmod "$(printf '%o' $((0666 & ~$(umask))))" "$partial"
  mv -fT -- "$partial" "$out"
  partial=
  echo "$out: OK"
}

weights=prism-ml/Bonsai-1.7B-gguf
weights_revision=210a9e99f79cb184909d49595906526eb2b3dd9a
tokenizer=prism-ml/Bonsai-1.7B-unpacked
tokenizer_revision=a7f720bd688d7563714f3118edd97b83d06f0615

# Runs "$1" once per pinned file with: repository, revision, file, bytes, SHA-256.
each_pinned_file() {
  "$1" "$weights" "$weights_revision" Bonsai-1.7B-Q1_0.gguf 248302272 \
    3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3
  "$1" "$tokenizer" "$tokenizer_revision" tokenizer.json 11422654 \
    aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4
  "$1" "$tokenizer" "$tokenizer_revision" chat_template.jinja 4063 \
    30a75d10e60b57e2f260420163dd59720dacf9f63b9a8de070d65dd80a7b30f7
}

# Every place is checked before the first download starts.
each_pinned_file refuse_directory
each_pinned_file fetch
