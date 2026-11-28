# Contributing

[English](CONTRIBUTING.md) | [Tiếng Việt](CONTRIBUTING_vi.md)

Thanks for helping! Fixes, new lessons, translations and better exercises are all welcome.

## Principles

- **Audience:** developers who already program. Don't explain programming basics; explain how Rust differs, and why.
- **Short and runnable.** A 5-line snippet plus a runnable example beats a long paragraph.
- **Verified.** Every output, error code and "does it compile?" answer in a lesson has been checked by actually running it.
- **Scoped.** Exercises only need concepts from the current lesson and earlier ones (see the [curriculum](docs/curriculum.md)).
- **Bilingual.** Every guide exists in English (`X.md`) and Vietnamese (`X_vi.md`).

## Adding a lesson

```bash
./scripts/new-lesson.sh 02 ownership "Ownership"
```

This copies `templates/lesson/` to `lessons/02-ownership/` (package `l02-ownership`). The workspace picks it up automatically. Then, in this order:

1. `solutions/exercises.rs` and `tests/exercises.rs` — until `cargo test --features solution` passes.
2. `src/exercises.rs` — the same signatures with `todo!()` bodies, and a doc comment per exercise that states the task with a concrete example.
3. `examples/` — one runnable file per concept (rename `demo.rs`).
4. `README.md` following the template sections, then `README_vi.md` with the same structure.
5. The roadmap tables in `README.md` and `README_vi.md`.

With Claude Code you can run `/new-lesson 02 ownership "Ownership"`. Review everything it writes as carefully as a pull request from a stranger.

## Lesson rules

- 4–8 exercises per lesson, from easy to hard. Functions are named after what they do; their tests are named `exNN_<function>`.
- `src/exercises.rs` must compile as is: `todo!()` bodies and `#![allow(unused_variables)]` at the top. Learners should see failing tests, not compile errors they didn't cause.
- No ```` ```rust ```` blocks in the doc comments of exercises: they would run as doc tests and fail. Use inline code such as `` `fizzbuzz(15) == "FizzBuzz"` ``.
- Tests live in `tests/exercises.rs`, so the same tests run against the exercises and the solution.
- A lesson declares its dependencies in its own `Cargo.toml` (no `workspace = true` for dependencies), so `./scripts/sandbox.sh lesson NN` can copy it into the sandbox.
- Try your own exercises in `sandbox/` (`./scripts/sandbox.sh lesson NN`), never in `lessons/`, so your answers don't end up in the stubs.
- Solutions are idiomatic, clippy-clean, and only use concepts from this lesson and earlier ones. A short comment may mention a later-lesson alternative.
- The README has every section of the template, including "Learn with AI" with at least one "AI trap".

## Translation rules

- Write English first. The Vietnamese version mirrors it section by section.
- Keep technical terms in English (ownership, borrow, trait, lifetime, crate...) and explain them in Vietnamese at first use when helpful.
- Never translate code, commands or compiler output. Comments inside code snippets may be translated.
- Links inside `X_vi.md` point to the `_vi` version of other guides.
- `AGENTS.md`, `CLAUDE.md` and `.claude/` are English only: they are read by AI tools.

## License of contributions

By contributing, you agree that your contributions are licensed under the same terms as the repo: MIT for code and CC BY 4.0 for written content (see the License section of the [README](README.md)).

## Before opening a pull request

```bash
./scripts/check.sh
```

It runs exactly what CI runs: formatting, exercises compile, clippy and tests against the solutions, and the translation check.
