fn main() {
    let mut v = vec![7, 8];
    let first = &v[0];
    v.push(9);
    println!("{first}");
}
