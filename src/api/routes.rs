use axum::{
    Router,
    routing::{get, post},
};

use crate::AppState;

use super::handlers::{req_get_goal_summary, req_post_goal_contribution_handler};

pub fn goal_router() -> Router<AppState> {
    let router = Router::new().route(
        "/{username}/{goal}",
        get(req_get_goal_summary).post(req_post_goal_contribution_handler),
    );
    router
}
