---
description: Get the smallest useful hint for an exercise (not the answer)
argument-hint: "[lesson] [exercise], e.g. 01 ex05"
---

The learner is stuck on: $ARGUMENTS

1. Find the learner's lesson folder: `sandbox/lessons/NN-*/` if it exists, otherwise `lessons/NN-*/`
   (see AGENTS.md). If no lesson is given, use the most recently modified `src/exercises.rs` in either.
   Read the exercise's doc comment, the learner's current code and its tests.
2. Run `cargo test <exercise>` in that lesson folder and look at the actual failure or compile error.
3. Ask yourself what single misunderstanding blocks them. Give ONE hint at the lowest level of the
   hint ladder in AGENTS.md that would unblock them. Do not write the solution, do not edit files.
4. Finish by asking: "Want a stronger hint?" and tell them which ladder level they're at (1-5).
