use super::CacheService;
use crate::handler::error::AppError;
use async_trait::async_trait;
use std::collections::BTreeMap;
use std::sync::Mutex;

pub struct InMemoryCache {
    counters: Mutex<BTreeMap<String, i64>>,
}

impl InMemoryCache {
    pub fn new() -> Self {
        Self {
            counters: Mutex::new(BTreeMap::new()),
        }
    }
}

#[async_trait]
impl CacheService for InMemoryCache {
    async fn increment(&self, key: &str) -> Result<i64, AppError> {
        let mut counters = self.counters.lock().unwrap();
        let val = counters.entry(key.to_string()).or_insert(0);
        *val += 1;
        Ok(*val)
    }

    async fn expire(&self, _key: &str, _ttl: u64) -> Result<(), AppError> {
        Ok(())
    }
}
