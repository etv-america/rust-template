# ETV Rust development standard

How ETV builds Rust tools and libraries. It applies to every repo created from [`rust-template`](https://gitea.etvamerica.com/Emerging-Technology-Ventures/rust-template), and to agents (Claude Code, Codex, Pi) as much as people. The language choice itself (Python, Go, Rust or TypeScript) is made in the design docs, see the `systems-architecture` skill.

**Use Rust for:** performance- or memory-critical cores, parsers of untrusted input, no-GC or embedded targets (the Jetson Nanos), libraries that must be safe to call from other languages, and domain logic compiled to WebAssembly for a browser UI. **Not for:** quick prototypes or requirements that are still moving (Python), single-binary ops tools and network services where Go's compile speed and simplicity win.

## 1. Start a project

1. Gitea → **New Repository** → *Template*: `Emerging-Technology-Ventures/rust-template` (tick "Git content").
2. Clone it, then once: `make init` (crate and binary name from the git remote; `NAME=<crate>` without one), `git diff`, commit.
3. Write `docs/requirements.md`, `docs/architecture.md`, `docs/implementation.md` and get them reviewed before code.
4. `make check` must pass before every merge (CI runs the same target).

Toolchain: `mise use rust@stable` installs rustup; `rust-toolchain.toml` pins the exact version, clippy, rustfmt and llvm-tools. A C linker is required (`dnf install gcc`). `make tools` installs the pinned cargo tools into `.tools/` (the first run compiles them, several minutes).

## 2. Layout

| Path | What |
|---|---|
| `src/core.rs` (and siblings) | Functional core: pure functions over owned values, closed `enum`s, unit tests and `proptest!` next to the code |
| `src/cli.rs` | Imperative shell: `run(args, out, err) -> u8`, writes what the core decided, turns I/O errors into failures |
| `src/main.rs` | Entry point only: collect arguments, lock stdout/stderr, return the exit code |
| `tests/` | Integration tests of the shell (in-process, `Vec<u8>` writers) and `tests/trace.rs` (requirement traceability) |
| `docs/` | requirements, architecture, implementation plan, traceability, this standard |
| `Cargo.toml` `[lints]` | The lint policy (below) |
| `deny.toml` | cargo-deny: advisories, licences, bans, sources |

A workspace (several crates) moves `[lints]` to `[workspace.lints]` with `lints.workspace = true` in each member, and runs every `make` target from the root.

## 3. Design rules

- **Functional core, imperative shell.** The core never reads files, clocks, the environment or the network, and never mutates its inputs. Async, if any, stays in the shell; the core is sync.
- **Owned types at boundaries:** `String`, `Vec<T>`, `PathBuf`, `Arc<T>` for shared read-only state. Borrow (`&str`, `&[T]`) in parameters, return owned values. Avoid lifetime parameters on structs unless profiling demands them: they are the main source of borrow-checker churn for agents and people alike.
- **Closed enums** for states, commands and errors; exhaustive `match` without `_ =>` over your own enums. Library errors with `thiserror`, binaries may use `anyhow` in the shell.
- **No panics in production paths:** no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, indexing that can panic on input. `?` with context.
- **No `unsafe`** (`unsafe_code = "forbid"`). An exception goes through the architecture exception gate.
- **Output** is machine-readable: one JSON object per line via `serde_json` (`json!` / `Serialize`), errors as `{"error": "..."}` on stderr with a non-zero exit code.
- When choosing between two `&mut` targets fights the borrow checker, write in each `match` arm instead of selecting a reference (see `cli::run`).

## 4. Test-driven development

Red-Green-Refactor for every feature and fix (AGENTS.md). In addition:

- **Property tests** (`proptest`) for every core invariant: round-trips, "never panics on any input", one-line output, ordering, idempotence.
- **Shell tests** in-process through `run` with in-memory writers and a failing writer (closed pipe).
- **Traceability:** every requirement ID is named in a test (`// F-1`) or listed in `docs/traceability.md`; `tests/trace.rs` enforces it.
- **Coverage:** `make cover` (cargo-llvm-cov) fails under 85 % of lines.
- **Mutation tests:** `make mutate` (cargo-mutants, default `MUTATE=src/core.rs`) before a release or after changing the core. A missed mutant is a missing assertion; unviable mutants (do not compile) are fine.

## 5. Static analysis

| Tool | Setting |
|---|---|
| rustc | `unsafe_code = "forbid"`, `unused_must_use = "deny"`, `missing_docs = "warn"` (an error under `-D warnings`) |
| clippy | `all` deny, `pedantic` warn (error under `-D warnings`); deny `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `dbg_macro`, `print_stdout`, `print_stderr`, `allow_attributes`, `allow_attributes_without_reason`. Tests may unwrap (`clippy.toml`) |
| rustfmt | edition 2024, `max_width = 110` |
| cargo-deny | every RustSec advisory (vulnerable, unmaintained, unsound, yanked) fails; permissive licences only; no unknown registries or git sources |

**Zero silent suppressions.** `#[allow]` is forbidden by clippy itself. An approved exception uses `#[expect(lint, reason = "...")]` with `// approved: <user> <YYYY-MM-DD> <reason>` on the same line; `make suppressions` rejects any `allow`/`expect`/`rustfmt::skip`/`coverage(off)` attribute without that note. Relaxing a level in `Cargo.toml` or adding to an `ignore` list in `deny.toml` needs the same approval.

## 6. Make targets

| Target | What |
|---|---|
| `make init` | once, in a new repo: crate and binary name from the git remote (`NAME=<crate>` without one) |
| `make tools` | install the pinned cargo-llvm-cov, cargo-deny, cargo-mutants into `.tools/` |
| `make fmt` | rustfmt + clippy machine fixes |
| `make lint` | suppressions, `cargo fmt --check`, `cargo check`, then `cargo clippy -D warnings` |
| `make vuln` | `cargo deny check` |
| `make test` | all tests |
| `make cover` | coverage, fails under `COVER_MIN` (85) |
| `make mutate` | mutation tests of `MUTATE`; not in `check` |
| `make check` | lint, vuln, test, cover: what CI runs |
| `make build` | optimised release binary in `target/release/` |

## 7. Workflow

One branch and PR per phase of `docs/implementation.md`. Each PR lists the requirement IDs it covers, the `make check` result, TDD exceptions and anything skipped. Tool and toolchain bumps go in their own commits.

## 8. PR checklist

- [ ] Tests written first and seen failing for the expected reason; property tests for new core invariants
- [ ] `make check` green; no new suppression without a recorded approval
- [ ] Core stays pure; I/O only in the shell
- [ ] Requirement IDs named in tests and the PR; docs updated

## 9. Agent guardrails

agent-config's `agent-guardrails` hook (Claude Code, Pi) blocks new unapproved `#[allow]`/`#[expect]`/`rustfmt::skip` before an edit (`AGENT_HOOK_RUST_ALLOW`), and after an edit runs `cargo check`, then clippy once check passes (`AGENT_HOOK_RUST`), reporting `file:line:col: error[lint]: message` once per finding. Agents fix those findings first (Level 1), then read the failing slice or run one test (Level 2), and run `make check` before reporting done (Level 3).
