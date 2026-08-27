use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read};
use std::path::PathBuf;

mod codec;
mod stream;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Encode,
    Decode,
}

struct Options {
    command: Command,
    url_safe: bool,
    pad: bool,
    input: Option<PathBuf>,
}

fn help() {
    println!("b64url - URL-safe Base64 codec");
    println!();
    println!("Usage: b64url <encode|decode> [--url-safe] [--no-pad] [FILE]");
    println!();
    println!("Reads stdin when FILE is omitted.");
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let command = match args.first().map(String::as_str) {
        Some("encode") => Command::Encode,
        Some("decode") => Command::Decode,
        Some("-h") | Some("--help") | None => return Err("help".to_string()),
        Some(other) => return Err(format!("unknown command: {other}")),
    };
    let mut url_safe = false;
    let mut pad = true;
    let mut input = None;
    for arg in &args[1..] {
        match arg.as_str() {
            "--url-safe" => url_safe = true,
            "--no-pad" => pad = false,
            "-h" | "--help" => return Err("help".to_string()),
            value if value.starts_with('-') => return Err(format!("unknown flag: {value}")),
            value => {
                if input.is_some() {
                    return Err("only one input file is supported".to_string());
                }
                input = Some(PathBuf::from(value));
            }
        }
    }
    Ok(Options {
        command,
        url_safe,
        pad,
        input,
    })
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let options = match parse_args(&args) {
        Ok(options) => options,
        Err(message) if message == "help" => {
            help();
            return Ok(());
        }
        Err(message) => return Err(io::Error::new(io::ErrorKind::InvalidInput, message).into()),
    };

    let source: Box<dyn Read> = match options.input {
        Some(path) => Box::new(File::open(path)?),
        None => Box::new(io::stdin()),
    };
    let reader = BufReader::new(source);
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());

    match options.command {
        Command::Encode => stream::encode_stream(reader, &mut writer, options.url_safe, options.pad)?,
        Command::Decode => stream::decode_stream(reader, &mut writer, options.url_safe)?,
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("b64url: {err}");
        std::process::exit(1);
    }
}
