use std::time::Duration;

use axum::{
    Router,
    routing::{get, post},
};
use governor::middleware::NoOpMiddleware;
use tower_governor::{
    GovernorLayer,
    governor::{GovernorConfig, GovernorConfigBuilder},
    key_extractor::{PeerIpKeyExtractor, SmartIpKeyExtractor},
};

use crate::AppState;

use super::handlers::{
    req_get_goal_contribution_handler, req_get_goal_contributions, req_get_goal_summary,
    req_get_goal_summary_verbose, req_get_user_summary, req_goal_action_add_handler,
    req_goal_action_remove_handler, req_goal_create_handler, req_post_goal_contribution_handler,
    req_user_create_handler, req_user_delete_handler,
};

fn spawn_limiter_cleanup(config: &GovernorConfig<SmartIpKeyExtractor, NoOpMiddleware>) {
    let limiter = config.limiter().clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(60));
        loop {
            interval.tick().await;
            limiter.retain_recent();
        }
    });
}

pub fn api_rate_limit() -> GovernorConfig<SmartIpKeyExtractor, NoOpMiddleware> {
    let limit = GovernorConfigBuilder::default()
        .burst_size(30)
        .per_millisecond(500)
        .key_extractor(SmartIpKeyExtractor)
        .finish()
        .unwrap();
    spawn_limiter_cleanup(&limit);
    limit
}
pub fn user_router() -> Router<AppState> {
    let register_limit = GovernorConfigBuilder::default()
        .burst_size(5)
        .per_second(300)
        .key_extractor(SmartIpKeyExtractor)
        .finish()
        .unwrap();
    spawn_limiter_cleanup(&register_limit);

    Router::new()
        .route(
            "/",
            post(req_user_create_handler).layer(GovernorLayer::new(register_limit)),
        )
        .route(
            "/{username}",
            get(req_get_user_summary).delete(req_user_delete_handler),
        )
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
    Router::new().route("/{username}", post(req_goal_create_handler))
}
