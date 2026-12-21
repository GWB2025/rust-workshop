fn main() {
    let label;
    {
        let name = String::from("pen");
        label = name;
    }
    println!("{label}");
}
