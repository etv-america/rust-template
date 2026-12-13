# rust-template

> **Public snapshot** of the rust project template ETV (Emerging Technology Ventures) uses internally. The setup steps
> below describe our internal Gitea; on GitHub, use **Use this template**, then run `make init` with `NAME=<name>`.

Template for ETV Rust tools and libraries, pre-wired with the [ETV Rust standard](docs/rust-standard.md):

- functional core (`src/core.rs`) and imperative shell (`src/cli.rs`), example CLI `greet NAME` / `--version` with JSON output
- test-driven development with unit, `proptest` property and in-process shell tests, requirement traceability (`tests/trace.rs`)
- strict lints in `Cargo.toml` (clippy `all` + `pedantic`, no `unwrap`/`panic`/`unsafe`, no `#[allow]`), zero silent suppressions (`make suppressions`)
- tiered checks: `cargo check` → `cargo clippy -D warnings` → tests
- `cargo-deny` (advisories, licences, sources), `cargo-llvm-cov` 85 % line-coverage gate, `cargo-mutants` (`make mutate`)
- pinned toolchain (`rust-toolchain.toml`) and tool versions (`Makefile`), CI (`.gitea/workflows/ci.yml`), `AGENTS.md` for agents

## Use it

```sh
# Gitea: New Repository -> Template: rust-template, then
git clone <your repo> && cd <it>
make init      # crate and binary name from the git remote (NAME=<crate> without one)
make check     # first run installs the pinned cargo tools into .tools/ (several minutes)
```

Requirements: rustup (`mise use rust@stable`), a C linker (`gcc`), GNU make.

| Command | What |
|---|---|
| `make check` | everything CI runs |
| `make test` | tests |
| `make mutate` | mutation tests of the core |
| `make build` | release binary in `target/release/` |
| `make help` | all targets |
