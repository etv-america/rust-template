# rust-template: Architecture

Status: **draft** (YYYY-MM-DD). Requirements: [requirements.md](requirements.md).

## 1. Components

| Component | Responsibility | Requirements |
|---|---|---|
| `src/core.rs` (functional core) | Parse arguments into a closed `Command` enum; decide the `Reply` (stream, line, exit code). Pure: no I/O, clock or environment. | F-1, F-2, F-3 |
| `src/cli.rs` (imperative shell) | `run(args, out, err) -> u8`: ask the core, write the line, turn write errors into F-2 failures. | F-2 |
| `src/main.rs` | Collect `args_os` (lossy UTF-8), lock stdout/stderr, return the exit code. Nothing else. | N-1 |

```mermaid
flowchart LR
  main[main.rs] -->|args, stdout, stderr| run[cli::run]
  run -->|parse| core[core::parse / respond]
  core -->|Reply| run
  run -->|one line| out[(stdout / stderr)]
```

## 2. Functional core / imperative shell

Domain logic lives in `core` as functions from owned values to owned values (`String`, `Vec`, closed `enum`s), property-tested with proptest and mutation-tested with cargo-mutants. The shell is thin and tested in-process through `cli::run` with `Vec<u8>` and failing writers.

## 3. Decisions

| # | Decision | Why |
|---|---|---|
| A1 | `serde_json::json!` for output | Correct escaping of any name; `Value`'s `Display` cannot fail, so no `unwrap`. |
| A2 | Writers passed in (`&mut dyn Write`) | Tests run in-process, no subprocess or global state. |
