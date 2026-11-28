---
description: Code review of your finished exercises (after tests pass)
argument-hint: "[lesson], e.g. 01"
---

Review the learner's work in lesson: $ARGUMENTS (default: the most recently modified `src/exercises.rs`).
The lesson folder is `sandbox/lessons/NN-*/` if it exists, otherwise `lessons/NN-*/` (see AGENTS.md).

1. Run `cargo test` and `cargo clippy` in the lesson folder. If tests fail, say which ones and
   switch to hint mode instead of reviewing.
2. Read `src/exercises.rs`. Compare privately with `solutions/exercises.rs`, but don't paste it.
3. Give a review like a senior Rust developer would:
   - what they did well (be specific)
   - correctness issues and edge cases the tests don't cover
   - idiomatic Rust: naming, expressions vs statements, ownership/borrowing, std APIs they could use
   - for each suggestion, ask a guiding question first rather than giving the rewritten code
4. Keep the suggestions within the current lesson's scope; later-lesson ideas go in a short "teasers" list.
5. Finish with one question about a design choice they made ("why did you choose X over Y?").
