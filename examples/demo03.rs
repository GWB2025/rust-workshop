#[test]
fn adds_two_edges() {
    assert_eq!(outer_mm(84, 5), 94);
}

fn outer_mm(width: u16, edge: u16) -> u32 {
    let margins = 2 * u32::from(edge);
    u32::from(width) + margins
}

fn main() {
    let width = outer_mm(84, 5);
    let height = outer_mm(92, 5);
    println!("{width} by {height} mm");
}
