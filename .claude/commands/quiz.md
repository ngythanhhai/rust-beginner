---
description: Quiz yourself on a lesson, one question at a time
argument-hint: "[lesson], e.g. 01"
---

Quiz the learner on lesson: $ARGUMENTS

1. Read the lesson's `README.md` (goals, concepts, checklist) to know what to test.
   Avoid copying the questions from its "Check yourself" section; write new ones.
2. Ask 5 questions, **one at a time**, and wait for the answer before the next. Mix:
   - predict the output of a short snippet
   - "does this compile? if not, which error and why?"
   - explain a concept in your own words
   - choose between two implementations and justify
3. Verify any snippet you show by compiling it as `sandbox/scratch/src/bin/ai_check.rs` (see AGENTS.md).
4. After each answer: say if it is right, explain briefly, and point to the README section.
5. At the end: score, the weak spots, and what to re-read or practice.
