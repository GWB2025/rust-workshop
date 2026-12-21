fn tick(count: &mut u16) {
    *count += 1;
}

fn main() {
    let mut pulses = 41_u16;
    let display = &pulses;
    let log = &pulses;
    println!("Display {display}, log {log}");
    tick(&mut pulses);
    println!("After tick {pulses}");
}
