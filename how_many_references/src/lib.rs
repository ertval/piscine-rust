use std::rc::Rc;

pub struct Node {
    pub ref_list: Vec<Rc<String>>,
}

impl Node {
    pub fn new(ref_list: Vec<Rc<String>>) -> Self {
        Node { ref_list }
    }

    pub fn add_element(&mut self, element: Rc<String>) {
        self.ref_list.push(element);
    }

    pub fn rm_all_ref(&mut self, element: Rc<String>) {
        // Remove all elements that point to the same allocation as the given element
        self.ref_list.retain(|rc| !Rc::ptr_eq(rc, &element));
    }
}

pub fn how_many_references(ref_list: &Rc<String>) -> usize {
    // Get the strong reference count for the Rc
    Rc::strong_count(ref_list)
}
