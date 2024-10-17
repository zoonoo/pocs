// LIFO is an abstraction of 'stack'
pub trait LIFO<T> {
    fn new() -> Self;
    fn push_front(&mut self, value: T);
    fn pop_front(&mut self) -> Option<T>;
}
