# Lesson 00 — Getting Started: Toolchain, Cargo and This Repo

[English](README.md) | [Tiếng Việt](README_vi.md)

> **Time:** ~1 h · **Prerequisites:** you can program in some language · **Run:** `cargo test` in this folder

## Goals

After this lesson you can:

- install the Rust toolchain and set up an editor that helps you
- use cargo for the everyday loop: check, build, run, test, fmt, clippy, doc
- describe the layout of a Rust package and of a lesson in this repo
- read a compiler error and look up its error code
- use your AI assistant in tutor mode

## Mental model shift

- **`cargo` is npm + pip + maven + `go` in one tool:** build system, package manager, test runner and doc generator.
- **The compiler is strict and talkative on purpose.** Many bugs that are runtime errors elsewhere are compile errors in Rust. Reading errors carefully is a core skill.
- **`cargo check` is your fast feedback loop.** It type-checks without producing a binary; you'll run it far more often than `cargo build`.

## Concepts

### 1. The toolchain

| Tool | Role | Closest analogue |
| --- | --- | --- |
| `rustup` | installs and updates toolchains | nvm, pyenv, sdkman |
| `rustc` | the compiler | javac, tsc |
| `cargo` | build, dependencies, tests, run | npm, pip, maven, go |
| `rustfmt` | formatter | prettier, black, gofmt |
| `clippy` | linter | eslint, pylint |
| `rust-analyzer` | language server for your editor | tsserver, pylance |

Install from https://rustup.rs, then verify:

```bash
rustc --version
cargo --version
cargo clippy --version
```

Editor: VS Code with the `rust-analyzer` extension (this repo recommends it), RustRover, or Zed / Neovim / Helix with rust-analyzer.

### 2. Cargo, every day

```bash
cargo new hello        # new binary package (cargo new --lib for a library)
cargo check            # type-check only: the fastest feedback
cargo build            # debug build into target/debug
cargo run              # build + run
cargo test             # build + run tests
cargo fmt              # format the code
cargo clippy           # lint: bugs and non-idiomatic code
cargo doc --open       # docs for your code AND all dependencies, offline
cargo add rand         # add a dependency to Cargo.toml
cargo build --release  # optimized build into target/release
```

Debug builds compile fast, run slower and panic on integer overflow. Release builds are optimized. Always measure performance in release.

### 3. Anatomy of a package

```text
hello/
├── Cargo.toml   # manifest: name, edition, dependencies (like package.json)
├── Cargo.lock   # exact resolved versions
├── src/
│   ├── main.rs  # root of a binary crate → an executable
│   └── lib.rs   # root of a library crate → reusable code
├── tests/       # integration tests: each file is compiled as its own crate
├── examples/    # runnable examples: cargo run --example <name>
└── target/      # build output (git-ignored)
```

`edition = "2024"` in `Cargo.toml` picks the language edition. Editions are opt-in sets of language changes, and crates of different editions work together. If code from a blog post or an AI uses `extern crate` or `try!`, it was written for an old edition.

### 4. How lessons in this repo work

The repo is a **Cargo workspace**: every lesson is a package, and all of them share one `target/` folder.

```text
lessons/NN-topic/
├── README.md         # the lesson
├── examples/         # cargo run --example <name>
├── src/lib.rs        # wiring, you don't need to touch it
├── src/exercises.rs  # ← your work
├── tests/            # the spec: read it to see what's expected
└── solutions/        # reference solutions
```

```bash
cd lessons/00-getting-started
cargo test                      # test your exercises
cargo test ex02                 # only tests whose name contains "ex02"
cargo test --features solution  # the same tests, against the reference solution
```

Every exercise starts as `todo!()`: a macro that compiles but panics with "not yet implemented" when it runs. So every test starts red. Your job is to turn them green.

You can do the exercises right here, or in your git-ignored sandbox so that `lessons/` stays untouched. From the repo root:

```bash
./scripts/sandbox.sh lesson 00
cd sandbox/lessons/00-getting-started
cargo test
```

