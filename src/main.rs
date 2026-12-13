//! Command rust-template: greets by name, as one line of JSON.

use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    ExitCode::from(rust_template::cli::run(
        &args,
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
    ))
}
