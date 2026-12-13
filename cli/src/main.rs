use std::process::ExitCode;
use atto_help::{lookup, parse, render, REGISTRY};

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let entries = match parse(REGISTRY) {
        Ok(entries) => entries,
        Err(message) => { eprintln!("atto-help: {message}"); return ExitCode::from(2); }
    };
    match args.as_slice() {
        [] => {
            for entry in &entries { print!("{}", render(entry)); }
        }
        [arg] if arg == "--help" || arg == "-h" => {
            println!("Usage: atto-help [COMMAND]\nLists source-observed, extension and proposed commands; not a release inventory.");
        }
        [arg] if arg == "--version" || arg == "-V" => {
            println!("atto-help {}", env!("CARGO_PKG_VERSION"));
        }
        [arg] => match arg.to_str().and_then(|name| lookup(&entries, name)) {
            Some(entry) => print!("{}", render(&entry)),
            None => { eprintln!("atto-help: unknown command"); return ExitCode::from(2); }
        },
        _ => { eprintln!("atto-help: expected at most one command"); return ExitCode::from(2); }
    }
    ExitCode::SUCCESS
}
