fn main() {
    let measured: i32 = 2_498;
    let error = measured - 2_500;

    let band = match error {
        0 => "exact",
        -2..=2 => "close",
        _ => "outside",
    };
    let action = if error < 0 {
        "raise"
    } else if error > 0 {
        "lower"
    } else {
        "hold"
    };

    println!("{error} mV, {band}, {action}");
}
