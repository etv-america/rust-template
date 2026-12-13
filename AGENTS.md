# AGENTS.md

Rules for every agent (and person) changing this repo. The full standard: [docs/rust-standard.md](docs/rust-standard.md).

## Design before code

New features start with `docs/requirements.md` (with IDs), `docs/architecture.md` and `docs/implementation.md` (skill `systems-architecture`). Each is drafted on Wiki.js and approved by the user at its gate; the approved text then lands here and the wiki page becomes a link to it. Implement only after the last gate. Requirements planned for a later phase go in the Deferred table of `docs/traceability.md`.

## Functional core, imperative shell

Domain logic goes in pure modules (`src/core.rs` and its siblings): owned values in, owned values out, closed `enum`s for states and errors, no I/O, clock, environment or randomness. The shell (`src/cli.rs`, `src/main.rs`) gathers inputs, calls the core and performs what it decided. Keep async, if any, in the shell.

## Test-driven development (required)

1. **RED:** one test for one behaviour (unit test next to the code, `proptest!` for invariants, `tests/` for the shell). Run it and confirm it fails *for the expected reason*, not a compile error in the test itself.
2. **GREEN:** the minimal code to pass. Run the **whole** suite (`make test`).
3. **REFACTOR:** only while green.

No production code without a failing test first. A test that passes straight away is a characterisation guard: label it in the PR. Exceptions (configuration, generated files, docs) are listed in the PR.

## The compile loop (tiered, concise first)

1. `cargo check --all-targets --all-features --message-format=short` until clean: ownership, borrowing, lifetimes, trait bounds. Fix the first error first; `rustc --explain E0xxx` when the message is not enough.
2. Then `cargo clippy --all-targets --all-features -- -D warnings`.
3. Then `cargo test` (one test: `cargo test <name>`).

The agent-guardrails hook runs 1 → 2 after every edit and reports `file:line:col: error[lint]: message`.

## Before every commit

```sh
make check   # suppressions, rustfmt --check, cargo check, clippy -D warnings, cargo-deny, tests, coverage >= 85 %
```

- Run it from the repo root after every change, and report what still fails. `make fmt` formats and applies clippy's machine fixes.
- **Zero silent suppressions.** Never add `#[allow(...)]`, `#[expect(...)]`, `#[rustfmt::skip]`, `#[coverage(off)]`, a relaxed lint level in `Cargo.toml`, or an `ignore`/exception in `deny.toml` on your own. If you think one is needed, stop and ask the user, quoting the lint, `file:line` and why. Only after approval: `#[expect(clippy::<lint>, reason = "...")] // approved: <user> <YYYY-MM-DD> <reason>` (`make lint` rejects attributes without that note; `allow_attributes` forbids `#[allow]` outright).
- No `unwrap`/`expect`/`panic!` outside tests; return `Result` with context. No `unsafe` (forbidden in `Cargo.toml`).
- Prefer owned types (`String`, `Vec<T>`, `PathBuf`, `Arc<T>` for shared read-only state) at boundaries; borrow in parameters. Avoid lifetime parameters on structs unless profiling demands them.
- Tests use temp dirs and in-memory writers only: no external network, no secrets.
- Tests and commits name the requirement IDs they cover (`// F-1`, `F-1: greet`).
- Tool versions are pinned in the `Makefile` (`*_V`) and the toolchain in `rust-toolchain.toml`; bump them on purpose, in their own commit.
- Mutation tests (`make mutate`) before a release or after changing the core: every missed mutant is a missing assertion.

## Workflow

One branch and PR per phase into `main`. Each PR states the requirement IDs covered, the `make check` result, and anything skipped.
