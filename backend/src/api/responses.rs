use std::collections::BTreeMap;

use serde::Serialize;

use crate::dto::{ApiKey, Date, DisplayName, GoalNameDisplay, GoalNameId, GoalUnit, Username};

use crate::structs::{Contribution, Goal, Streak};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateResponse {
    pub api_key: ApiKey,
    pub created_at: Date,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDetailsResponse {
    pub id_name: GoalNameId,
    pub display_name: GoalNameDisplay,
    pub created_at: Date,
    pub contributions_sum: u64,
    pub unit: GoalUnit,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalContributionsResponse {
    pub id_name: GoalNameId,
    pub contributions: BTreeMap<Date, Contribution>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserSummaryResponse {
    pub username: Username,
    pub display_name: DisplayName,
    pub created_at: Date,
    pub goals: Vec<Goal>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContributionResponse {
    #[serde(flatten)]
    pub contribution: Contribution,
    pub streak: Option<Streak>,
}

impl GoalDetailsResponse {
    pub fn from_goal_and_sum(goal: &Goal, contribution_sum: u64) -> GoalDetailsResponse {
        GoalDetailsResponse {
            id_name: goal.id_name.clone(),
            display_name: goal.display_name.clone(),
            created_at: goal.created_at,
            contributions_sum: contribution_sum,
            unit: goal.unit.clone(),
        }
    }
}
