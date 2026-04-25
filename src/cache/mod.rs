pub mod in_memory;
pub mod in_redis;

use crate::handler::error::AppError;
use async_trait::async_trait;

#[async_trait]
pub trait CacheService: Send + Sync {
    async fn increment(&self, key: &str) -> Result<i64, AppError>;
    async fn expire(&self, key: &str, ttl_seconds: u64) -> Result<(), AppError>;
}
