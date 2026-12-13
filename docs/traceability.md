# Requirements traceability

`tests/trace.rs` (`make test`) checks that every requirement ID in [requirements.md](requirements.md) is named by a test (`// F-1`), listed below with a manual check, or deferred.

| ID | Requirement | How it is checked |
|---|---|---|
| N-1 | Self-contained binary | `make build && ldd target/release/<name>` lists only libc/libm/ld-linux. |
| Q-1 | TDD and `make check` | PR descriptions list tests, TDD exceptions and the `make check` result. |
| Q-2 | Traceability | `tests/trace.rs` itself (`make test`). |

## Deferred

Requirements planned for a later phase. The trace test accepts them until a test names one; then it fails until the row is removed from this table.

| ID | Planned for | Why not now |
|---|---|---|
