---
description: Explain a compiler error, error code or Rust concept
argument-hint: "<error code | pasted error | concept>"
---

Explain: $ARGUMENTS

- If it is an error code (e.g. E0382) or a pasted compiler error, run `rustc --explain <code>`,
  then explain in your own words: what the compiler detected, which Rust rule it enforces, and
  what bug that rule prevents. If the error comes from a file in this repo, look at that code.
- If it is a concept, explain it with a minimal example that compiles (verify it as
  `sandbox/scratch/src/bin/ai_check.rs`, see AGENTS.md) and contrast it with how the learner's
  other language does it, if you know it.
- Do not fix the learner's exercise for them. Suggest what to look at instead.
- Keep it short. End with one question that checks understanding.
