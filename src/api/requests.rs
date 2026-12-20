use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::dto::{ApiKey, Date, GoalNameDisplay, GoalNameId, GoalUnit, Username};

#[derive(Debug, Deserialize)]
pub struct UserCreateDetails {
    pub name: Username,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserGoalPath {
    pub username: Username,
    pub goal: GoalNameId,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct GoalSummaryPath {
    pub username: Username,
    pub goal: GoalNameId,
    #[serde(default)]
    pub verbose: bool,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct UserGoalDatePath {
    pub name: Username,
    pub id: GoalNameId,
    pub date: Date,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateResponse {
    pub api_key: ApiKey,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct GoalCreateDetails {
    pub id: GoalNameId,
    pub name: GoalNameDisplay,
    pub unit: GoalUnit,
}
#[derive(Debug, Deserialize)]
pub struct GoalDetails {
    pub name: GoalNameDisplay,
    pub created_at: Date,
    pub contributions_sum: u32,
}
#[derive(Debug, Deserialize)]
pub struct GoalContributionSetQuery {
    pub contribution: u32,
    pub date: Date,
    #[serde(default)]
    pub overwrite: bool,
}