The sandbox also has a `scratch` crate for trying out any snippet. See [Your sandbox](../../README.md#your-sandbox) to choose between the two.

### 5. Reading compiler errors

Run the example, then break it on purpose:

```bash
cargo run --example hello
```

In `examples/hello.rs`, change `let year: u32 = 2015;` to `let year: u32 = "2015";` and run it again:

```text
error[E0308]: mismatched types
 --> lessons/00-getting-started/examples/hello.rs:6:21
  |
6 |     let year: u32 = "2015";
  |               ---   ^^^^^^ expected `u32`, found `&str`
  |               |
  |               expected due to this

For more information about this error, try `rustc --explain E0308`.
```

How to read it:

- `error[E0308]` — the error code. `rustc --explain E0308` prints a full explanation with examples.
- `-->` — file, line and column.
- `^^^` — what is wrong; `---` — the reason the compiler expected something else.
- `help:` / `note:` lines (when present) often contain the exact fix.
- With many errors, fix the **first** one first: later errors are often consequences of it.

Undo the change when you're done.

### 6. Your AI tutor

Read [Learning Rust with AI](../../docs/learning-with-ai.md) once, now. In short:

- **Claude Code:** run `claude` from the repo root. `AGENTS.md` / `CLAUDE.md` put it in tutor mode; use `/hint`, `/explain`, `/review`, `/quiz`.
- **Other agents** (Cursor, Copilot, Codex, ...): most read `AGENTS.md` automatically.
- **Chat AI:** paste the Tutor setup prompt from the [prompt library](../../docs/prompt-library.md).
- **Turn off inline autocomplete** for Rust while doing exercises.

## Coming from other languages

| You know | In Rust |
| --- | --- |
| `package.json`, `pom.xml`, `go.mod` | `Cargo.toml` |
| lock files (`package-lock.json`, `go.sum`) | `Cargo.lock` |
| `npm install x`, `pip install x`, `go get x` | `cargo add x` |
| `npm test`, `pytest`, `mvn test`, `go test` | `cargo test` |
| `node main.js`, `python main.py`, `go run .` | `cargo run` |
| eslint / prettier, black, gofmt | `cargo clippy` / `cargo fmt` |
| `node_modules`, venv | none: sources cached in `~/.cargo`, builds in `target/` |

## Check yourself

Answer first, then open the answer.

1. What is the difference between `cargo check` and `cargo build`, and why use `check` most of the time?

   <details><summary>Answer</summary>

   `check` runs the compiler's analysis (types, borrows) but skips code generation, so it's much faster. You only need `build` when you want a binary to run.
   </details>

2. Where does `cargo build --release` put the binary?

   <details><summary>Answer</summary>

   In `target/release/`. In this workspace that is the `target/` folder at the repo root, shared by all lessons.
   </details>

3. You run `cargo test` and a test fails with `not yet implemented`. What does that mean?

   <details><summary>Answer</summary>

   The function still contains `todo!()`, which panics when called. The code compiles, the exercise just isn't done yet.
   </details>

4. Should `Cargo.lock` be committed?

   <details><summary>Answer</summary>

   Yes. It makes builds reproducible. Since 2023 the Cargo team recommends committing it by default, for libraries as well as applications.
   </details>

## Exercises

Open `src/exercises.rs` and run `cargo test`.

| # | Function | Practices |
| --- | --- | --- |
| ex01 | `answer` | the edit → test loop |
| ex02 | `add` | parameters and return values |
| ex03 | `greet` | the `format!` macro |
| ex04 | `count_in_range` | already passes: make `cargo clippy` quiet |

```bash
cargo test           # all exercises
cargo test ex03      # one exercise
cargo clippy         # for ex04
```

For ex04, clippy may show new warnings after you fix the first ones. Keep going until it is quiet, and make sure you understand each warning — don't just apply `cargo clippy --fix`.

## Learn with AI

- **Practice reading errors:** break `examples/hello.rs` in three different ways (remove a `;`, misspell a variable, remove the `!` of `println!`) and run `/explain` on each error. Did the AI's explanation match `rustc --explain`?
- **Map your tools:**

  ```text
  I use <npm / maven / pip / go> every day. Map my everyday commands to cargo,
  and tell me which cargo features have no equivalent in my tool.
  ```

- **Understand the lints:** after ex04, ask "why does clippy prefer `&[i32]` over `&Vec<i32>` for a parameter?"
- **AI trap:** outdated install instructions and old-edition code. Trust https://rustup.rs and the `edition` in `Cargo.toml` over the AI's memory.

## Checklist

- [ ] `cargo --version` works and my editor shows inferred types
- [ ] I can explain the difference between `check`, `build`, `run` and `test`
- [ ] I know where exercises, tests and solutions live in each lesson
- [ ] I can find the error code in a compiler message and look it up
- [ ] My AI tool is in tutor mode (I tried `/hint` or the Tutor setup prompt)
- [ ] All 4 exercises pass and `cargo clippy` is clean

## Further reading

- The Rust Book, chapter 1 — Getting Started: https://doc.rust-lang.org/book/ch01-00-getting-started.html
- The Cargo Book: https://doc.rust-lang.org/cargo/
- The Edition Guide: https://doc.rust-lang.org/edition-guide/
- Clippy lints list: https://rust-lang.github.io/rust-clippy/

**Next:** [Lesson 01 — Syntax Tour](../01-syntax-tour/README.md)
