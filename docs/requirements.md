# rust-template: System Requirements

Status: **draft** (YYYY-MM-DD). Companion documents: [architecture.md](architecture.md), [implementation.md](implementation.md).

Replace the example rows. Keep the table format (`| ID | … |`): `tests/trace.rs` reads the IDs from it.

## 1. Purpose

What the tool is for, who uses it (people, agents), and the two or three qualities that matter most.

## 2. Scope

**In scope:** … **Out of scope:** …

## 3. Functional requirements

**Must** = this release; **Should** = this release unless it slips; **Could** = later.

| ID | Requirement | Priority |
|---|---|---|
| F-1 | `greet NAME` prints `{"greeting":"Hello, NAME"}` as one line of JSON on stdout. | Must |
| F-2 | Usage errors and failed writes print `{"error":"…"}` on stderr and exit 1; nothing on stdout. | Must |
| F-3 | `--version` prints the crate version without network access. | Must |

## 4. Non-functional requirements

| ID | Requirement |
|---|---|
| N-1 | One self-contained release binary (`make build`), no runtime dependencies beyond libc. |

## 5. Quality requirements

| ID | Requirement |
|---|---|
| Q-1 | Test-driven development per the ETV Rust standard (`docs/rust-standard.md`); `make check` green before every merge. |
| Q-2 | Every requirement ID is named by a test or listed with a manual check in `traceability.md`. |

## 6. Open decisions

| # | Question | Recommendation |
|---|---|---|
| D1 | … | … |
