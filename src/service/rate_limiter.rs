use crate::cache::CacheService;
use crate::handler::error::AppError;
use chrono::Utc;

#[derive(Debug, Clone)]
pub struct RateLimitResult {
    pub is_allowed: bool,
    pub limit: usize,
    pub remaining: usize,
    pub retry_after_secs: Option<i64>,
}

pub struct RateLimiterService;

impl RateLimiterService {
    pub async fn check_limit(
        cache: &dyn CacheService,
        ip: &str,
        requested_rows: usize,
        max_daily_rows: usize,
    ) -> Result<RateLimitResult, AppError> {
        let date_key = format!("rl:{}:{}", ip, Utc::now().format("%d-%m-%Y"));

        let current = cache.increment(&date_key).await?;
        if current == 1 {
            cache.expire(&date_key, 86400).await?;
        }

        let used: usize = current as usize;
        let remaining = max_daily_rows.saturating_sub(used);

        if requested_rows > remaining {
            Ok(RateLimitResult {
                is_allowed: false,
                limit: max_daily_rows,
                remaining: 0,
                retry_after_secs: Some(86400),
            })
        } else {
            Ok(RateLimitResult {
                is_allowed: true,
                limit: max_daily_rows,
                remaining: remaining - requested_rows,
                retry_after_secs: None,
            })
        }
    }
}
