use std::collections::HashMap;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;

use super::{
    AuthUser,
    requests::{
        GoalContributionGetPath, GoalContributionPostBody, GoalContributionsPath, GoalCreateBody,
        GoalSummaryPath, UserCreateDetailsBody, UserGoalPath, UsernamePath,
    },
    responses::{GoalContributionsResponse, UserCreateResponse, UserSummaryResponse},
    structs::*,
};
use crate::{
    AppState,
    api::{EncryptedApiKey, responses::GoalDetailsResponse},
    db::{Db, DbError, GoalRow},
    dto::{ApiKey, Date, GoalNameDisplay, GoalNameId, GoalUnit, Username},
};

#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("Not found")]
    NotFound,
    #[error("User not found")]
    UserNotFound,
    #[error("User with that name already exists")]
    UserAlreadyExists,
    #[error("Goal with that name already exists")]
    GoalAlreadyExists,
    #[error("Goal not found")]
    GoalNotFound,
    #[error("Contribution not found")]
    ContributionNotFound,
    #[error("Contribution already exists: {{{0} {1}}}")]
    ContributionAlreadyExists(Contribution, GoalUnit),
    #[error("Authentication failed, please check your api key.")]
    IncorrectAuthentication,
    #[error("Internal error")]
    Internal(#[from] anyhow::Error),
}

impl From<DbError> for AppError {
    fn from(value: DbError) -> Self {
        match value {
            DbError::SQLGenericError(e) => AppError::Internal(e.into()),
            DbError::UserUniqueConstraintViolated => AppError::UserAlreadyExists,
            DbError::GoalUniqueConstraintViolated => AppError::GoalAlreadyExists,
            DbError::DataNotFound => AppError::NotFound,
        }
    }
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
            AppError::ContributionNotFound => StatusCode::NOT_FOUND,
            AppError::ContributionAlreadyExists(_, _) => StatusCode::CONFLICT,
            AppError::UserAlreadyExists => StatusCode::CONFLICT,
            AppError::GoalAlreadyExists => StatusCode::CONFLICT,
            AppError::IncorrectAuthentication => StatusCode::UNAUTHORIZED,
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
pub async fn req_get_user_summary(
    p: Path<UsernamePath>,
    s: State<AppState>,
) -> Result<ApiResponse<UserSummaryResponse>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db)
        .await?
        .ok_or(AppError::UserNotFound)?;

    let goals = map_goals_for_user(&user, &state.db).await?;

    let response = UserSummaryResponse {
        goals,
        username: user.username,
        display_name: user.display_name,
        created_at: user.created_at,
    };

    Ok(ApiResponse(StatusCode::OK, response))
}

pub async fn req_get_goal_summary(
    p: Path<GoalSummaryPath>,
    s: State<AppState>,
) -> Result<ApiResponse<serde_json::Value>, AppError> {
    get_goal_summary(p, s, false).await
}

pub async fn req_get_goal_summary_verbose(
    p: Path<GoalSummaryPath>,
    s: State<AppState>,
) -> Result<ApiResponse<serde_json::Value>, AppError> {
    get_goal_summary(p, s, true).await
}
pub async fn req_get_goal_contributions(
    p: Path<GoalContributionsPath>,
    s: State<AppState>,
) -> Result<ApiResponse<GoalContributionsResponse>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db)
        .await?
        .ok_or(AppError::UserNotFound)?;

    let goal: Goal = map_goal(&user, path.goal, &state.db)
        .await?
        .ok_or(AppError::GoalNotFound)?;

    let contribs = map_contribs_for_goal(&goal, &state.db).await?;

    let response = GoalContributionsResponse {
        id_name: goal.id_name,
        contributions: contribs,
    };

    Ok(ApiResponse(StatusCode::OK, response))
}

