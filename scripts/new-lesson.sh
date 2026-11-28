#!/usr/bin/env bash
# Scaffold a new lesson from templates/lesson.
# Usage: ./scripts/new-lesson.sh 02 ownership "Ownership"
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ $# -ne 3 ]]; then
  echo "usage: $0 <NN> <slug> \"<Title>\"   e.g. $0 02 ownership \"Ownership\"" >&2
  exit 1
fi
nn="$1"
slug="$2"
title="$3"

[[ "$nn" =~ ^[0-9]{2}$ ]] || { echo "NN must be two digits, got '$nn'" >&2; exit 1; }
[[ "$slug" =~ ^[a-z0-9]+(-[a-z0-9]+)*$ ]] || { echo "slug must be kebab-case, got '$slug'" >&2; exit 1; }

dest="lessons/$nn-$slug"
[[ ! -e "$dest" ]] || { echo "$dest already exists" >&2; exit 1; }

crate="l$nn-$slug"
cp -R templates/lesson "$dest"

# Values go through the environment so titles with special characters are copied literally.
NN="$nn" CRATE="$crate" CRATE_IDENT="${crate//-/_}" TITLE="$title" \
  find "$dest" -type f -exec perl -pi -e '
    s/\{\{NN\}\}/$ENV{NN}/g;
    s/\{\{CRATE\}\}/$ENV{CRATE}/g;
    s/\{\{CRATE_IDENT\}\}/$ENV{CRATE_IDENT}/g;
    s/\{\{TITLE\}\}/$ENV{TITLE}/g;
  ' {} +

echo "Created $dest (package $crate)."
echo "Next: write solutions + tests, then exercises, examples, README.md and README_vi.md."
echo "Check with: (cd $dest && cargo test --features solution) && ./scripts/check.sh"
