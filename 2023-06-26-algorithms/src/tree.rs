pub trait Tree<T> {
    fn new() -> Self;
    fn insert(&mut self, value: T);
    fn remove(&mut self, value: T);
    fn find(&self, value: T) -> Option<T>;
}
