use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

fn process(input: &Path, output: &Path) -> Result<(), String> {
    let source = fs::read_to_string(input)
        .map_err(|e| format!("cannot read {}: {e}", input.display()))?;
    let drawing = plot_mm::parse(&source)
        .map_err(|e| format!("{}: {e}", input.display()))?;
    let image = drawing.svg();
    let total = drawing.travel();

    // Ask the operating system to create a new file only if the name is free.
    let mut file = File::create_new(output)
        .map_err(|e| format!("cannot create {}: {e}", output.display()))?;
    file.write_all(image.as_bytes())
        .map_err(|e| format!("incomplete file {}: {e}", output.display()))?;

    println!(
        "Paths: {} | Pen down: {:.2} mm | Pen up: {:.2} mm",
        drawing.count(), total.down, total.up
    );
    Ok(())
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
