#[cfg(test)]
mod tests {
    // use std::collections::VecDeque;
    use rate_limiter::leaky_bucket::LeakyBucket;
    use rate_limiter::rate_limiter::RateLimiter;

    const USER_ID: &str = "name";
    #[test]
    fn insert_one() {
        let mut bucket = LeakyBucket::new();

        // let user_id = "name";

        (1..6).for_each(|_| assert!(bucket.grant_access(USER_ID).is_ok()));

        assert!(bucket.grant_access(USER_ID).is_err())
    }
}
