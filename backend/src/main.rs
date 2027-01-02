use std::net::SocketAddr;

use axum::{Router, http::StatusCode};
use mahabits::{
    AppState,
    api::routes::{api_rate_limit, goal_create_router, user_router},
    docs_rotuer,
    frontend::frontend_handler,
};
use tower_governor::GovernorLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let addr = std::env::var("MAHABITS_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".to_string());

    let state = AppState::try_create().await.expect("Masakra");

    state.db.migrate().await.unwrap();
    #[cfg(debug_assertions)]
    state.db.seed().await.unwrap();

    let api = Router::new()
        .nest("/users", user_router())
        .nest("/goals", goal_create_router())
        .fallback(|| async { StatusCode::NOT_FOUND });

    let api_limit = api_rate_limit();
    let app = Router::new()
        .nest("/api", api)
        .nest("/docs", docs_rotuer())
        .layer(GovernorLayer::new(api_limit))
        .with_state(state)
        .fallback(frontend_handler);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
