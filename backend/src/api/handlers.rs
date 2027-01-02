use std::fmt::Write;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use helpers::{
    add_contribution, calculate_streak, check_goal_rules, map_contrib, map_contribs_for_goal,
    map_goal, map_goals_for_user, map_user, run_goal_actions,
};
use serde::Serialize;
use serde_json::json;

use super::{
    AuthUser,
    requests::{
        GoalActionAddBody, GoalActionPath, GoalActionRemoveBody, GoalContributionGetPath,
        GoalContributionPostBody, GoalContributionsPath, GoalCreateBody, GoalSummaryPath,
        UserCreateDetailsBody, UserGoalPath, UsernamePath,
    },
    responses::{
        ContributionResponse, GoalActionResponse, GoalContributionsResponse,
        GoalDetailsBriefResponse, PostContributionResponse, UserCreateResponse,
        UserSummaryResponse, Warning,
    },
};
use crate::{
    AppState,
    api::{
        EncryptedApiKey,
        responses::{GoalDetailsResponse, GoalDetailsVerboseResponse},
    },
    db::DbError,
    dto::{ApiKey, Date},
    structs::{Contribution, Goal, User, WriteContribution},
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
    #[error("Action already exists")]
    GoalActionAlreadyExists,
    #[error("Goal not found")]
    GoalNotFound,
    #[error("Goal action not found")]
    GoalActionNotFound,
    #[error("Goal action can't target its own goal")]
    GoalActionTargetsItself,
    #[error("Contribution not found")]
    ContributionNotFound,
    #[error("Contribution already exists: {{{0}}}")]
    ContributionAlreadyExists(Contribution),
    #[error("Authentication failed, please check your api key.")]
    IncorrectAuthentication,
    #[error("Your goal can only be contributed to for today's date.")]
    FrequencyPeriodFail,
    #[error("Goal is read only.")]
    GoalReadOnly,
    #[error("Contribution write failed: {{{0}}}")]
    ContributionWriteFailed(WriteContribution),
    #[error("Internal error")]
    Internal(#[from] anyhow::Error),
}

impl From<DbError> for AppError {
    fn from(value: DbError) -> Self {
        match value {
            DbError::SQLGenericError(e) => AppError::Internal(e.into()),
            DbError::UserUniqueConstraintViolated => AppError::UserAlreadyExists,
            DbError::GoalUniqueConstraintViolated => AppError::GoalAlreadyExists,
            DbError::GoalActionUniqueConstraintViolated => AppError::GoalActionAlreadyExists,
            DbError::GoalActionNotFound => AppError::GoalActionNotFound,
            DbError::UserNotFound => AppError::UserNotFound,
            DbError::ContributionAlreadyExists(contr) => AppError::ContributionAlreadyExists(contr),
            DbError::ContributionWriteFailed(contr) => AppError::ContributionWriteFailed(contr),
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
            AppError::GoalActionNotFound => StatusCode::NOT_FOUND,
            AppError::GoalActionTargetsItself => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::ContributionNotFound => StatusCode::NOT_FOUND,
            AppError::ContributionAlreadyExists(_) => StatusCode::CONFLICT,
            AppError::UserAlreadyExists => StatusCode::CONFLICT,
            AppError::FrequencyPeriodFail => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::GoalReadOnly => StatusCode::FORBIDDEN,
            AppError::GoalAlreadyExists => StatusCode::CONFLICT,
            AppError::GoalActionAlreadyExists => StatusCode::CONFLICT,
            AppError::ContributionWriteFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,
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

    let user: User = state
        .db
        .find_user(&path.username)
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
) -> Result<ApiResponse<GoalDetailsResponse>, AppError> {
    get_goal_summary(p, s, false).await
}

pub async fn req_get_goal_summary_verbose(
    p: Path<GoalSummaryPath>,
    s: State<AppState>,
) -> Result<ApiResponse<GoalDetailsResponse>, AppError> {
    get_goal_summary(p, s, true).await
}
pub async fn req_get_goal_contributions(
    p: Path<GoalContributionsPath>,
    s: State<AppState>,
) -> Result<ApiResponse<GoalContributionsResponse>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db).await?;

    let goal: Goal = map_goal(&user, path.goal, &state.db).await?;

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
) -> Result<ApiResponse<GoalDetailsResponse>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db).await?;

    let goal: Goal = map_goal(&user, path.goal, &state.db).await?;

    let response = match verbose {
        false => GoalDetailsResponse::Brief(GoalDetailsBriefResponse { goal }),
        true => {
            let contributions_sum = state.db.get_goal_contribution_sum(&goal.id).await?;
            let streak = calculate_streak(&goal, &Date::now(), &state.db).await?;
            let actions = state
                .db
                .get_action_targets(&goal.id)
                .await?
                .into_iter()
                .map(|(goal, action)| GoalActionResponse {
                    goal: goal.id_name,
                    kind: action,
                })
                .collect();

            GoalDetailsResponse::Verbose(GoalDetailsVerboseResponse {
                goal,
                streak,
                contributions_sum,
                actions,
            })
        }
    };

    Ok(ApiResponse(StatusCode::OK, response))
}
#[axum::debug_handler]
pub async fn req_get_goal_contribution_handler(
    p: Path<GoalContributionGetPath>,
    s: State<AppState>,
) -> Result<ApiResponse<ContributionResponse>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db).await?;

    let goal: Goal = map_goal(&user, path.goal, &state.db).await?;

    let contribution: Contribution = map_contrib(&goal, path.date, &state.db).await?;

    let streak = if goal.frequency.is_some() {
        calculate_streak(&goal, &Date::now(), &state.db).await?
    } else {
        None
    };

    Ok(ApiResponse(
        StatusCode::OK,
        ContributionResponse {
            contribution,
            streak,
        },
    ))
}

