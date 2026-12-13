//! rust-template: a functional core ([`core`]: pure, no I/O) and a thin imperative shell
//! ([`cli::run`]: parses nothing itself, writes what the core decided).

pub mod cli;
pub mod core;
