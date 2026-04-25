mod cache;
mod handler;
mod model;
mod service;

use env_logger::Env;
use handler::api;
use log::info;
use service::cache::init_cache;
use std::net::SocketAddr;
use std::sync::Arc;

use crate::handler::cors;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    let _ = dotenvy::dotenv();
    let config = handler::config::Config::from_env();
    let cache = init_cache(&config.redis_url).expect("Failed to initialize cache");

    let app_state = Arc::new(model::AppState { cache, config });

    info!("Starting server on 0.0.0.0:{}", app_state.config.port);

    let app = api::router()
        .route_layer(cors::layer())
        .with_state(app_state.clone());

    let addr = SocketAddr::from(([0, 0, 0, 0], app_state.config.port));

    let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::Other, format!("Failed to bind: {}", e))
    })?;

    let make_svc = app.into_make_service_with_connect_info::<SocketAddr>();

    axum::serve(listener, make_svc)
        .await
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, format!("Server error: {}", e)))
}
