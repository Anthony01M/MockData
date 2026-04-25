use crate::handler::error::AppError;
use crate::model::{AppState, GenerateRequest};
use crate::service::{generator, rate_limiter::RateLimiterService};
use axum::{
    extract::{ConnectInfo, Json, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
};
use std::net::SocketAddr;
use std::sync::Arc;

#[axum::debug_handler]
pub async fn generate_data(
    State(state): State<Arc<AppState>>,
    ConnectInfo(conn): ConnectInfo<SocketAddr>,
    req_headers: HeaderMap,
    body_opt: Option<Json<GenerateRequest>>,
) -> Result<impl IntoResponse, AppError> {
    let mut ip = conn.ip().to_string();
    if ip == "127.0.0.1" || ip == "::1" {
        ip = req_headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim().to_string())
            .or_else(|| {
                req_headers
                    .get("x-real-ip")
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string())
            })
            .unwrap_or(ip);
    }

    let preferred_locale = crate::service::language::preferred_locale_from_headers(&req_headers)
        .unwrap_or_else(|| "en".to_string());

    let Json(body) = match body_opt {
        Some(b) => b,
        None => {
            let mut headers = HeaderMap::new();
            headers.insert(
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            let body_json = crate::service::language::localize_app_error(
                &AppError::BadRequest("Request JSON body is required".to_string()),
                &preferred_locale,
            );
            return Ok((StatusCode::BAD_REQUEST, headers, body_json.to_string()));
        }
    };

    log::info!(
        "Received /api/v1/generate - ip={} body={}",
        ip,
        serde_json::to_string(&body).unwrap_or_default()
    );

    let rl_result = RateLimiterService::check_limit(
        &*state.cache,
        &ip,
        body.count,
        state.config.max_daily_rows,
    )
    .await?;

    if !rl_result.is_allowed {
        let rl_err = AppError::RateLimitExceeded;
        log::warn!("{} - ip={}", rl_err, ip);

        let mut headers = HeaderMap::new();
        headers.insert(
            "Retry-After",
            HeaderValue::from_str(&rl_result.retry_after_secs.unwrap_or(0).to_string()).unwrap(),
        );
        headers.insert(
            "X-RateLimit-Limit",
            HeaderValue::from_str(&rl_result.limit.to_string()).unwrap(),
        );
        headers.insert(
            "X-RateLimit-Remaining",
            HeaderValue::from_str(&rl_result.remaining.to_string()).unwrap(),
        );
        headers.insert(
            axum::http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        let body_json = crate::service::language::localize_app_error(&rl_err, &preferred_locale);
        return Ok((
            StatusCode::TOO_MANY_REQUESTS,
            headers,
            body_json.to_string(),
        ));
    }

    let records = generator::generate_records(&body)?;
    let (result_str, content_type) = generator::format_output(&records, &body.format)?;

    let mut headers = HeaderMap::new();
    headers.insert(
        "X-RateLimit-Limit",
        HeaderValue::from_str(&rl_result.limit.to_string()).unwrap(),
    );
    headers.insert(
        "X-RateLimit-Remaining",
        HeaderValue::from_str(&rl_result.remaining.to_string()).unwrap(),
    );
    headers.insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_str(content_type.as_str()).unwrap(),
    );

    Ok((StatusCode::OK, headers, result_str))
}
