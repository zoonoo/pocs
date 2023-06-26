pub struct Bucket {
    pub map: HashMap<String, VecDeque<Instant>>,
}

trait BucketInit {
    fn new() -> Self;
    fn register_user(&mut self, user_id: String);
}
