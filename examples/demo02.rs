fn main() {
    let mut reading: u16 = 2_499;
    reading += 2;

    let whole = reading / 1_000;
    let remainder = reading % 1_000;
    println!("{whole} V and {remainder} mV");

    let reading = f64::from(reading);
    let volts = reading / 1_000.0;
    println!("{volts:.3} V");
}
