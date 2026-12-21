fn main() {
    let label = String::from("µA=45");
    let unit = &label[..3];
    let readings = [7, 44, 46, 8];
    let middle = &readings[1..3];
    println!("{} bytes, {} scalars", unit.len(), unit.chars().count());
    println!("{middle:?} {unit}");
}
