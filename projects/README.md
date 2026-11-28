# Projects

[English](README.md) | [Tiếng Việt](README_vi.md)

Each phase of the course ends with a project that combines its lessons into a real program. Lessons teach concepts in isolation; projects are where you make design decisions.

| Project | After | What you build |
| --- | --- | --- |
| P1 `todo-cli` | lesson 08 | a todo manager on the command line, saved to a file |
| P2 `expr-calc` | lesson 14 | an expression calculator with a REPL |
| P3 `kv-server` | lesson 19 | an async TCP key-value server |

Full descriptions are in the [curriculum](../docs/curriculum.md).

## How a project is organized

```text
projects/pNN-name/
├── README.md / README_vi.md  # spec, milestones, acceptance criteria
├── Cargo.toml
├── src/                      # starter code: types and signatures, not the solution
└── tests/                    # acceptance tests, unlocked milestone by milestone
```

Unlike lessons, projects have **no reference solution**: there are many good designs. Work through the milestones in order, and use AI as a design reviewer:

```text
Here is my design for <milestone>: <types, modules, error strategy>.
What are the trade-offs? What would break first if requirements change?
Don't write the code for me.
```
