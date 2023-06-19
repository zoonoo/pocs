mod foldable;
mod functor;
mod monoid;
mod monoid_analytics;

use crate::monoid::Monoid;

trait Analyze<Transaction, Balance, Money> {
    fn max_debit_on_day(txns: &[Transaction]) -> Money;
    fn sum_balances(bs: &[Balance]) -> Money;
}

struct Analytics {}

#[derive(Debug)]
struct Transaction {
    amount: i32,
}

#[derive(PartialEq, Debug)]
enum Currency {
    USD,
    EUR,
    GBP,
}

#[derive(Debug)]
struct Balance {}

#[derive(PartialEq, Debug)]
struct Money {
    currency: Option<Currency>,
    amount: i32,
}

impl Monoid<Money> for Money {
    fn identity(&self) -> Money {
        Money {
            amount: 0,
            currency: None,
        }
    }
    fn op(&self, t1: Money, t2: Money) -> Money {
        Money {
            amount: t1.amount + t2.amount,
            currency: None,
        }
    }
}

impl Analyze<Transaction, Balance, Money> for Analytics {
    fn max_debit_on_day(txns: &[Transaction]) -> Money {
        let res = txns
            .iter()
            .filter(|x| true)
            .fold(0, |max, i| if max > i.amount { max } else { i.amount });

        return Money {
            amount: res,
            currency: None,
        };
    }

    fn sum_balances(bs: &[Balance]) -> Money {
        let res = bs.iter().fold(0, |sum, i| sum + 1);
        return Money {
            amount: res,
            currency: None,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_debit() {
        assert_eq!(
            Analytics::max_debit_on_day(&[
                Transaction { amount: 5 },
                Transaction { amount: -10 },
                Transaction { amount: 3 },
                Transaction { amount: -6 },
                Transaction { amount: 2 },
            ]),
            Money {
                amount: 5,
                currency: None
            }
        )
    }
}
