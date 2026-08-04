use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use selectors::selector::{selector_for, to_hex};

fn main() {
    std::process::exit(run(env::args().skip(1).collect()));
}

fn run(args: Vec<String>) -> i32 {
    let Some(command) = args.first() else {
        print_usage();
        return 2;
    };
    match command.as_str() {
        "selector" => {
            if args.len() != 2 {
                eprintln!("selector needs exactly one signature");
                return 2;
            }
            match selector_for(&args[1]) {
                Ok(selector) => {
                    println!("0x{}  {}", to_hex(&selector), args[1]);
                    0
                }
                Err(error) => {
                    eprintln!("{error}");
                    2
                }
            }
        }
        "batch" => run_batch(&args[1..]),
        "-h" | "--help" => {
            print_usage();
            0
        }
        other => {
            eprintln!("unknown command: {other}");
            print_usage();
            2
        }
    }
}

fn run_batch(args: &[String]) -> i32 {
    let mut file_path: Option<&str> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--file" => {
                index += 1;
                if index >= args.len() {
                    eprintln!("--file needs a path");
                    return 2;
                }
                file_path = Some(&args[index]);
            }
            other => {
                eprintln!("unknown option: {other}");
                return 2;
            }
        }
        index += 1;
    }

    match file_path {
        Some(path) => match File::open(path) {
            Ok(file) => process_lines(BufReader::new(file)),
            Err(error) => {
                eprintln!("cannot open {path}: {error}");
                2
            }
        },
        None => {
            let stdin = io::stdin();
            process_lines(BufReader::new(stdin.lock()))
        }
    }
}

fn process_lines<R: BufRead>(reader: R) -> i32 {
    let mut failures = 0;
    for (line_number, line) in reader.lines().enumerate() {
        match line {
            Ok(line) => {
                let signature = line.trim();
                if signature.is_empty() || signature.starts_with('#') {
                    continue;
                }
                match selector_for(signature) {
                    Ok(selector) => println!("0x{}  {}", to_hex(&selector), signature),
                    Err(error) => {
                        eprintln!("line {}: {error}", line_number + 1);
                        failures += 1;
                    }
                }
            }
            Err(error) => {
                eprintln!("read error: {error}");
                return 2;
            }
        }
    }
    if failures > 0 { 1 } else { 0 }
}

fn print_usage() {
    let name = env!("CARGO_PKG_NAME");
    eprintln!("Usage:");
    eprintln!("  {name} selector <signature>");
    eprintln!("  {name} batch [--file <path>]");
    eprintln!();
    eprintln!("Batch mode reads newline-delimited signatures from stdin unless --file is set.");
}
