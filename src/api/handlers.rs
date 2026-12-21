use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;

use super::{
    AuthUser,
    requests::{
        GoalContributionPostQuery, GoalCreatePath, GoalCreateQuery, GoalSummaryPath,
        UserCreateDetailsQuery, UserGoalPath,
    },
    responses::UserCreateResponse,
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
    let contribution_sum = state.db.get_goal_contribution_sum(&goal.id).await?;

    let response = match path.verbose {
        true => json!({"todo": true}),
        false => json!(GoalDetailsResponse::from_goal_and_sum(
            &goal,
            contribution_sum
        )),
    };

    Ok(ApiResponse(StatusCode::OK, response))
}

#[axum::debug_handler]
pub async fn req_post_goal_contribution_handler(
    p: Path<UserGoalPath>,
    q: Query<GoalContributionPostQuery>,
    s: State<AppState>,
    auth_user: AuthUser,
) -> Result<ApiResponse<String>, AppError> {
    let Path(path) = p;
    let Query(query) = q;
    let State(state) = s;

    let goal: Goal = map_goal(&auth_user.user, path.goal, &state.db)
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
pub async fn req_user_create_handler(
    q: Query<UserCreateDetailsQuery>,
    s: State<AppState>,
) -> Result<ApiResponse<UserCreateResponse>, AppError> {
    let Query(query) = q;
    let State(state) = s;

    let api_key = ApiKey::generate_key();
    let encrypted_api_key = EncryptedApiKey::encrypt(&api_key);

    state
        .db
        .create_user(&query.username, &query.display_name, &encrypted_api_key)
        .await?;
    Ok(ApiResponse(
        StatusCode::OK,
        UserCreateResponse {
            api_key,
            created_at: Utc::now(),
        },
    ))
}
pub async fn req_goal_create_handler(
    p: Path<GoalCreatePath>,
    q: Query<GoalCreateQuery>,
    s: State<AppState>,
    auth_user: AuthUser,
) -> Result<ApiResponse<serde_json::Value>, AppError> {
    let Path(path) = p;
    let Query(query) = q;
    let State(state) = s;

    let date = Date::now();
    state
        .db
        .create_goal(
            &query.id_name,
            &query.display_name,
            &query.unit,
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
    contribution_query: &GoalContributionPostQuery,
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
