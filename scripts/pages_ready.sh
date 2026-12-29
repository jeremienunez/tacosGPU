#!/bin/sh
# Is GitHub Pages on for this repository, with GitHub Actions as its source?
# Prints ready=true or ready=false. Off is no failure: the owner decides when
# the page goes online. Any other error of the API is one.
set -eu
ready=false
if source=$(gh api "repos/$GITHUB_REPOSITORY/pages" --jq .build_type 2>&1); then
    if [ "$source" = workflow ]; then ready=true; fi
else
    case "$source" in *'HTTP 404'*) ;; *) echo "$source" >&2; exit 1 ;; esac
fi
if [ "$ready" = false ]; then
    echo '::notice::Nothing goes online yet. In Settings, Pages, set Source to GitHub Actions, then run this workflow on main.' >&2
fi
echo "ready=$ready"
