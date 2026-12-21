fn main() {
    let channel = 7;
    let volts = 2.376;

    // Keep a label for the log.
    let record = format!("CH{channel} = {volts:.3} V");

    println!("Display {volts:.2} V");
    println!("{record}");
}
