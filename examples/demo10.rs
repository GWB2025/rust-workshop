enum Meter {
    Disconnected,
    OverRange,
    Millivolts(i32),
}
fn value(state: Meter) -> Option<i32> {
    match state {
        Meter::Millivolts(mv) => Some(mv),
        Meter::Disconnected | Meter::OverRange => None,
    }
}
fn main() {
    let states = [
        Meter::Disconnected, Meter::Millivolts(0),
        Meter::OverRange, Meter::Millivolts(-3),
    ];
    for state in states {
        if let Some(mv) = value(state) {
            println!("{mv} mV");
        }
    }
}
