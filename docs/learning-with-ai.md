# Learning Rust with AI

[English](learning-with-ai.md) | [Tiếng Việt](learning-with-ai_vi.md)

AI can help you learn Rust much faster — or let you finish every exercise and learn nothing. The difference is how you use it. This page describes the method the course is built around.

## Three roles

- **The compiler is the judge.** If it compiles and the tests pass, it works. If not, it doesn't — whatever anyone, AI included, says.
- **AI is the tutor.** It explains, asks questions, gives hints and reviews. It doesn't write your exercises.
- **You write the code.** Never commit code you can't explain line by line.

## Five rules

1. **Try first.** Read, predict, attempt. Ask AI after a real attempt — as a rule of thumb, after ~15 minutes stuck on the same problem.
2. **Ask for understanding, not answers.** "Why does this value move here?" teaches you more than "fix this".
3. **Verify everything.** AI is confidently wrong about Rust more often than you'd expect: old editions, methods that don't exist, crate APIs from three versions ago. Check with the compiler, the tests, `cargo doc --open`, docs.rs, or by running it in your sandbox (`sandbox/scratch`).
4. **Explain it back.** Once something clicks, explain it to the AI in your own words and ask it to find the gaps.
5. **Redo without help.** If you needed a level 4 or 5 hint, delete your solution the next day and write it again from memory.

## The learning loop

For each lesson:

1. **Read** the README. For every "Check yourself" question, write down your prediction before opening the answer.
2. **Run and break the examples** with `cargo run --example <name>`. Change things, read the errors, use `/explain` on the ones you don't understand.
3. **Solve the exercises** with `cargo test exNN`. Stuck? Climb the hint ladder below, one rung at a time.
4. **Get a review.** Tests green and `cargo clippy` clean → `/review`. Then compare with `solutions/`.
5. **Get quizzed.** `/quiz` asks you 5 new questions, one at a time.
6. **Tick the checklist** at the end of the lesson, honestly. Anything left unticked: re-read, or ask the AI to drill you on it.
7. **Write it down.** Three lines in your `NOTES.md`: what confused me, what clicked, which error codes I met.

## The hint ladder

Ask for the lowest rung that gets you moving again. `/hint` does this for you.

| Level | You get |
| --- | --- |
| 1 | A guiding question |
| 2 | The name of the concept or std API |
| 3 | A similar example on a different problem |
| 4 | The exact line and what's wrong with it |
| 5 | The solution (then redo it from memory tomorrow) |

Examples for an ownership exercise:

1. "What happens to `name` after you push it into the Vec?"
2. "Look up the difference between moving and borrowing (`&`)."
3. A five-line snippet that borrows a `String` instead of moving it, on another task.
4. "Line 12 moves `name` into the Vec; line 14 uses it again."
5. The fixed function.

Most learning happens at levels 1 and 2. Jumping straight to level 5 means skipping the lesson.

## Setting up your AI tool

### Claude Code

Run `claude` from the repo root. `CLAUDE.md` imports `AGENTS.md`, which puts Claude in tutor mode automatically. Commands:

| Command | When |
| --- | --- |
| `/hint 01 ex05` | stuck on an exercise |
| `/explain E0382` | an error or concept you don't get |
| `/review 01` | your tests pass |
| `/quiz 01` | end of a lesson |

### Other coding agents

Cursor, GitHub Copilot, Codex, Gemini CLI and most other agents read `AGENTS.md` at the repo root, so they get the same tutor rules. If yours doesn't, paste the **Tutor setup** prompt from the [prompt library](prompt-library.md) at the start of each chat. Each command above has an equivalent prompt in the library.

### Chat assistants

With Claude.ai, ChatGPT, Gemini or similar, start every session with the **Tutor setup** prompt from the [prompt library](prompt-library.md), then use the other prompts as needed.

### Turn off inline autocomplete for exercises

Ghost-text completion (Copilot, Cursor Tab and the like) types the solution before you have thought about it. Turn it off for Rust while you do exercises; turn it back on for projects if you like. VS Code with Copilot, in your user settings:

```json
"github.copilot.enable": {
  "rust": false
}
```

Keep rust-analyzer on: inferred types, inline errors and docs on hover are the good kind of help.

## Rust-specific AI traps

Watch for these in AI answers and push back:

- **`.clone()` to silence the borrow checker.** Sometimes right, often a design smell. Ask: "Can this work with a borrow instead? What does the clone cost?"
- **`.unwrap()` everywhere.** Fine in tests and prototypes. In real code, ask for proper error handling (lesson 07).
- **`Rc<RefCell<T>>` as the answer to every ownership problem.** Ask for a design with plain ownership first.
- **Lifetime annotations added until it compiles.** Ask the AI to justify each one.
- **`unsafe` to make an error go away.** Almost always wrong while you're learning.
- **Outdated code.** `extern crate`, `try!`, `#[macro_use]`, old edition idioms, old versions of tokio/clap/axum APIs. Check the `edition` in `Cargo.toml` and the crate version on docs.rs.
- **Invented APIs.** Plausible-looking methods that don't exist. `cargo check` settles it in seconds.
- **`as` casts to fix type mismatches.** `as` truncates silently; ask whether `From` or `TryFrom` fits better.

## Your notes

Keep a `NOTES.md`: in your fork if you want it on GitHub, or in `sandbox/` to keep it private. For example:

```markdown
## 2026-11-28 · Lesson 02
- Confused: why `let b = a;` invalidates `a` for String but not for i32
- Clicked: Copy types are duplicated, everything else is moved
- Errors met: E0382 (borrow of moved value)
```

Once a week, give your notes to the AI and ask it to quiz you on your past confusions. It works better than re-reading.
