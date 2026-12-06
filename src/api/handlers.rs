use std::collections::HashMap;

use anyhow::{anyhow, bail};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};

use super::{
    requests::{GoalContributionSetQuery, UserGoalPath},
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
    #[error("Internal error")]
    Internal(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotFound => StatusCode::NOT_FOUND.into_response(),
            AppError::UserNotFound => StatusCode::NOT_FOUND.into_response(),
            AppError::GoalNotFound => StatusCode::NOT_FOUND.into_response(),
            AppError::Internal(e) => {
                tracing::error!("internal error: {e:#}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

pub async fn req_get_goal_summary(p: Path<UserGoalPath>) -> String {
    let Path(path) = p;
    format!("username: {} graph: {}", path.username, path.goal)
}

#[axum::debug_handler]
pub async fn req_post_goal_contribution_handler(
    p: Path<UserGoalPath>,
    q: Query<GoalContributionSetQuery>,
    s: State<AppState>,
) -> Result<String, AppError> {
    let Path(path) = p;
    let Query(query) = q;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db)
        .await?
        .ok_or(AppError::UserNotFound)?;
    let goal: Goal = map_goal(&user, path.goal, &state.db)
        .await?
        .ok_or(AppError::GoalNotFound)?;

    Ok(match add_contribution(&goal, &query, &state.db).await? {
        Some(contribution) => format!("Contribution already exists: {}", contribution),
        None => format!("Succesfully added your contribution!"),
    })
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
