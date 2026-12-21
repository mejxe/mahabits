use axum::{
    Router,
    routing::{get, post},
};

use crate::AppState;

use super::handlers::{
    req_get_goal_summary, req_goal_create_handler, req_post_goal_contribution_handler,
    req_user_create_handler,
};

pub fn goal_use_router() -> Router<AppState> {
    let router = Router::new()
        .route(
            "/{username}/{goal}",
            get(req_get_goal_summary).post(req_post_goal_contribution_handler),
        )
        .route("/create", post(req_user_create_handler));
    router
}

pub fn goal_create_router() -> Router<AppState> {
    let router = Router::new().route("/create/{username}", post(req_goal_create_handler));
    router
}
