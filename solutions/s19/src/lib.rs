//! 19  Share a unit label

use std::rc::Rc;

pub fn displays(label: String) -> (Rc<String>, Rc<String>) {
    let first = Rc::new(label);
    let second = Rc::clone(&first);
    (first, second)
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
