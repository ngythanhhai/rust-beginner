# Curriculum

[English](curriculum.md) | [Tiếng Việt](curriculum_vi.md)

The syllabus of the whole course. For each lesson: what it **covers**, the **mindset shift** it asks of a developer coming from another language, and what to **drill with AI**.

For authors this is the scope contract: a lesson's exercises should only need concepts from that lesson and the ones before it. Later concepts may appear as teasers.

- **Audience:** developers who can already program (junior and up). We never explain what a variable, a loop or a class is; we explain how Rust differs.
- **Pace:** about one lesson per 1–2 evenings, ~12 weeks in total. Phase 1 is the steepest part: don't rush lessons 02–03.

## Phase 0 — Start (week 1)

### 00 · Getting started

- **Covers:** rustup and the toolchain, the cargo workflow (check, build, run, test, fmt, clippy, doc), package layout, editions, how lessons in this repo work, reading compiler errors.
- **Shift:** the compiler is strict and talkative on purpose. Reading its errors is a core skill, not a chore.
- **AI focus:** set up tutor mode; use AI to decode your first compiler errors.

## Phase 1 — Foundations: the Rust way (weeks 1–4)

### 01 · Syntax tour

- **Covers:** bindings, `mut`, shadowing, `const`; integers, floats, `char`, `bool`, tuples, arrays; explicit conversions (`as`, `From`, `TryFrom`); integer overflow; functions; expressions vs statements; `if`, `loop`, `while`, `for`, labels; formatting macros.
- **Shift:** immutable by default, (almost) everything is an expression, no implicit conversions.
- **AI focus:** map syntax from your language; challenge every `as` cast an AI suggests.

### 02 · Ownership

- **Covers:** stack vs heap, the ownership rules, move semantics, `Copy` vs `Clone`, `Drop` and RAII, ownership through function arguments and return values.
- **Shift:** every value has exactly one owner and assignment can *move* it. No garbage collector, no manual `free`.
- **AI focus:** predict-the-error drills (E0382); ask AI to draw the ownership timeline of your code.

### 03 · Borrowing & slices

- **Covers:** `&` and `&mut`, the "many readers XOR one writer" rule, non-lexical lifetimes, slices, `String` vs `&str`, why dangling references cannot compile.
- **Shift:** references are loans checked at compile time, not pointers you manage.
- **AI focus:** explain E0499 / E0502 / E0506; refuse `.clone()` as the default fix.

### 04 · Structs & methods

- **Covers:** named, tuple and unit structs; `impl` blocks; `self`, `&self`, `&mut self`; associated functions and `new` constructors; `#[derive(Debug, Clone, PartialEq)]`; struct update syntax.
- **Shift:** data (`struct`) and behavior (`impl`) are separate; no inheritance, no constructor keyword, no null fields.
- **AI focus:** "how would I model this Java/C#/TS class in Rust?" — then question the answer.

### 05 · Enums & pattern matching

- **Covers:** enums carrying data (sum types), `Option<T>`, `match` and exhaustiveness, `if let`, `let else`, `matches!`, guards, `@` bindings, destructuring nested data.
- **Shift:** there is no null — absence is a type. Make invalid states unrepresentable.
- **AI focus:** model a domain (payment status, shapes, commands) with enums and have AI review the model.

### 06 · Collections

- **Covers:** `Vec<T>`; `String` as UTF-8 and why `s[i]` doesn't exist; `HashMap` and the entry API; `HashSet`; iterating while borrowing; common borrow errors with collections.
- **Shift:** strings are UTF-8 bytes, not arrays of chars; changing a collection while you hold a reference into it is rejected.
- **AI focus:** API discovery ("which `Vec` method does X?"), then verify in the std docs.

### 07 · Error handling

- **Covers:** `panic!` vs `Result`; `unwrap`/`expect` and when they're fine; the `?` operator; `Option`/`Result` combinators (`map`, `and_then`, `ok_or`, `unwrap_or_else`); custom error enums; `From` for error conversion; `Box<dyn Error>`; overview of `thiserror` and `anyhow`.
- **Shift:** errors are values in the type signature, not exceptions; the caller has to decide.
- **AI focus:** compare with `try/catch` and `if err != nil`; ask AI to review your error types.

### 08 · Modules, crates & packages

- **Covers:** the module tree; `mod`, `pub`, `use`; paths (`crate::`, `super::`, `self::`); files and folders; library vs binary crates; workspaces; dependencies, semver and features; visibility as API design.
- **Shift:** modules are declared in code, not discovered from the file system.
- **AI focus:** ask AI to walk you through the module tree of a real crate you use.

### Project P1 · `todo-cli`

A command-line todo manager: add, list, done, remove, priorities, saved to a file. Uses structs, enums, collections, errors and modules. Optional: `clap` for argument parsing, `serde` for JSON.

## Phase 2 — Abstraction & the type system (weeks 5–8)

### 09 · Generics

- **Covers:** generic functions, structs, enums and `impl` blocks; trait bounds as a preview; monomorphization (zero cost); const generics basics.
- **Shift:** generics are compiled per concrete type — like C++ templates but checked up front, unlike Java's type erasure.
- **AI focus:** generalize a function from lesson 06 and ask AI to justify every bound it adds.

### 10 · Traits

