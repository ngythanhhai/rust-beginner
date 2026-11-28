#!/usr/bin/env bash
# Your personal, git-ignored workspace in sandbox/. Nothing in it is ever committed.
#
#   ./scripts/sandbox.sh              create sandbox/ with a scratch crate (safe to re-run)
#   ./scripts/sandbox.sh lesson 01    copy lesson 01's code to sandbox/lessons/ and work there
#   ./scripts/sandbox.sh new <name>   create a new crate sandbox/<name>
set -euo pipefail
cd "$(dirname "$0")/.."

die() {
  echo "$*" >&2
  exit 1
}

usage() {
  sed -n '4,6p' "$0" | sed 's/^# //'
}

init() {
  if [[ ! -f sandbox/Cargo.toml ]]; then
    mkdir -p sandbox
    cat >sandbox/Cargo.toml <<'EOF'
# Your sandbox: a Cargo workspace of its own, ignored by git and separate from the course
# workspace, so nothing here touches the course's Cargo.lock, CI or lessons.
# `cargo new <name>` inside sandbox/ adds the new crate to `members` automatically.
[workspace]
resolver = "3"
members = []

[workspace.package]
edition = "2024"
rust-version = "1.85"
EOF
  fi

  if [[ ! -d sandbox/scratch ]]; then
    # `cargo new` registers the crate in sandbox's workspace; then we replace its files.
    cargo new --quiet --vcs none sandbox/scratch
    cat >sandbox/scratch/Cargo.toml <<'EOF'
[package]
name = "scratch"
version = "0.1.0"
edition.workspace = true
publish = false
# `cargo run` runs src/main.rs even when src/bin/ contains other programs.
default-run = "scratch"

[dependencies]
EOF
    cat >sandbox/scratch/src/main.rs <<'EOF'
//! Your scratch pad. Nothing in sandbox/ is committed, so experiment freely.
//!
//! - Quick experiment: edit this file, then `cargo run`.
//! - One file per experiment: create `src/bin/<name>.rs` with a `fn main`,
//!   then `cargo run --bin <name>`.
//! - Need a crate? `cargo add <crate>` only changes the sandbox's Cargo.toml.

fn main() {
    println!("Hello, sandbox!");
}
EOF
    echo "Created sandbox/ (git-ignored). Try: cd sandbox/scratch && cargo run"
    echo "No IDE hints in sandbox files? Open sandbox/ in its own editor window (e.g. code sandbox)."
  fi
}

copy_lesson() {
  local nn="$1"
  [[ "$nn" =~ ^[0-9]{2}$ ]] || die "lesson number must be two digits, e.g. 01"
  local matches=(lessons/"$nn"-*/)
  [[ -d "${matches[0]}" ]] || die "no lesson $nn in lessons/"
  local src="${matches[0]%/}"
  local dest="sandbox/$src"
  [[ ! -e "$dest" ]] || die "$dest already exists and may contain your work. Delete it first to start over."

  init
  local pkg
  pkg=$(perl -ne 'if (/^name = "(.+)"/) { print $1; exit }' "$src/Cargo.toml")
  cargo new --quiet --vcs none --lib --name "$pkg" "$dest"
  rm -rf "${dest:?}/src" "$dest/Cargo.toml"
  # Code only: the README stays in lessons/, which is the version you keep reading.
  local part
  for part in Cargo.toml src tests solutions examples; do
    if [[ -e "$src/$part" ]]; then
      cp -R "$src/$part" "$dest/"
    fi
  done
  echo "Copied the code of $src to $dest."
  echo "Read $src/README.md, write your code in $dest/src/exercises.rs, then:"
  echo "  cd $dest && cargo test"
}

new_crate() {
  local name="$1"
  init
  [[ ! -e "sandbox/$name" ]] || die "sandbox/$name already exists"
  cargo new --quiet --vcs none "sandbox/$name"
  echo "Created sandbox/$name. Try: cd sandbox/$name && cargo run"
}

case "${1:-}" in
"") init ;;
lesson)
  [[ $# -eq 2 ]] || die "$(usage)"
  copy_lesson "$2"
  ;;
new)
  [[ $# -eq 2 ]] || die "$(usage)"
  new_crate "$2"
  ;;
-h | --help) usage ;;
*) die "$(usage)" ;;
esac
