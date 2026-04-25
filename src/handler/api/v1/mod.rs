mod route;

use crate::model::AppState;
use axum::Router;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::<Arc<AppState>>::new().nest("/v1", route::router())
}
