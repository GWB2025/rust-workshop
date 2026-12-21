fn main() {
    let codes = [3_u16, 12, 7, 10];
    let floor = 10;
    let mv_per_code = 2_u32;

    let millivolts: Vec<u32> = codes
        .iter()
        .copied()
        .filter(|&code| code >= floor)
        .map(|code| u32::from(code) * mv_per_code)
        .collect();

    println!("input = {codes:?}");
    println!("mV = {millivolts:?}");
}
