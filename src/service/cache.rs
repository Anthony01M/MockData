use crate::cache::{in_memory::InMemoryCache, in_redis::InRedisCache, CacheService};
use crate::handler::error::AppError;
use std::sync::Arc;

pub type DynCache = Arc<dyn CacheService>;

pub fn init_cache(redis_url: &str) -> Result<DynCache, AppError> {
    if !redis_url.is_empty() {
        log::info!("Redis URL provided, using Redis cache");
        let cache = InRedisCache::new(redis_url)?;
        Ok(Arc::new(cache))
    } else {
        log::info!("No Redis URL provided, using in-memory cache (not recommended for production)");
        Ok(Arc::new(InMemoryCache::new()))
    }
}
