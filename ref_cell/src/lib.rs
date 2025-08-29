use std::cell::RefCell;
use std::rc::Rc;

pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    max: usize,
}

impl Tracker {
    pub fn new(max: usize) -> Self {
        Tracker {
            messages: RefCell::new(Vec::new()),
            max,
        }
    }

    pub fn set_value(&self, value: &Rc<i32>) {
        let ref_count = Rc::strong_count(value);

        if ref_count > self.max {
            self.messages
                .borrow_mut()
                .push("Error: You can't go over your quota!".to_string());
        } else {
            // Update the internal value (this is a bit tricky since we need interior mutability)
            // We'll need to use RefCell for the value as well, but let's keep it simple for now
            let percentage = (ref_count * 100) / self.max;

            if percentage > 70 {
                self.messages.borrow_mut().push(format!(
                    "Warning: You have used up over {}% of your quota!",
                    percentage
                ));
            }
        }
    }

    pub fn peek(&self, value: &Rc<i32>) {
        let ref_count = Rc::strong_count(value);
        let percentage = (ref_count * 100) / self.max;

        self.messages.borrow_mut().push(format!(
            "Info: This value would use {}% of your quota",
            percentage
        ));
    }
}
