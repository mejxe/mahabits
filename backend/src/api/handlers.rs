use std::{cmp::Reverse, collections::BTreeMap};

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::{Days, TimeDelta, Utc};
use serde::Serialize;
use serde_json::json;

use super::{
    AuthUser,
    requests::{
        GoalContributionGetPath, GoalContributionPostBody, GoalContributionsPath, GoalCreateBody,
        GoalSummaryPath, UserCreateDetailsBody, UserGoalPath, UsernamePath,
    },
    responses::{
        ContributionResponse, GoalContributionsResponse, UserCreateResponse, UserSummaryResponse,
    },
};
use crate::{
    AppState,
    api::{EncryptedApiKey, responses::GoalDetailsResponse},
    db::{Db, DbError},
    dto::{ApiKey, Date, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Username},
    structs::{Contribution, Goal, GoalAction, GoalFrequency, Streak, User},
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
    #[error("Contribution already exists: {{{0}}}")]
    ContributionAlreadyExists(Contribution),
    #[error("Authentication failed, please check your api key.")]
    IncorrectAuthentication,
    #[error("Your goal can only be contributed to for today's date.")]
    FrequencyPeriodFail,
    #[error("Goal is read only.")]
    GoalReadOnly,
    #[error("Internal error")]
    Internal(#[from] anyhow::Error),
}

impl From<DbError> for AppError {
    fn from(value: DbError) -> Self {
        match value {
            DbError::SQLGenericError(e) => AppError::Internal(e.into()),
            DbError::UserUniqueConstraintViolated => AppError::UserAlreadyExists,
            DbError::GoalUniqueConstraintViolated => AppError::GoalAlreadyExists,
            DbError::ContributionAlreadyExists(contr) => AppError::ContributionAlreadyExists(contr),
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
            AppError::ContributionAlreadyExists(_) => StatusCode::CONFLICT,
            AppError::UserAlreadyExists => StatusCode::CONFLICT,
            AppError::FrequencyPeriodFail => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::GoalReadOnly => StatusCode::FORBIDDEN,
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
) -> Result<ApiResponse<serde_json::Value>, AppError> {
    let Path(path) = p;
    let State(state) = s;

    let user: User = map_user(path.username, &state.db).await?;

    let goal: Goal = map_goal(&user, path.goal, &state.db).await?;
    let contributions_sum = state.db.get_goal_contribution_sum(&goal.id).await?;
    let streak = calculate_streak(&goal, &Date::now(), &state.db).await?;

    let response = match verbose {
        true => json!({"todo": true}),
        false => json!(GoalDetailsResponse {
            goal,
            streak,
            contributions_sum
        }),
    };

    Ok(ApiResponse(StatusCode::OK, response))
}
#[axum::debug_handler]
pub async fn req_get_goal_contribution(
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
) -> Result<ApiResponse<String>, AppError> {
    let Path(path) = p;
    let State(state) = s;
    let Json(body) = b;

    let goal: Goal = map_goal(&auth_user.user, path.goal, &state.db).await?;

    check_goal_rules(&goal, &body.date, &Date::now())?;

    add_contribution(&goal, &body, &state.db).await?;

    Ok(ApiResponse(
        StatusCode::OK,
        format!("Your contribution was added"),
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

async fn map_user(username: Username, db: &Db) -> Result<User, AppError> {
    db.find_user(&username).await?.ok_or(AppError::UserNotFound)
}

async fn map_goal(user: &User, goal_id: GoalNameId, db: &Db) -> Result<Goal, AppError> {
    db.find_goal(&user.username, &goal_id)
        .await?
        .ok_or(AppError::GoalNotFound)
}
async fn map_goals_for_user(user: &User, db: &Db) -> Result<Vec<Goal>, AppError> {
    Ok(db
        .get_goals(&user.username)
        .await?
        .into_iter()
        .map(Goal::from)
        .collect())
}
async fn map_contrib(goal: &Goal, contrib_date: Date, db: &Db) -> Result<Contribution, AppError> {
    db.find_contrib(&goal.id, &contrib_date)
        .await?
        .ok_or(AppError::ContributionNotFound)
}
async fn map_contribs_for_goal(
    goal: &Goal,
    db: &Db,
) -> Result<BTreeMap<Date, Contribution>, AppError> {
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
) -> Result<(), AppError> {
    let contribution = Contribution {
        value: contribution_body.contribution,
        date: contribution_body.date,
    };
    db.insert_contribution(&goal.id, &contribution, contribution_body.overwrite)
        .await
        .map_err(AppError::from)
}
async fn handle_goal_action(
    behaviours: Vec<GoalAction>,
    _goal: &Goal,
    contribution: &Contribution,
    db: &Db,
) -> Result<(), AppError> {
    for behaviour in behaviours {
        match behaviour {
            GoalAction::Increment(goals) => {
                for goal_id in goals {
                    db.increment_contribution(&goal_id, contribution).await?;
                }
            }
            GoalAction::Set(goals) => {
                for goal_id in goals {
                    db.insert_contribution(&goal_id, contribution, false)
                        .await?;
                }
            }
        }
    }
    Ok(())
}
fn check_goal_rules(goal: &Goal, contrib_date: &Date, today: &Date) -> Result<(), AppError> {
    if let Some(frequency) = &goal.frequency {
        if frequency.period.start_of(&contrib_date) != frequency.period.start_of(&today) {
            return Err(AppError::FrequencyPeriodFail);
        }
    }
    Ok(())
}
async fn calculate_streak(goal: &Goal, today: &Date, db: &Db) -> Result<Option<Streak>, AppError> {
    fn move_current_date(current_date: &mut Date, frequency: GoalFrequency) {
        *current_date = frequency
            .period
            .start_of(&(*current_date - TimeDelta::days(1)));
    }

    let Some(frequency) = goal.frequency else {
        return Ok(None);
    };
    let mut contributions = db.get_all_contribs(&goal.id).await?;

    contributions.sort_by_key(|contrib| Reverse(contrib.date));

    let mut current_date = frequency.period.start_of(&today);
    let mut streak = 0;

    let done_now = contributions
        .iter()
        .any(|c| frequency.period.start_of(&c.date) == current_date);

    if !done_now {
        move_current_date(&mut current_date, frequency);
    }

    for contribution in contributions.iter().filter(|contr| contr.value > 0) {
        let contrib_date = frequency.period.start_of(&contribution.date);
        if current_date > contrib_date {
            break;
        } else if current_date < contrib_date {
            continue;
        } else if current_date == contrib_date {
            streak += 1;
            move_current_date(&mut current_date, frequency);
        }
    }
    Ok(Some(Streak {
        periods: frequency.period,
        length: streak,
    }))
}

#[cfg(test)]
mod tests;
