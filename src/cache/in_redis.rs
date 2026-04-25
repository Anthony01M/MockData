use super::CacheService;
use crate::handler::error::AppError;
use async_trait::async_trait;
use redis;

pub struct InRedisCache {
    client: redis::Client,
}

impl InRedisCache {
    pub fn new(url: &str) -> Result<Self, AppError> {
        let client = redis::Client::open(url).map_err(|e| AppError::Cache(e.to_string()))?;
        Ok(Self { client })
    }
}

#[async_trait]
impl CacheService for InRedisCache {
    async fn increment(&self, key: &str) -> Result<i64, AppError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        redis::cmd("INCR")
            .arg(key)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Cache(e.to_string()))
    }

    async fn expire(&self, key: &str, ttl: u64) -> Result<(), AppError> {
        let mut conn = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|e| AppError::Cache(e.to_string()))?;
        redis::cmd("EXPIRE")
            .arg(key)
            .arg(ttl)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Cache(e.to_string()))
    }
}
