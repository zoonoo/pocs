pub trait RateLimiter {
    fn grant_access(&mut self, user_id: &'static str) -> Result<bool, &str>;
}
