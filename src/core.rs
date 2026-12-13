//! The functional core: values in, values out. No I/O, no clock, no environment.

/// What the command line asks for. Closed: every state is matched explicitly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `greet NAME`
    Greet {
        /// The name to greet, as given.
        name: String,
    },
    /// `--version`
    Version,
    /// Anything else.
    Usage,
}

/// Where a reply line goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    /// Results.
    Out,
    /// Failures, as `{"error": "..."}`.
    Err,
}

/// The core's decision: one line for one stream, and the exit code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// Where the line goes.
    pub stream: Stream,
    /// The line, without a newline.
    pub line: String,
    /// The process exit code.
    pub code: u8,
}

/// The usage message, also the error for anything unrecognised.
pub const USAGE: &str = "usage: greet NAME | --version";

/// Read the arguments (without the program name).
#[must_use]
pub fn parse(args: &[String]) -> Command {
    match args {
        [command, name] if command == "greet" => Command::Greet { name: name.clone() },
        [flag] if flag == "--version" => Command::Version,
        _ => Command::Usage,
    }
}

/// Decide the reply to a command.
#[must_use]
pub fn respond(command: &Command, version: &str) -> Reply {
    match command {
        Command::Greet { name } => Reply {
            stream: Stream::Out,
            line: serde_json::json!({ "greeting": format!("Hello, {name}") }).to_string(),
            code: 0,
        },
        Command::Version => Reply {
            stream: Stream::Out,
            line: version.to_owned(),
            code: 0,
        },
        Command::Usage => Reply {
            stream: Stream::Err,
            line: failure(USAGE),
            code: 1,
        },
    }
}

/// The line reporting a failure, as one JSON object.
#[must_use]
pub fn failure(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    fn json(line: &str) -> serde_json::Value {
        serde_json::from_str(line).expect("valid JSON")
    }

    // F-1: `greet NAME` is a greeting; F-3: `--version`; F-2: anything else is a usage error.
    #[test]
    fn parse_recognises_exactly_the_two_commands() {
        assert_eq!(
            parse(&args(&["greet", "Ada"])),
            Command::Greet {
                name: "Ada".to_owned()
            }
        );
        assert_eq!(parse(&args(&["--version"])), Command::Version);
        for other in [
            &[][..],
            &["greet"],
            &["--version", "x"],
            &["hello", "Ada"],
            &["greet", "Ada", "x"],
        ] {
            assert_eq!(parse(&args(other)), Command::Usage, "{other:?}");
        }
    }

    // F-1: the greeting is one JSON object on stdout, exit 0.
    #[test]
    fn greet_replies_with_json_on_stdout() {
        let reply = respond(
            &Command::Greet {
                name: "Ada".to_owned(),
            },
            "1.0.0",
        );
        assert_eq!((reply.stream, reply.code), (Stream::Out, 0));
        assert_eq!(json(&reply.line), serde_json::json!({"greeting": "Hello, Ada"}));
    }

    // F-2: a usage error is {"error": USAGE} on stderr, exit 1.
    #[test]
    fn usage_replies_with_json_error_on_stderr() {
        let reply = respond(&Command::Usage, "1.0.0");
        assert_eq!((reply.stream, reply.code), (Stream::Err, 1));
        assert_eq!(json(&reply.line), serde_json::json!({"error": USAGE}));
    }

    // F-3: --version prints the version it is given, plain.
    #[test]
    fn version_replies_with_the_version() {
        assert_eq!(
            respond(&Command::Version, "1.2.3"),
            Reply {
                stream: Stream::Out,
                line: "1.2.3".to_owned(),
                code: 0
            }
        );
    }

    proptest! {
        // F-1 (property): any name round-trips through the JSON on one line.
        #[test]
        fn greet_any_name_is_one_json_line(name in any::<String>()) {
            let reply = respond(&Command::Greet { name: name.clone() }, "v");
            prop_assert!(!reply.line.contains('\n'));
            let value = json(&reply.line);
            let expected = format!("Hello, {name}");
            prop_assert_eq!(value["greeting"].as_str(), Some(expected.as_str()));
        }

        // F-2 (property): failure lines are one JSON object carrying the message.
        #[test]
        fn failure_is_one_json_line(message in any::<String>()) {
            let line = failure(&message);
            prop_assert!(!line.contains('\n'));
            let value = json(&line);
            prop_assert_eq!(value["error"].as_str(), Some(message.as_str()));
        }
    }
}
