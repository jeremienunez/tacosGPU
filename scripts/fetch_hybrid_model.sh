#!/usr/bin/env bash
# Fetch one pinned hybrid model, or the start of it, outside the repository.
# A whole file is refused unless its size and SHA-256 are the pinned ones.
# The start of a file (its directory) carries no digest of its own: the
# manifest that it gives is compared with the committed one.
set -euo pipefail

usage='usage: fetch_hybrid_model.sh <2b|4b|9b|27b> <directory outside the repository> [--directory]'
size=${1:?$usage}
dest=$(realpath -m "${2:?$usage}")
part=${3:-}
[ -z "$part" ] || [ "$part" = --directory ] || { echo "$usage" >&2; exit 2; }
root=$(cd "$(dirname "$0")/.." && pwd -P)
case "$dest/" in
  "$root"/*) echo "choose a directory outside the repository" >&2; exit 2 ;;
esac

case "$size" in
  2b) set -- prism-ml/Ternary-Bonsai-2-2B-gguf a6032a5089ac27e96be3a80c7b42d1ad0bd89887 \
    Ternary-Bonsai-2-2B-PTQ1_0.gguf 429183456 \
    36061ad406df8a4903a6db005be350c50fabfaf717f9ef0acf4b76adcd9929fa ;;
  4b) set -- prism-ml/Ternary-Bonsai-2-4B-gguf 50ebba61be85e5be07e8083db468ace0fc1bac43 \
    Ternary-Bonsai-2-4B-PTQ1_0.gguf 949549920 \
    56711263ec9a9ffeaa74a3a0e58dece8127cf9268404746c721113ca76994d60 ;;
  9b) set -- prism-ml/Ternary-Bonsai-2-9B-gguf 82265ccc78ddaac4700286a35e9badcc32376dd9 \
    Ternary-Bonsai-2-9B-PTQ1_0.gguf 1997486976 \
    3561df7ac7d26a71ffa991ac2db740b10841c3a350aa2676ccd3ff5d428b4e8b ;;
  27b) set -- prism-ml/Ternary-Bonsai-2.5-27B-GGUF 28a7093cc25bc151cc2b284c5570f12ce343fdcf \
    Ternary-Bonsai-2.5-27B-PTQ1_0.gguf 5993834848 \
    929560ec9d37cf3cadd4b00cc87b51c570082a628dd830b4692dc0b2ed18dbbe ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
url="https://huggingface.co/$1/resolve/$2/$3"
mkdir -p "$dest"

partial=
trap '[ -z "$partial" ] || rm -f "$partial"' EXIT
get() {
  curl --fail --location --silent --show-error --retry 3 --max-time 1800 \
    --proto '=https' --proto-redir '=https' "$@"
}

if [ -n "$part" ]; then
  # The directory of these files ends before 16 MiB: tokens, merges, signs.
  partial=$(mktemp "$dest/.$3.XXXXXX")
  get --range 0-16777215 --max-filesize 16777216 "$url" -o "$partial"
  [ "$(stat -c %s "$partial")" = 16777216 ] || { echo "$3: short directory" >&2; exit 1; }
  mv -fT -- "$partial" "$dest/$3.directory"
  partial=
  echo "$dest/$3.directory"
  exit
fi
if ! echo "$5  $dest/$3" | sha256sum --check --status 2>/dev/null; then
  partial=$(mktemp "$dest/.$3.XXXXXX")
  get --max-filesize "$4" "$url" -o "$partial"
  [ "$(stat -c %s "$partial")" = "$4" ] || { echo "$3: unexpected size" >&2; exit 1; }
  echo "$5  $partial" | sha256sum --check --status || { echo "$3: wrong SHA-256" >&2; exit 1; }
  mv -fT -- "$partial" "$dest/$3"
  partial=
fi
echo "$dest/$3"
