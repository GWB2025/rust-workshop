fn main() {
    let label;
    {
        let name = String::from("pen");
        label = name.as_str();
    }
    println!("{label}");
}
