use crate::lifo::LIFO;

pub struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
}

// this is a LIFO stack.
impl<T> LIFO<T> for LinkedList<T> {
    fn new() -> Self {
        LinkedList { head: None }
    }

    // push a value onto the front of the list
    fn push_front(&mut self, value: T) {
        let new_node = Box::new(Node {
            value,
            next: self.head.take(),
        });

        self.head = Some(new_node);
    }

    // pop a value off the front of the list
    fn pop_front(&mut self) -> Option<T> {
        match self.head.take() {
            None => None,
            Some(mut old_head) => {
                self.head = old_head.next.take();
                Some(old_head.value)
            }
        }
    }
}
