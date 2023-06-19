use crate::monoid::Monoid;

trait Foldable<A, B> {
    fn fold_left<F>(&self, init: B, f: F) -> B
    where
        F: Fn(B, &A) -> B;

    fn fold_map<M, F>(&self, m: M, f: F) -> B
    where
        M: Monoid<B>,
        F: Fn(&A) -> B,
    {
        self.fold_left(m.identity(), |acc, x| m.op(acc, f(x)))
    }
}

#[cfg(test)]
mod tests {
    use crate::monoid::SumMonoid;

    use super::*;

    #[test]
    fn sum_monoid() {
        pub struct List<T> {
            head: Option<Box<Node<T>>>,
        }

        pub struct Node<T> {
            elem: T,
            next: Option<Box<Node<T>>>,
        }

        impl<T: Copy> List<T> {
            pub fn new(items: Vec<T>) -> Self {
                let mut head = None;
                for item in items.into_iter().rev() {
                    head = Some(Box::new(Node {
                        elem: item,
                        next: head,
                    }));
                }
                List { head }
            }
        }

        impl<T: Copy, B> Foldable<T, B> for List<T> {
            fn fold_left<F>(&self, init: B, f: F) -> B
            where
                F: Fn(B, &T) -> B,
            {
                let mut acc = init;
                let mut current = &self.head;
                while let Some(node) = current {
                    acc = f(acc, &node.elem);
                    current = &node.next;
                }
                acc
            }

            fn fold_map<M, F>(&self, m: M, f: F) -> B
            where
                M: Monoid<B>,
                F: Fn(&T) -> B,
            {
                let mut acc = m.identity();
                let mut current = &self.head;
                while let Some(node) = current {
                    acc = m.op(acc, f(&node.elem));
                    current = &node.next;
                }
                acc
            }
        }

        let list = List::new(vec![1, 2, 3, 4, 5]);
        let sum = list.fold_left(0, |acc, &x| acc + x);
        let sum_of_squares = list.fold_map(SumMonoid, |&x| x * x);

        assert_eq!(sum, 15);
        assert_eq!(sum_of_squares, 55);
    }
}
