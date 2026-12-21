use std::env;
use std::path::Path;
use std::process::ExitCode;

fn process(_input: &Path, _output: &Path) -> Result<(), String> {
    todo!("6. Read, validate, write to a new file and print the totals")
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [input, output] => process(Path::new(input), Path::new(output)),
        _ => Err("usage: plot-mm INPUT.txt NEW.svg".to_owned()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("plot-mm: {message}");
            ExitCode::FAILURE
        }
    }
}
