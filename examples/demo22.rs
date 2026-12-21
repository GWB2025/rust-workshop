macro_rules! trace {
    ($($value:expr),* $(,)?) => {
        $(
            println!("{} = {}", stringify!($value), $value);
        )*
    };
}

fn main() {
    let pitch = 16;
    trace!(pitch, 3 * pitch, 15 * pitch,);
}
