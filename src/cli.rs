//! The imperative shell: run the core's decision against real writers.

use std::io::Write;

use crate::core::{self, Stream};

/// Execute one command line (without the program name). Results go to `out`, failures to
/// `err` as `{"error": "..."}`. Returns the process exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let reply = core::respond(&core::parse(args), env!("CARGO_PKG_VERSION"));
    let written = match reply.stream {
        Stream::Out => writeln!(out, "{}", reply.line),
        Stream::Err => writeln!(err, "{}", reply.line),
    };
    if written.is_err() {
        // Reporting the failure can fail too (both pipes closed); the exit code still says so.
        let _ = writeln!(err, "{}", core::failure("output failed"));
        return 1;
    }
    reply.code
}
