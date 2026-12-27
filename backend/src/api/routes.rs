use axum::{
    Router,
    routing::{get, post},
};

use crate::AppState;

use super::handlers::{
    req_get_goal_contribution_handler, req_get_goal_contributions, req_get_goal_summary,
    req_get_goal_summary_verbose, req_get_user_summary, req_goal_create_handler,
    req_post_goal_contribution_handler, req_user_create_handler,
};

pub fn user_router() -> Router<AppState> {
    let router = Router::new()
        .route(
            "/{username}/{goal}",
            get(req_get_goal_summary).post(req_post_goal_contribution_handler),
        )
        .route("/", post(req_user_create_handler))
        .route("/{username}", get(req_get_user_summary))
        .route(
            "/{username}/{goal}/verbose",
            get(req_get_goal_summary_verbose),
        )
        .route("/{username}/{goal}/all", get(req_get_goal_contributions))
        .route(
            "/{username}/{goal}/{date}",
            get(req_get_goal_contribution_handler),
        );
    router
}

pub fn goal_create_router() -> Router<AppState> {
    let router = Router::new().route("/{username}", post(req_goal_create_handler));
    router
}
