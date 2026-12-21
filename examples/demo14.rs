use std::collections::HashMap;

fn main() {
    let pulses = [(3_u8, 4_u16), (1, 6), (3, 5), (2, 0)];
    let mut totals: HashMap<u8, u32> = HashMap::new();

    for (channel, ms) in pulses {
        let total = totals.entry(channel).or_insert(0);
        *total += u32::from(ms);
    }

    for id in 1..=4 {
        match totals.get(&id) {
            Some(ms) => println!("channel {id} = {ms} ms"),
            None => println!("channel {id} absent"),
        }
    }
}
