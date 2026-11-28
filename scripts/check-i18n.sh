#!/usr/bin/env bash
# Every guide X.md must have a Vietnamese twin X_vi.md, and every X_vi.md an English X.md.
# AI-config files (AGENTS.md, CLAUDE.md, .claude/) are English only.
# Learners' personal NOTES.md files and the git-ignored sandbox/ are not guides.
set -euo pipefail
cd "$(dirname "$0")/.."

missing=0
while IFS= read -r f; do
  case "$f" in
    *_vi.md) twin="${f%_vi.md}.md" ;;
    *) twin="${f%.md}_vi.md" ;;
  esac
  if [[ ! -f "$twin" ]]; then
    echo "missing: $twin (twin of $f)"
    missing=1
  fi
done < <(find . -name '*.md' \
  -not -path './target/*' -not -path './.git/*' -not -path './.claude/*' \
  -not -path './sandbox/*' \
  -not -name 'AGENTS.md' -not -name 'CLAUDE.md' -not -name 'NOTES.md')

if [[ "$missing" -eq 0 ]]; then
  echo "All guides have both English and Vietnamese versions."
fi
exit "$missing"
