#!/usr/bin/env bash
# Fetch the reference runtime, the whole source of llama.cpp at the pinned
# revision, into a directory outside the repository. It is then built by
# reference/CMakeLists.txt, in another directory: see docs/REFERENCE.md.
#
# A directory already there is reused only if it is at the pinned revision
# with every file exactly as that revision has it, and no other file beside
# them. Otherwise the script stops. It never changes or deletes what it finds.
set -euo pipefail

usage='usage: fetch_reference_runtime.sh <directory outside the repository>'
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
  git -C "$dest" fetch --quiet --depth 1 origin "$revision"
  git -C "$dest" checkout --quiet FETCH_HEAD
fi
[ "$(git -C "$dest" rev-parse HEAD)" = "$revision" ]

# Fetched just now or reused: what will be compiled must be the pinned files.
refuse() {
  echo "$1" >&2
  echo "nothing was changed in $dest: restore it yourself or choose a new directory" >&2
  exit 1
}
for needed in CMakeLists.txt include/llama.h; do
  [ -f "$dest/$needed" ] || refuse "$dest/$needed is missing"
done
# Git leaves a file marked "assume unchanged" or "skip worktree" out of its
# status, even edited or deleted. No file may carry such a mark: in the list
# below, an unmarked file starts with "H".
# Only grep's "no matches" (1) is normal. pipefail also catches a failed Git listing.
if ! marked=$(
  git -C "$dest" --no-optional-locks ls-files -v |
    { grep -v '^H ' || [ "$?" -eq 1 ]; }
); then
  refuse "Could not check Git index flags in $dest"
fi
if [ -n "$marked" ]; then
  refuse "$dest has files that Git was told not to compare (assume-unchanged or skip-worktree):
$marked"
fi
# Staged, unstaged, untracked and ignored files, read without writing anything.
if ! changes=$(git -C "$dest" --no-optional-locks status --porcelain \
    --untracked-files=all --ignored); then
  refuse "Git could not examine $dest"
fi
if [ -n "$changes" ]; then
  refuse "$dest differs from llama.cpp $revision:
$changes"
fi
echo "llama.cpp $revision is in $dest"
