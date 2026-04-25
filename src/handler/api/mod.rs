pub mod v1;

use crate::model::AppState;
use axum::Router;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::<Arc<AppState>>::new().nest("/api", v1::router())
}
