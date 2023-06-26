#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    #[test]
    fn test_deque() {
        let mut q = VecDeque::<&str>::new();
        assert_eq!(q.len(), 0);

        q.push_front("a");
        assert_eq!(q[0], "a");

        q.push_back("b");
        q.push_back("c");
        q.push_back("d");
        q.push_front("0");
        println!("{:?}", q);
    }
}
