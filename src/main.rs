use axum::{
    Router,
    extract::{Path, Query},
    routing::get,
};
use mahabits::{AppState, api::routes::goal_router};
use serde::Deserialize;

#[tokio::main]
async fn main() {
    let state = AppState::try_create().await.expect("Masakra");
    let app = Router::new().nest("/users", goal_router().with_state(state));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
