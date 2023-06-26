use crate::rate_limiter::RateLimiter;
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

type Request = (
    // The Request type is a tuple of the ip_address and the timestamp of the request.
    &'static str,
    Instant,
);

pub struct LeakyBucket<'a> {
    // The LeakyBucket struct is a wrapper around a HashMap.
    // The HashMap's key is the ip_address, and the value is a VecDeque of Instant.
    // The VecDeque stores the timestamps of the incoming requests.
    pub map: HashMap<&'a str, VecDeque<Request>>,
}

impl<'a> LeakyBucket<'_> {
    pub fn new() -> LeakyBucket<'a> {
        LeakyBucket {
            map: HashMap::new(),
        }
    }
    // check if the queue is present in the map, if not, register the user
    fn register_user(&mut self, ip_address: &'static str) -> &mut VecDeque<Request> {
        self.map.entry(ip_address).or_insert(VecDeque::new())
    }
}

const BUCKET_SIZE: usize = 5;

impl<'a> RateLimiter for LeakyBucket<'a> {
    // leaky_bucket's grant_access() method uses blocking queue to store the incoming requests.
    fn grant_access(&mut self, ip_address: &'static str) -> Result<bool, &str> {
        let queue = self.register_user(ip_address);

        println!("queue.len() = {}", queue.len());
        if queue.len() >= BUCKET_SIZE {
            return Err("Bucket is full");
        }

        let request: Request = (ip_address, Instant::now());
        println!("   injected : {:?}.", request);
        queue.push_back(request);
        Ok(true)
    }
}