#[axum::debug_handler]
pub async fn req_post_goal_contribution_handler(
    p: Path<UserGoalPath>,
    s: State<AppState>,
    auth_user: AuthUser,
    b: Json<GoalContributionPostBody>,
) -> Result<ApiResponse<PostContributionResponse>, AppError> {
    let Path(path) = p;
    let State(state) = s;
    let Json(body) = b;

    let goal: Goal = map_goal(&auth_user.user, path.goal, &state.db).await?;

    check_goal_rules(&goal, &body.date, &Date::now())?;

    let contribution = add_contribution(&goal, &body, &state.db).await?;
    let warnings = if body.special {
        run_goal_actions(&goal, &contribution, &state.db)
            .await
            .unwrap_or_else(|e| {
                tracing::error!("actions of goal {} failed: {e:?}", goal.id);
                vec![Warning::actions_not_run()]
            })
    } else {
        vec![]
    };

    Ok(ApiResponse(
        StatusCode::OK,
        PostContributionResponse {
            contribution,
            warnings,
        },
    ))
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

pub async fn req_user_delete_handler(
    s: State<AppState>,
    a: AuthUser,
) -> Result<ApiResponse<String>, AppError> {
    let State(state) = s;
    let user = a.user;

    state.db.remove_user(&user.id).await?;

    Ok(ApiResponse(
        StatusCode::OK,
        "Your account was successfully deleted.".to_string(),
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
            body.frequency,
            body.hardcore,
        )
        .await?;
    Ok(ApiResponse(StatusCode::OK, json!({"createdAt": date})))
}
pub async fn req_goal_action_add_handler(
    p: Path<GoalActionPath>,
    s: State<AppState>,
    auth_user: AuthUser,
    b: Json<GoalActionAddBody>,
) -> Result<ApiResponse<String>, AppError> {
    let State(state) = s;
    let Json(body) = b;
    let Path(path) = p;

    if body.goals.contains(&path.goal) {
        return Err(AppError::GoalActionTargetsItself);
    }
    let main_goal = map_goal(&auth_user.user, path.goal, &state.db).await?;
    let mut side_ids = vec![];
    for goal_id in body.goals {
        side_ids.push(map_goal(&auth_user.user, goal_id, &state.db).await?.id);
    }
    state
        .db
        .create_goal_action(&main_goal.id, side_ids, body.action)
        .await?;

    Ok(ApiResponse(StatusCode::OK, "Success".to_string()))
}
pub async fn req_goal_action_remove_handler(
    p: Path<GoalActionPath>,
    s: State<AppState>,
    auth_user: AuthUser,
    b: Json<GoalActionRemoveBody>,
) -> Result<ApiResponse<String>, AppError> {
    let State(state) = s;
    let Json(body) = b;
    let Path(path) = p;

    let main_goal = map_goal(&auth_user.user, path.goal, &state.db).await?;
    let side_goal = map_goal(&auth_user.user, body.goal, &state.db).await?;
    state
        .db
        .remove_goal_action(&main_goal.id, &side_goal.id)
        .await?;

    Ok(ApiResponse(StatusCode::OK, "Success".to_string()))
}

mod helpers;
#[cfg(test)]
mod tests;
