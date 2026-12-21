use std::{env, fs, io};

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let path = args.next();
    if args.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected at most one path",
        ));
    }
    let text = match path {
        Some(p) => fs::read_to_string(p)?,
        None => String::from("512\n\n 514 \n511\n"),
    };

    let count = text.lines().filter(|s| !s.trim().is_empty()).count();
    println!("non-blank lines = {count}");
    Ok(())
}