async fn get_goal_summary(
    p: Path<GoalSummaryPath>,
    s: State<AppState>,
    verbose: bool,
) -> Result<ApiResponse<serde_json::Value>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db)
        .await?
        .ok_or(AppError::UserNotFound)?;

    let goal: Goal = map_goal(&user, path.goal, &state.db)
        .await?
        .ok_or(AppError::GoalNotFound)?;
    let contribution_sum = state.db.get_goal_contribution_sum(&goal.id).await?;

    let response = match verbose {
        true => json!({"todo": true}),
        false => json!(GoalDetailsResponse::from_goal_and_sum(
            &goal,
            contribution_sum
        )),
    };

    Ok(ApiResponse(StatusCode::OK, response))
}
#[axum::debug_handler]
pub async fn req_get_goal_contribution_handler(
    p: Path<GoalContributionGetPath>,
    s: State<AppState>,
) -> Result<ApiResponse<Contribution>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db)
        .await?
        .ok_or(AppError::UserNotFound)?;

    let goal: Goal = map_goal(&user, path.goal, &state.db)
        .await?
        .ok_or(AppError::GoalNotFound)?;

    let contribution: Contribution = map_contrib(&goal, path.date, &state.db)
        .await?
        .ok_or(AppError::ContributionNotFound)?;

    Ok(ApiResponse(StatusCode::OK, contribution))
}

#[axum::debug_handler]
pub async fn req_post_goal_contribution_handler(
    p: Path<UserGoalPath>,
    s: State<AppState>,
    auth_user: AuthUser,
    b: Json<GoalContributionPostBody>,
) -> Result<ApiResponse<String>, AppError> {
    let Path(path) = p;
    let State(state) = s;
    let Json(body) = b;

    let goal: Goal = map_goal(&auth_user.user, path.goal, &state.db)
        .await?
        .ok_or(AppError::GoalNotFound)?;

    match add_contribution(&goal, &body, &state.db).await? {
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
pub async fn req_user_create_handler(
    s: State<AppState>,
    b: Json<UserCreateDetailsBody>,
) -> Result<ApiResponse<UserCreateResponse>, AppError> {
    let State(state) = s;
    let Json(body) = b;

    let api_key = ApiKey::generate_key();
    let encrypted_api_key = EncryptedApiKey::encrypt(&api_key);

    let date = Date::now();
    state
        .db
        .create_user(
            &body.username,
            &body.display_name,
            &encrypted_api_key,
            &date,
        )
        .await?;
    Ok(ApiResponse(
        StatusCode::OK,
        UserCreateResponse {
            api_key,
            created_at: date,
        },
    ))
}
pub async fn req_goal_create_handler(
    s: State<AppState>,
    auth_user: AuthUser,
    b: Json<GoalCreateBody>,
) -> Result<ApiResponse<serde_json::Value>, AppError> {
    let State(state) = s;
    let Json(body) = b;

    let date = Date::now();
    state
        .db
        .create_goal(
            &body.id_name,
            &body.display_name,
            &body.unit,
            &auth_user.user.id,
            &date,
        )
        .await?;
    Ok(ApiResponse(StatusCode::OK, json!({"createdAt": date})))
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
async fn map_goals_for_user(user: &User, db: &Db) -> anyhow::Result<Vec<Goal>> {
    Ok(db
        .get_goals(&user.username)
        .await?
        .into_iter()
        .map(|goal_row| goal_row.into())
        .collect())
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
async fn map_contribs_for_goal(
    goal: &Goal,
    db: &Db,
) -> anyhow::Result<HashMap<Date, Contribution>> {
    let contribs = db.get_all_contribs(&goal.id).await?;
    Ok(contribs
        .into_iter()
        .map(|contrib| {
            let contrib = Contribution::from(contrib);
            (contrib.date.clone(), contrib)
        })
        .collect())
}
async fn add_contribution(
    goal: &Goal,
    contribution_body: &GoalContributionPostBody,
    db: &Db,
) -> anyhow::Result<Option<Contribution>> {
    let contribution = Contribution {
        value: contribution_body.contribution,
        date: contribution_body.date,
    };
    if let Some(existing_contrib) = db
        .insert_contribution(&goal, &contribution, contribution_body.overwrite)
        .await?
    {
        return Ok(Some(Contribution::from(existing_contrib)));
    }
    Ok(None)
}