- **Covers:** defining and implementing traits; default methods; bounds and `where`; `impl Trait` in argument and return position; `dyn Trait` and dyn compatibility (formerly "object safety"); common std traits (`Display`, `Debug`, `From`/`Into`, `Default`, `PartialEq`/`Eq`, `PartialOrd`/`Ord`, `Hash`, `Clone`/`Copy`); `derive`; the orphan rule; operator overloading.
- **Shift:** shared behavior comes from traits, not class inheritance; static vs dynamic dispatch is your explicit choice.
- **AI focus:** debate "interface vs trait" with AI; let it quiz you on static vs dynamic dispatch.

### 11 · Lifetimes

- **Covers:** why lifetimes exist; annotations in functions and structs; elision rules; `'static`; common misconceptions (annotations don't change how long values live).
- **Shift:** lifetimes describe relationships between references, and the compiler checks them.
- **AI focus:** ask AI to explain each annotation in your code; watch for AI adding lifetimes that aren't needed.

### 12 · Closures & iterators

- **Covers:** closures and capture modes; `Fn`, `FnMut`, `FnOnce`; `move`; the `Iterator` trait; adapters (`map`, `filter`, `enumerate`, `zip`, `take`, `skip`, `flat_map`, `fold`); `collect` and type inference; laziness; implementing `Iterator`; loops vs iterators performance.
- **Shift:** iterator chains are idiomatic and compile to code as fast as hand-written loops.
- **AI focus:** refactor your earlier loops into iterator chains, then ask AI whether readability improved.

### 13 · Testing & documentation

- **Covers:** unit tests and `#[cfg(test)]`; integration tests; doc tests; `#[should_panic]`; tests returning `Result`; organizing tests; doc comments, rustdoc and `cargo doc`.
- **Shift:** tests and docs live next to the code, and examples in docs are tested.
- **AI focus:** write tests first, let AI propose missing edge cases, then decide which ones matter.

### 14 · Smart pointers

- **Covers:** `Box<T>` and recursive types; `Deref`; `Drop`; `Rc<T>`; `RefCell<T>` and interior mutability; `Weak<T>` and reference cycles; choosing between them.
- **Shift:** shared ownership and shared mutation are explicit, opt-in costs.
- **AI focus:** when AI reaches for `Rc<RefCell<T>>`, ask for a design with plain ownership first.

### Project P2 · `expr-calc`

An expression calculator with a REPL: tokenizer → parser → AST (`Box`) → evaluator, variables, error messages that point at the position of the mistake. Uses enums, traits, iterators, errors and smart pointers, with many tests.

## Phase 3 — Concurrency & production Rust (weeks 9–12)

### 15 · Concurrency

- **Covers:** threads and `move` closures; scoped threads; channels (`mpsc`); `Mutex` and `RwLock`; `Arc`; `Send` and `Sync`; atomics overview; `rayon` overview.
- **Shift:** data races are compile errors ("fearless concurrency").
- **AI focus:** ask AI why a type is not `Send`; compare with goroutines and Java threads.

### 16 · Async Rust

- **Covers:** `Future` and `async`/`await`; why a runtime is needed; tokio basics (runtime, `spawn`, `join!`, `select!`); async I/O; async vs threads; pitfalls (blocking inside async, non-`Send` futures).
- **Shift:** futures are lazy state machines; nothing runs until something polls them.
- **AI focus:** compare with JS promises, C# tasks, Python asyncio; check tokio APIs against the version on docs.rs.

### 17 · Macros

- **Covers:** `macro_rules!` (matchers, repetition, hygiene); when a macro is the wrong tool; procedural macros overview (derive, attribute, function-like); `cargo expand`.
- **Shift:** macros transform syntax at compile time, with hygiene — not text substitution like the C preprocessor.
- **AI focus:** ask AI to expand a macro by hand, step by step, then check it with `cargo expand`.

### 18 · Unsafe & FFI

- **Covers:** what `unsafe` allows (and what it doesn't); raw pointers; safe abstractions over unsafe code; calling C through FFI; Miri to detect undefined behavior.
- **Shift:** `unsafe` doesn't turn off the borrow checker; it makes you responsible for invariants the compiler can't check.
- **AI focus:** treat any AI-suggested `unsafe` as a red flag and ask for the safe alternative.

### 19 · Idiomatic & performant Rust

- **Covers:** Rust API guidelines; newtype, builder and typestate patterns; `From`/`AsRef`/`Into` in APIs; `clippy::pedantic`; benchmarking with `criterion`; profiling; avoiding needless clones and allocations.
- **Shift:** zero-cost abstractions — measure, don't guess.
- **AI focus:** AI-assisted review of a project you wrote, then benchmark its suggestions.

### Project P3 · `kv-server`

An async TCP key-value server on tokio: a small text protocol (`GET`/`SET`/`DEL`), many concurrent clients, TTL, persistence with an append-only log, graceful shutdown, and integration tests that talk to the real server.

## Official sources

Every lesson links to the official material for the full story:

- The Rust Programming Language ("the Book"): https://doc.rust-lang.org/book/
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- Standard library docs: https://doc.rust-lang.org/std/
- The Cargo Book: https://doc.rust-lang.org/cargo/
- Rust API Guidelines: https://rust-lang.github.io/api-guidelines/
- Tokio tutorial: https://tokio.rs/tokio/tutorial
- The Rustonomicon (unsafe): https://doc.rust-lang.org/nomicon/
