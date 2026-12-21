use std::rc::Rc;

fn main() {
    let original = Box::new([10, 20, 30]);
    let moved = original;
    println!("Box entry {}", moved[1]);

    let display = Rc::new([10, 20, 30]);
    {
        let logger = Rc::clone(&display);
        println!("Logged {}", logger[1]);
        println!("Owners {}", Rc::strong_count(&display));
    }
    println!("Remaining {}", Rc::strong_count(&display));
}
