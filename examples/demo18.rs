fn shorter<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() <= y.len() { x } else { y }
}

fn main() {
    let long = String::from("Channel A");
    {
        let short = String::from("A");
        let chosen = shorter(&long, &short);
        println!("Legend {chosen}");
    }
    println!("Source {long}");
}
