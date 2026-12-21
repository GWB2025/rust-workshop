mod drive {
    fn steps_per_mm() -> u32 {
        80
    }

    pub fn steps(mm: u16) -> u32 {
        u32::from(mm) * steps_per_mm()
    }
}

use crate::drive::steps;

fn main() {
    let distance = 12;
    println!("{distance} mm takes {} steps", steps(distance));
}
