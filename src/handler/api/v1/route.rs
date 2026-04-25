use crate::model::AppState;
use axum::routing::post;
use axum::Router;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::<Arc<AppState>>::new().route("/generate", post(crate::handler::generate::generate_data))
}
