fn main() {
    let batch: [(u8, u16); 3] = [
        (1, 2_498),
        (2, 2_501),
        (3, 2_500),
    ];
    let mut total: u32 = 0;
    let mut above = 0;

    for (channel, mv) in batch {
        total += u32::from(mv);
        if mv > 2_500 {
            above += 1;
            println!("CH{channel} above limit");
        }
    }
    println!("Total {total} mV, above {above}");
}
