fn first_code(samples: &[u16]) -> Option<u16> {
    samples.first().copied()
}

fn main() {
    let mut log = Vec::with_capacity(4);
    println!("initial length = {}", log.len());

    for code in [512, 514, 511, 999] {
        log.push(code);
    }

    let removed = log.pop();
    println!("removed = {removed:?}");
    println!("first = {:?}", first_code(&log));
    println!("kept = {log:?}");
}
