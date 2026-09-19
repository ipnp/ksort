use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use ksort::{parse_lines, render, sort_entries, SortMode};

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ksort: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut numeric = false;
    let mut path: Option<String> = None;
    for arg in args {
        match arg.as_str() {
            "--numeric" | "-n" => numeric = true,
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag {other}"));
            }
            other => {
                if path.replace(other.to_string()).is_some() {
                    return Err("only one input path is supported".to_string());
                }
            }
        }
    }

    let input = match path {
        Some(path) => fs::read_to_string(&path).map_err(|err| format!("{path}: {err}"))?,
        None => {
            let mut buffer = String::new();
            io::stdin()
                .read_to_string(&mut buffer)
                .map_err(|err| err.to_string())?;
            buffer
        }
    };

    let mut entries = parse_lines(&input);
    let mode = if numeric {
        SortMode::Numeric
    } else {
        SortMode::Lexical
    };
    sort_entries(&mut entries, mode);
    if !entries.is_empty() {
        println!("{}", render(&entries));
    }
    Ok(())
}

fn print_help() {
    println!(
        "usage: ksort [FILE] [--numeric]\n\nSort key=value lines by key. Reads stdin when FILE is omitted."
    );
}
