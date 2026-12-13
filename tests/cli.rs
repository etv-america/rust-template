//! The shell end to end, in-process: arguments in, bytes out, exit code back.

use std::io::{self, Write};

use rust_template::cli::run;

fn call(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

// F-1: greet prints exactly one line of JSON on stdout, nothing on stderr.
#[test]
fn greet_prints_one_json_line() {
    let (code, out, err) = call(&["greet", "Ada"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out, "{\"greeting\":\"Hello, Ada\"}\n");
}

// F-2: usage errors are JSON on stderr, exit 1, nothing on stdout.
#[test]
fn usage_error_is_json_on_stderr() {
    let (code, out, err) = call(&["greet"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, "{\"error\":\"usage: greet NAME | --version\"}\n");
}

// F-3: --version prints the crate version.
#[test]
fn version_prints_the_crate_version() {
    assert_eq!(
        call(&["--version"]),
        (0, format!("{}\n", env!("CARGO_PKG_VERSION")), String::new())
    );
}

/// Fails every write, like a closed pipe.
struct ClosedPipe;

impl Write for ClosedPipe {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// F-2: a failed write of the result is a failure (exit 1, JSON on stderr), not a silent success.
#[test]
fn write_failure_exits_one() {
    let mut err = Vec::new();
    let code = run(&["greet".to_owned(), "Ada".to_owned()], &mut ClosedPipe, &mut err);
    assert_eq!(code, 1);
    assert_eq!(String::from_utf8(err).unwrap(), "{\"error\":\"output failed\"}\n");
}
