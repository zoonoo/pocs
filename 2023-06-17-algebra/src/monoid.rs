pub trait Monoid<T> {
    fn identity(&self) -> T;
    fn op(&self, t1: T, t2: T) -> T;
}

pub struct SumMonoid;
pub struct MultiplyMonoid;

impl Monoid<usize> for SumMonoid {
    fn identity(&self) -> usize {
        0
    }
    fn op(&self, t1: usize, t2: usize) -> usize {
        t1 + t2
    }
}

impl Monoid<usize> for MultiplyMonoid {
    fn identity(&self) -> usize {
        1
    }
    fn op(&self, t1: usize, t2: usize) -> usize {
        t1 * t2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_monoid() {
        let n = 5;

        assert_eq!(n, SumMonoid.op(n, SumMonoid.identity()));
    }
    #[test]
    fn multiply_monoid() {
        let n = 5;

        assert_eq!(n, MultiplyMonoid.op(n, MultiplyMonoid.identity()));
    }
    #[test]
    fn test_associativity() {
        let t1 = 2;
        let t2 = 5;
        let t3 = 9;
        let m = MultiplyMonoid;

        assert_eq!(m.op(m.op(t1, t2), t3), m.op(t1, m.op(t2, t3)),);
    }
}
