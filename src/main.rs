use std::env;
use std::process::ExitCode;

use weifmt::{format_with_decimals, parse_wei, DECIMALS};

const USAGE: &str = "\
weifmt - format wei amounts as decimal ether strings

USAGE:
    weifmt [OPTIONS] <WEI>...

OPTIONS:
    -d, --decimals <N>   fractional digits to show (0-18, default 18)
    -h, --help           print this help
    -V, --version        print the version

EXAMPLES:
    weifmt 1234500000000000000
    weifmt --decimals 6 1000000000000000
";

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn run<I: Iterator<Item = String>>(mut args: I) -> Result<(), u8> {
    let mut decimals = DECIMALS;
    let mut values: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("weifmt {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-d" | "--decimals" => {
                let raw = match args.next() {
                    Some(value) => value,
                    None => {
                        eprintln!("error: --decimals expects a value");
                        return Err(2);
                    }
                };
                decimals = parse_decimals(&raw)?;
            }
            other if other.starts_with("--decimals=") => {
                let raw = &other["--decimals=".len()..];
                decimals = parse_decimals(raw)?;
            }
            other if other.starts_with('-') && other != "-" => {
                eprintln!("error: unknown option {other:?}");
                return Err(2);
            }
            _ => values.push(arg.clone()),
        }
    }

    if values.is_empty() {
        eprint!("{USAGE}");
        return Err(2);
    }

    let mut failed = false;
    for value in values {
        match parse_wei(&value) {
            Ok(wei) => println!("{}", format_with_decimals(wei, decimals)),
            Err(err) => {
                eprintln!("error: {value:?}: {err}");
                failed = true;
            }
        }
    }

    if failed {
        Err(1)
    } else {
        Ok(())
    }
}

fn parse_decimals(raw: &str) -> Result<u32, u8> {
    let value: u32 = raw.parse().map_err(|_| {
        eprintln!("error: invalid decimal count {raw:?}");
        2u8
    })?;
    if value > DECIMALS {
        eprintln!("error: --decimals must be between 0 and {DECIMALS}");
        return Err(2);
    }
    Ok(value)
}
