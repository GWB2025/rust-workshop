use std::fmt::{self, Display};

struct Mm(u16);

impl Display for Mm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} mm", self.0)
    }
}

fn report<T: Display>(name: &str, value: &T) {
    println!("{name} = {value}");
}

fn main() {
    report("Width", &Mm(84));
    report("Passes", &3);
}
