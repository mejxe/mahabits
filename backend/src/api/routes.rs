use axum::{
    Router,
    routing::{get, post},
};

use crate::AppState;

use super::handlers::{
    req_get_goal_contribution_handler, req_get_goal_contributions, req_get_goal_summary,
    req_get_goal_summary_verbose, req_get_user_summary, req_goal_action_add_handler,
    req_goal_action_remove_handler, req_goal_create_handler, req_post_goal_contribution_handler, req_user_create_handler,
};

pub fn user_router() -> Router<AppState> {
    Router::new()
        .route("/", post(req_user_create_handler))
        .route("/{username}", get(req_get_user_summary))
        .nest("/{username}", goal_router())
}
pub fn goal_router() -> Router<AppState> {
    Router::new()
        .route(
            "/{goal}",
            get(req_get_goal_summary).post(req_post_goal_contribution_handler),
        )
        .route("/{goal}/verbose", get(req_get_goal_summary_verbose))
        .route("/{goal}/all", get(req_get_goal_contributions))
        .route("/{goal}/{date}", get(req_get_goal_contribution_handler))
        .nest("/{goal}/actions", goal_action_router())
}
pub fn goal_action_router() -> Router<AppState> {
    Router::new()
        .route("/add", post(req_goal_action_add_handler))
        .route("/remove", post(req_goal_action_remove_handler))
}

pub fn goal_create_router() -> Router<AppState> {
    let router = Router::new().route("/{username}", post(req_goal_create_handler));
    router
}
