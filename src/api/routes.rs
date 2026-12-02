use axum::{
    Router,
    routing::{get, post},
};

use super::handlers::{get_goal_summary, post_goal_contribution};

pub fn goal_router() -> Router {
    let router = Router::new().route(
        "/{username}/{goal}",
        get(get_goal_summary).post(post_goal_contribution),
    );
    router
}
