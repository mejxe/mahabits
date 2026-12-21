use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::dto::{ApiKey, Date, DisplayName, GoalNameDisplay, GoalNameId, GoalUnit, Username};

#[derive(Debug, Deserialize)]
pub struct UsernamePath {
    pub username: Username,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateDetailsQuery {
    pub username: Username,
    pub display_name: DisplayName,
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalCreatePath {
    pub username: Username,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalCreateQuery {
    pub id_name: GoalNameId,
    pub display_name: GoalNameDisplay,
    pub unit: GoalUnit,
}
#[derive(Debug, Deserialize)]
pub struct GoalContributionPostQuery {
    pub contribution: u32,
    pub date: Date,
    #[serde(default)]
    pub overwrite: bool,
}
