use std::num::ParseIntError;

fn change(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let before = a.trim().parse::<u16>()?;
    let after = b.trim().parse::<u16>()?;
    Ok(i32::from(after) - i32::from(before))
}

fn main() {
    for end in [" 115 ", "OFF", "0"] {
        match change("120", end) {
            Ok(delta) => println!("change = {delta}"),
            Err(e) => println!("bad reading = {e}"),
        }
    }
}
