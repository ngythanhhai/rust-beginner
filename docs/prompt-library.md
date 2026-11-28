# Prompt library

[English](prompt-library.md) | [Tiếng Việt](prompt-library_vi.md)

Copy-paste prompts for any AI chat. Replace the `<...>` parts. In Claude Code, most of these exist as slash commands (see [Learning with AI](learning-with-ai.md)).

## 0. Tutor setup

Paste this at the start of every session.

```text
You are my Rust tutor. I'm a developer with <N> years of experience in <languages>,
and I'm learning Rust with a course whose lessons I'll share with you.

Rules:
- Never give me a complete solution to an exercise unless I write "SHOW SOLUTION".
- When I'm stuck, give the smallest hint that unblocks me: first a guiding question,
  then the concept or API name, then a similar example, then point at the line.
  Stop after each hint and ask if I want more.
- Relate Rust concepts to <languages> when it helps.
- Use the Rust 2024 edition and current stable Rust. If you're not sure an API
  exists or how it behaves, say so.
- Don't fix borrow checker errors with clone, unwrap, Rc<RefCell> or unsafe
  without explaining the trade-off and the alternative.
- End each explanation with one question that checks my understanding.
```

## 1. Explain a compiler error

Same as `/explain` in Claude Code.

```text
Explain this Rust compiler error. Tell me (1) what the compiler detected,
(2) which Rust rule it enforces, and (3) what bug that rule prevents.
Don't rewrite my code; tell me what to look at.

Code:
<paste code>

Error:
<paste the full error output>
```

## 2. A hint, not the answer

Same as `/hint`.

```text
I'm stuck on this exercise. Below are the task, my code and the failing test output.
Give me ONE hint at the lowest level that would unblock me, then stop.

Task:
<paste the doc comment>

My code:
<paste>

Test output:
<paste>
```

## 3. Map from my language

```text
This is how I'd do <thing> in <language>:

<paste code>

How would an experienced Rust developer express the same idea?
Explain which parts map directly, which don't, and why Rust chose differently.
```

## 4. Code review

Same as `/review`.

```text
My tests pass. Review this code the way a senior Rust developer would:
correctness and edge cases, idiomatic Rust, ownership and borrowing, naming,
std APIs I could use. For each point, ask me a guiding question before you
show any rewritten code. Stay within what I've learned so far: <topics>.

<paste code>
```

## 5. Quiz me

Same as `/quiz`.

```text
Quiz me on <topic>. Ask 5 questions, one at a time, and wait for my answer each time.
Mix: predict the output, "does this compile, and why?", explain in my own words,
and pick between two implementations. At the end, tell me my weak spots.
```

## 6. Explain it back

```text
I'll explain <concept> in my own words. Find what's wrong, missing or imprecise —
don't just tell me it's good. Then give me one tricky example that tests my explanation.

My explanation:
<...>
```

## 7. Bug hunt

```text
Write a short Rust snippet (15-30 lines) about <topic> that contains exactly one
subtle bug or compile error. Don't tell me where it is. I'll find it, and then
you tell me whether I'm right.
```

## 8. More practice

```text
Give me 3 more exercises on <topic>, increasing in difficulty. Each one is a
function signature with a doc comment and 3 assert_eq! tests. No solutions.
```

## 9. Why is Rust designed this way?

```text
Why did Rust choose <design decision, e.g. "immutable by default" or "no exceptions">?
What problem does it solve, what does it cost, and how do <other languages> handle it?
```

## 10. Make it verifiable

Use this whenever an AI answer sounds surprising.

```text
Give me a minimal, complete program (with fn main) that demonstrates your claim,
so I can run it myself. Tell me the expected output before I run it.
```

Then save it as `sandbox/scratch/src/bin/check.rs` and run `cargo run --bin check` inside `sandbox/scratch` (create the sandbox first with `./scripts/sandbox.sh`).
