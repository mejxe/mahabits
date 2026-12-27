use std::collections::HashMap;

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Serialize;

use crate::dto::{ApiKey, Date, GoalNameDisplay, GoalNameId, GoalUnit};

use super::structs::{Contribution, Goal};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateResponse {
    pub api_key: ApiKey,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDetailsResponse {
    pub id_name: GoalNameId,
    pub display_name: GoalNameDisplay,
    pub created_at: Date,
    pub contributions_sum: u32,
    pub unit: GoalUnit,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalContributionsResponse {
    pub id_name: GoalNameId,
    pub contributions: HashMap<Date, Contribution>,
}

impl GoalDetailsResponse {
    pub fn from_goal_and_sum(goal: &Goal, contribution_sum: u32) -> GoalDetailsResponse {
        GoalDetailsResponse {
            id_name: goal.name_id.clone(),
            display_name: goal.name_display.clone(),
            created_at: goal.created_at,
            contributions_sum: contribution_sum,
            unit: goal.unit.clone(),
        }
    }
}
