---
description: (Authors) Create a new lesson from the template and the curriculum
argument-hint: "<NN> <slug> \"<Title>\", e.g. 02 ownership \"Ownership\""
---

Create a new lesson: $ARGUMENTS

1. Read `CONTRIBUTING.md`, the lesson's entry in `docs/curriculum.md`, and lessons `00` and `01`
   as references for tone, depth and format.
2. Run `./scripts/new-lesson.sh $ARGUMENTS` to scaffold the folder.
3. Fill in, in this order: `solutions/exercises.rs` + `tests/exercises.rs` (make them pass),
   `src/exercises.rs` (same signatures, `todo!()` bodies, doc comments with the task),
   `examples/`, `README.md`, then `README_vi.md` with the same structure.
4. Verify every claim in the README (outputs, error codes, "does it compile?") by running it.
5. Update the roadmap status in `README.md` and `README_vi.md`.
6. Run `./scripts/check.sh` and fix everything it reports.
