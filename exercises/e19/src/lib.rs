//! 19  Share a unit label
//! Take ownership of a `String` and return two `Rc<String>` handles to the same stored label. The two handles must share one allocation even when the label is empty. Dropping either handle must leave the other usable. A label such as `µA` must keep its exact spelling. Use only the standard library.
//! Replace the unfinished code. Keep the tests below.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

use std::rc::Rc;

pub fn displays(label: String) -> (Rc<String>, Rc<String>) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_allocation() {
        let (a, b) = displays(String::from("mV"));
        assert!(Rc::ptr_eq(&a, &b));
    }

    #[test]
    fn two_owners() {
        let (a, _b) = displays(String::new());
        assert_eq!(Rc::strong_count(&a), 2);
    }

    #[test]
    fn second_survives() {
        let (a, b) = displays(String::from("µA"));
        drop(a);
        assert_eq!(b.as_str(), "µA");
        assert_eq!(Rc::strong_count(&b), 1);
    }
}
