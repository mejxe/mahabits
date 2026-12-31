use axum::Router;
use mahabits::{
    AppState,
    api::routes::{goal_create_router, user_router},
    docs_rotuer,
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let state = AppState::try_create().await.expect("Masakra");
    state.db.migrate().await.unwrap();

    let api = Router::new()
        .nest("/users", user_router())
        .nest("/goals", goal_create_router());

    let app = Router::new()
        .nest("/api", api)
        .nest("/docs", docs_rotuer())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
