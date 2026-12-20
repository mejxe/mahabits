use std::collections::HashMap;

use anyhow::{anyhow, bail};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use serde_json::json;

use super::{
    requests::{GoalContributionSetQuery, GoalSummaryPath, UserGoalPath},
    structs::*,
};
use crate::{
    AppState,
    db::{Db, GoalRow},
    dto::{Date, GoalNameDisplay, GoalNameId, GoalUnit, Username},
};

#[derive(thiserror::Error, Debug)]
pub(crate) enum AppError {
    #[error("Not found")]
    NotFound,
    #[error("User not found")]
    UserNotFound,
    #[error("Goal not found")]
    GoalNotFound,
    #[error("Contribution already exists: {{{0} {1}}}")]
    ContributionAlreadyExists(Contribution, GoalUnit),
    #[error("Internal error")]
    Internal(#[from] anyhow::Error),
}

#[derive(Debug)]
pub struct ApiResponse<T>(StatusCode, T);

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"response": self.1}))).into_response()
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::UserNotFound => StatusCode::NOT_FOUND,
            AppError::GoalNotFound => StatusCode::NOT_FOUND,
            AppError::ContributionAlreadyExists(_, _) => StatusCode::CONFLICT,
            AppError::Internal(e) => {
                tracing::error!("internal error: {e:#}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        (
            status,
            Json(json!({"error": self.to_string(), "retryable" : false})),
        )
            .into_response()
    }
}

pub async fn req_get_goal_summary(
    p: Path<GoalSummaryPath>,
    s: State<AppState>,
) -> Result<ApiResponse<serde_json::Value>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db)
        .await?
        .ok_or(AppError::UserNotFound)?;

    let goal: Goal = map_goal(&user, path.goal, &state.db)
        .await?
        .ok_or(AppError::GoalNotFound)?;

    let response = match path.verbose {
        true => json!({"todo": true}),
        false => json!(goal),
    };

    Ok(ApiResponse(StatusCode::OK, response))
}

#[axum::debug_handler]
pub async fn req_post_goal_contribution_handler(
    p: Path<UserGoalPath>,
    q: Query<GoalContributionSetQuery>,
    s: State<AppState>,
) -> Result<ApiResponse<String>, AppError> {
    let Path(path) = p;
    let Query(query) = q;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db)
        .await?
        .ok_or(AppError::UserNotFound)?;
    let goal: Goal = map_goal(&user, path.goal, &state.db)
        .await?
        .ok_or(AppError::GoalNotFound)?;

    match add_contribution(&goal, &query, &state.db).await? {
        Some(contribution) => {
            return Err(AppError::ContributionAlreadyExists(contribution, goal.unit));
        }
        None => {
            return Ok(ApiResponse(
                StatusCode::OK,
                format!("Your contribution was added"),
            ));
        }
    }
}

async fn map_user(username: Username, db: &Db) -> anyhow::Result<Option<User>> {
    if let Some(user_row) = db.find_user(&username).await? {
        return Ok(Some(User::from(user_row)));
    }
    Ok(None)
}

async fn map_goal(user: &User, goal_id: GoalNameId, db: &Db) -> anyhow::Result<Option<Goal>> {
    if let Some(goal_row) = db.find_goal(&user.username, &goal_id).await? {
        return Ok(Some(Goal::from(goal_row)));
    }
    Ok(None)
}
async fn map_contrib(
    goal: &Goal,
    contrib_date: Date,
    db: &Db,
) -> anyhow::Result<Option<Contribution>> {
    if let Some(contrib_row) = db.find_contrib(&goal.id, &contrib_date).await? {
        return Ok(Some(Contribution::from(contrib_row)));
    }
    Ok(None)
}
async fn add_contribution(
    goal: &Goal,
    contribution_query: &GoalContributionSetQuery,
    db: &Db,
) -> anyhow::Result<Option<Contribution>> {
    let contribution = Contribution {
        contribution: contribution_query.contribution,
        date: contribution_query.date,
    };
    if let Some(existing_contrib) = db
        .insert_contribution(&goal, &contribution, contribution_query.overwrite)
        .await?
    {
        return Ok(Some(Contribution::from(existing_contrib)));
    }
    Ok(None)
}
