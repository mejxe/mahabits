use std::{cmp::Reverse, collections::BTreeMap, fmt::Write};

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
    super::{
        requests::{
            GoalContributionGetPath, GoalContributionPostBody, GoalContributionsPath,
            GoalCreateBody, GoalSummaryPath, UserCreateDetailsBody, UserGoalPath, UsernamePath,
        },
        responses::{
            ContributionResponse, GoalContributionsResponse, PostContributionResponse,
            UserCreateResponse, UserSummaryResponse, Warning,
        },
    },
    AppError, AuthUser,
};
use crate::{
    api::responses::GoalActionResponse,
    db::Db,
    dto::{ApiKey, Date, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Id, Username},
    structs::{
        Contribution, Goal, GoalActionType, GoalFrequency, Streak, User, WriteContribution,
        WriteMode,
    },
};
pub(super) async fn map_user(username: Username, db: &Db) -> Result<User, AppError> {
    db.find_user(&username).await?.ok_or(AppError::UserNotFound)
}

pub(super) async fn map_goal(user: &User, goal_id: GoalNameId, db: &Db) -> Result<Goal, AppError> {
    db.find_goal(&user.username, &goal_id)
        .await?
        .ok_or(AppError::GoalNotFound)
}
pub(super) async fn map_goals_for_user(user: &User, db: &Db) -> Result<Vec<Goal>, AppError> {
    Ok(db
        .get_goals(&user.username)
        .await?
        .into_iter()
        .map(Goal::from)
        .collect())
}
pub(super) async fn map_contrib(
    goal: &Goal,
    contrib_date: Date,
    db: &Db,
) -> Result<Contribution, AppError> {
    db.find_contrib(&goal.id, &contrib_date)
        .await?
        .ok_or(AppError::ContributionNotFound)
}

pub(super) async fn map_contribs_for_goal(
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
pub(super) async fn add_contribution(
    goal: &Goal,
    contribution_body: &GoalContributionPostBody,
    db: &Db,
) -> Result<Contribution, AppError> {
    let contribution = Contribution {
        value: contribution_body.contribution,
        date: contribution_body.date,
    };
    let action = WriteContribution {
        contribution,
        goal: goal.id.clone(),
        mode: WriteMode::mode_from_overwrite(contribution_body.overwrite),
    };

    let mut failed = db.apply_writes(vec![action]).await?;
    if let Some(e) = failed.pop() {
        return Err(e.source.into());
    }

    Ok(contribution)
}

pub(super) async fn run_goal_actions(
    goal: &Goal,
    contribution: &Contribution,
    db: &Db,
) -> Result<Vec<Warning>, AppError> {
    let mut writes = vec![];
    let mut warnings = vec![];
    let goal_actions = db.get_action_targets(&goal.id).await?;
    for (goal, action) in &goal_actions {
        match check_goal_rules(&goal, &contribution.date, &Date::now()) {
            Ok(_) => writes.push(WriteContribution {
                contribution: *contribution,
                goal: goal.id,
                mode: (*action).into(),
            }),
            Err(error) => warnings.push(Warning::failed_action(
                Some(goal.id_name.clone()),
                error.to_string(),
            )),
        }
    }
    for error in db.apply_writes(writes).await? {
        let name = goal_actions
            .iter()
            .find(|(goal, _)| error.goal == goal.id)
            .map(|(goal, _)| goal.id_name.clone());
        warnings.push(Warning::failed_action(name, error.to_string()));
    }
    Ok(warnings)
}

pub(super) fn check_goal_rules(
    goal: &Goal,
    contrib_date: &Date,
    today: &Date,
) -> Result<(), AppError> {
    if goal.read_only {
        return Err(AppError::GoalReadOnly);
    };
    if let Some(frequency) = &goal.frequency {
        if frequency.period.start_of(&contrib_date) != frequency.period.start_of(&today) {
            return Err(AppError::FrequencyPeriodFail);
        }
    }
    Ok(())
}
pub(super) async fn calculate_streak(
    goal: &Goal,
    today: &Date,
    db: &Db,
) -> Result<Option<Streak>, AppError> {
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
