#!/usr/bin/env bash
# Called only by trusted main workflow. Never push to main or force push.
set -euo pipefail
source_dir="$1"
branch=automation/roadmap-status
base="$(git rev-parse HEAD)"
exists=true
# Remote access errors must fail, not create/replace a branch accidentally.
if git ls-remote --exit-code --heads origin "refs/heads/$branch"; then
    git fetch origin "refs/heads/$branch"
    git switch --detach FETCH_HEAD
else
    status=$?
    test "$status" -eq 2
    exists=false
    git switch --detach "$base"
fi
mkdir -p docs/assets/readme
cp "$source_dir/progress.svg" "$source_dir/progress-mobile.svg" docs/assets/readme/
git add docs/assets/readme/progress.svg docs/assets/readme/progress-mobile.svg
if git diff --cached --quiet; then
    if "$exists"; then exit 0; fi
    git push origin "HEAD:refs/heads/$branch"
    exit 0
fi
git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
    commit -m 'chore(roadmap): refresh generated status'
git push origin "HEAD:refs/heads/$branch"
