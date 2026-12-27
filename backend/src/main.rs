use axum::{
    Router,
    extract::{Path, Query},
};
use mahabits::{
    AppState,
    api::routes::{goal_create_router, goal_use_router},
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let state = AppState::try_create().await.expect("Masakra");
    state.db.migrate().await.unwrap();

    let app = Router::new()
        .nest("/users", goal_use_router())
        .nest("/goals", goal_create_router())
        .with_state(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
