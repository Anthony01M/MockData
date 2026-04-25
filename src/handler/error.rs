use axum::{http::StatusCode, response::IntoResponse, Json};
use std::fmt::{self, Display, Formatter};

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    RateLimitExceeded,
    Serialization(String),
    Cache(String),
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            AppError::BadRequest(s) => write!(f, "Bad Request: {}", s),
            AppError::RateLimitExceeded => write!(f, "Rate Limit Exceeded (10,000 rows/day)"),
            AppError::Serialization(s) => write!(f, "Serialization Error: {}", s),
            AppError::Cache(s) => write!(f, "Cache Error: {}", s),
        }
    }
}

impl std::error::Error for AppError {}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::RateLimitExceeded => StatusCode::TOO_MANY_REQUESTS,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let body = serde_json::json!({"error": self.to_string()});
        (status, Json(body)).into_response()
    }
}
