#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> List<T> {
        List { head: None }
    }

    pub fn push(&mut self, value: T) {
        let new_node = Node {
            value,
            next: self.head.take().map(Box::new),
        };
        self.head = Some(new_node);
    }

    pub fn pop(&mut self) {
        if let Some(head) = self.head.take() {
            self.head = head.next.map(|boxed| *boxed);
        }
    }

    pub fn len(&self) -> usize {
        let mut count = 0;
        let mut current = self.head.as_ref();

        while let Some(node) = current {
            count += 1;
            current = node.next.as_deref();
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_list() {
        let list: List<i32> = List::new();
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_push_and_len() {
        let mut list = List::new();
        list.push(1);
        assert_eq!(list.len(), 1);

        list.push(2);
        assert_eq!(list.len(), 2);

        list.push(3);
        assert_eq!(list.len(), 3);
    }

    #[test]
    fn test_pop() {
        let mut list = List::new();
        list.push(1);
        list.push(2);
        list.push(3);
        assert_eq!(list.len(), 3);

        list.pop();
        assert_eq!(list.len(), 2);

        list.pop();
        assert_eq!(list.len(), 1);

        list.pop();
        assert_eq!(list.len(), 0);

        // Pop from empty list should not panic
        list.pop();
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_string_list() {
        let mut list = List::new();
        list.push("String Test 1");
        assert_eq!(list.len(), 1);

        list.push("String Test 2");
        assert_eq!(list.len(), 2);

        list.push("String Test 3");
        assert_eq!(list.len(), 3);

        list.pop();
        assert_eq!(list.len(), 2);
    }
}
