# Rust Beginner

**Learn Rust as a developer — AI is your tutor, the compiler is your judge.**

[English](README.md) | [Tiếng Việt](README_vi.md)

A hands-on Rust course for developers who already program in another language (JavaScript/TypeScript, Python, Java, C#, Go, ...). It skips "what is a variable" and spends its time on what makes Rust different — ownership, borrowing, traits, the type system, fearless concurrency. Along the way it teaches you to use AI to learn faster, **without letting it think for you**.

## Who is this for?

- **For:** junior to senior developers new to Rust. You can already write programs, use git and a terminal, and know basic data structures.
- **Not for:** people learning their first programming language, or switching careers into programming. Learn programming basics in any language first, then come back.

## How it works

Every lesson is a small Cargo package:

| Part | Purpose |
| --- | --- |
| `README.md` | concepts, explained by contrast with languages you know |
| `examples/` | runnable snippets to run, change and break |
| `src/exercises.rs` | your work: replace each `todo!()` |
| `tests/` | the spec: `cargo test` tells you when you're done |
| `solutions/` | reference solutions, for after your tests pass |

Every lesson follows the same loop:

1. **Read and predict** — answer the "Check yourself" questions before opening the answers.
2. **Run and break** the examples; read the compiler errors.
3. **Solve** the exercises. Stuck? Climb the hint ladder with AI, one rung at a time.
4. **Review** — tests green, then an AI code review, then compare with the solution.
5. **Consolidate** — AI quiz, checklist, three lines in your notes.

> The compiler is the judge. AI is the tutor. You write the code.

The full method is in [Learning Rust with AI](docs/learning-with-ai.md).

## Quick start

1. Install Rust: https://rustup.rs
2. Fork this repo so you can commit your progress, then clone your fork:

```bash
git clone https://github.com/<your-username>/rust-beginner.git
cd rust-beginner/lessons/00-getting-started
cargo test
```

3. Open [lessons/00-getting-started/README.md](lessons/00-getting-started/README.md) and start.

## Your sandbox

`sandbox/` is your own git-ignored folder for running and writing code. Nothing in it is ever committed, and it is a separate Cargo workspace, so it can't affect the lessons, the committed `Cargo.lock` or CI.

```bash
./scripts/sandbox.sh              # create sandbox/ with a scratch crate
./scripts/sandbox.sh lesson 01    # copy lesson 01's code into sandbox/lessons/
./scripts/sandbox.sh new my-idea  # a new crate for a bigger experiment
```

```text
sandbox/
├── Cargo.toml                # its own workspace: own Cargo.lock, own target/
├── scratch/                  # quick experiments (see below)
├── lessons/01-syntax-tour/   # your copy of a lesson: do the exercises here
└── my-idea/                  # anything you create with cargo new
```

In `sandbox/scratch`: edit `src/main.rs` and `cargo run`, or keep one file per experiment as `src/bin/<name>.rs` and `cargo run --bin <name>`. `cargo add` there only changes the sandbox.

Two ways to do the exercises:

- **In `lessons/` of your fork:** your progress is committed to GitHub, but upstream updates to a lesson can conflict with your edits.
- **In `sandbox/lessons/`:** `lessons/` stays untouched, so `git pull` always works; your work stays on your machine. If you maintain this repo, always work this way so your answers never end up in the exercises.

If your editor shows no types or errors in sandbox files, open `sandbox/` in its own window (`code sandbox`): rust-analyzer may only load the course workspace.

## Learning with AI

The repo is configured so that AI assistants act as a tutor, not a solution generator:

- [`AGENTS.md`](AGENTS.md) — tutor rules read by most AI coding tools (Claude Code, Cursor, GitHub Copilot, Codex, Gemini CLI, ...).
- [`CLAUDE.md`](CLAUDE.md) and [`.claude/commands/`](.claude/commands/) — slash commands for Claude Code:

| Command | Use it when |
| --- | --- |
| `/hint 01 ex05` | you're stuck on an exercise |
| `/explain E0382` | a compiler error or concept is unclear |
| `/review 01` | your tests pass |
| `/quiz 01` | you finish a lesson |

- [Prompt library](docs/prompt-library.md) — the same workflow as copy-paste prompts for any chat AI.

## Roadmap

About 12 weeks at 1–2 evenings per lesson. Details for every lesson: [curriculum](docs/curriculum.md).

**Phase 0 — Start**

| # | Lesson | Topics | Status |
| --- | --- | --- | --- |
| 00 | [Getting started](lessons/00-getting-started/README.md) | toolchain, cargo, compiler errors, AI setup | Ready |

**Phase 1 — Foundations: the Rust way**

| # | Lesson | Topics | Status |
| --- | --- | --- | --- |
| 01 | [Syntax tour](lessons/01-syntax-tour/README.md) | bindings, types, expressions, control flow | Ready |
| 02 | Ownership | move, `Copy`/`Clone`, `Drop` | Planned |
| 03 | Borrowing & slices | `&`, `&mut`, `String` vs `&str` | Planned |
| 04 | Structs & methods | `impl`, `self`, `derive` | Planned |
| 05 | Enums & pattern matching | `Option`, `match`, `if let` | Planned |
| 06 | Collections | `Vec`, `String`, `HashMap` | Planned |
| 07 | Error handling | `Result`, `?`, custom errors | Planned |
| 08 | Modules & crates | `mod`, `pub`, `use`, workspaces | Planned |
| P1 | Project: `todo-cli` | everything in phase 1 | Planned |

**Phase 2 — Abstraction & the type system**

| # | Lesson | Topics | Status |
| --- | --- | --- | --- |
| 09 | Generics | generic types, monomorphization | Planned |
| 10 | Traits | bounds, `impl Trait`, `dyn Trait` | Planned |
| 11 | Lifetimes | annotations, elision, `'static` | Planned |
| 12 | Closures & iterators | `Fn*`, adapters, `collect` | Planned |
| 13 | Testing & documentation | unit, integration, doc tests | Planned |
| 14 | Smart pointers | `Box`, `Rc`, `RefCell`, `Weak` | Planned |
| P2 | Project: `expr-calc` | everything in phase 2 | Planned |

**Phase 3 — Concurrency & production Rust**

| # | Lesson | Topics | Status |
| --- | --- | --- | --- |
| 15 | Concurrency | threads, channels, `Arc<Mutex>`, `Send`/`Sync` | Planned |
| 16 | Async Rust | `Future`, `async`/`await`, tokio | Planned |
| 17 | Macros | `macro_rules!`, proc macros overview | Planned |
| 18 | Unsafe & FFI | raw pointers, safe abstractions, Miri | Planned |
| 19 | Idiomatic & performant Rust | API design, patterns, benchmarks | Planned |
| P3 | Project: `kv-server` | everything in phase 3 | Planned |

## Repository structure

Every guide `X.md` has a Vietnamese twin `X_vi.md`.

```text
rust-beginner/
├── README.md                  # you are here
├── AGENTS.md                  # tutor rules for AI assistants
├── CLAUDE.md                  # Claude Code entry point (imports AGENTS.md)
├── CONTRIBUTING.md
├── LICENSE, LICENSE-CONTENT   # MIT (code), CC BY 4.0 (content)
├── Cargo.toml                 # workspace: lessons/*, projects/*
├── .claude/commands/          # /hint /explain /review /quiz /new-lesson
├── docs/
│   ├── curriculum.md          # syllabus: scope of every lesson and project
│   ├── learning-with-ai.md    # the method: loop, hint ladder, AI traps
│   └── prompt-library.md      # copy-paste prompts for any chat AI
├── lessons/
│   └── NN-topic/
│       ├── README.md          # the lesson
│       ├── examples/          # cargo run --example <name>
│       ├── src/exercises.rs   # your code
│       ├── tests/             # cargo test
│       └── solutions/         # cargo test --features solution
├── projects/                  # one milestone project per phase
├── sandbox/                   # git-ignored, yours: ./scripts/sandbox.sh
├── templates/lesson/          # skeleton for new lessons
└── scripts/                   # sandbox.sh, new-lesson.sh, check.sh, check-i18n.sh
```

## Contributing

Fixes, new lessons, translations and better exercises are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

- **Code** (`.rs`, `.toml`, `.sh`, `.yml` and `.json` files): [MIT License](LICENSE).
- **Written content** (all `.md` files): [CC BY 4.0](LICENSE-CONTENT). Code snippets inside the `.md` files may also be used under the MIT License.

You may reuse and adapt the material, commercially too, as long as you give credit, for example: "Based on Rust Beginner by Hai Nguyen, https://github.com/ngythanhhai/rust-beginner (CC BY 4.0)".
