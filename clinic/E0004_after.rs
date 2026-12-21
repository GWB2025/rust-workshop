fn main() {
    let reading = Some(5);
    match reading {
        Some(v) => println!("{v}"),
        None => println!("missing"),
    }
}
