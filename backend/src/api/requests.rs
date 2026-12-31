use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    dto::{ApiKey, Date, DisplayName, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Username},
    structs::GoalActionType,
};

#[derive(Debug, Deserialize)]
pub struct UsernamePath {
    pub username: Username,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateDetailsBody {
    pub username: Username,
    pub display_name: DisplayName,
}

#[derive(Debug, Deserialize)]
pub struct UserGoalPath {
    pub username: Username,
    pub goal: GoalNameId,
}

#[derive(Debug, Deserialize)]
pub struct GoalSummaryPath {
    pub username: Username,
    pub goal: GoalNameId,
}
#[derive(Debug, Deserialize)]
pub struct GoalContributionsPath {
    pub username: Username,
    pub goal: GoalNameId,
}
#[derive(Debug, Deserialize)]
pub struct UserGoalDatePath {
    pub name: Username,
    pub id: GoalNameId,
    pub date: Date,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalCreateBody {
    pub id_name: GoalNameId,
    pub display_name: GoalNameDisplay,
    pub unit: GoalUnit,
    pub frequency: Option<GoalPeriod>,
    #[serde(default)]
    pub hardcore: bool,
}
#[derive(Debug, Deserialize)]
pub struct GoalContributionPostBody {
    pub contribution: u32,
    pub date: Date,
    #[serde(default)]
    pub overwrite: bool,
    #[serde(default)]
    pub special: bool,
}
#[derive(Debug, Deserialize)]
pub struct GoalContributionGetPath {
    pub username: Username,
    pub goal: GoalNameId,
    pub date: Date,
}
#[derive(Debug, Deserialize)]
pub struct GoalActionPath {
    pub username: Username,
    pub goal: GoalNameId,
}

#[derive(Debug, Deserialize)]
pub struct GoalActionAddBody {
    pub action: GoalActionType,
    pub goals: Vec<GoalNameId>,
}
#[derive(Debug, Deserialize)]
pub struct GoalActionRemoveBody {
    pub goal: GoalNameId,
}
