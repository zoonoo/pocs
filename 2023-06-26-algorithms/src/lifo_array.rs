use std::array;

use crate::lifo::LIFO;

pub struct LIFOArray<T> {
    stack: Box<[T]>,
}

impl<T: Copy> LIFO<T> for LIFOArray<T> {
    fn new() -> Self {
        LIFOArray {
            stack: [].into_iter().collect::<Vec<T>>().into_boxed_slice(),
        }
    }

    fn push_front(&mut self, value: T) {
        // vec![1, 2, 3, 4, 5].into_boxed_slice()
    }

    fn pop_front(&mut self) -> Option<T> {
        Some(self.stack[0])
    }
}

#[cfg(test)]
mod tests {
    use crate::lifo::LIFO;
    use crate::lifo_array::LIFOArray;

    #[test]
    fn test_lifo_array() {
        let mut lifo = LIFOArray::new();
        lifo.push_front(1);
        lifo.push_front(2);
        lifo.push_front(3);
        assert_eq!(lifo.pop_front(), Some(3));
        assert_eq!(lifo.pop_front(), Some(2));
        assert_eq!(lifo.pop_front(), Some(1));
        assert_eq!(lifo.pop_front(), None);
    }
}
