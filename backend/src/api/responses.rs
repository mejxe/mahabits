use std::collections::BTreeMap;

use serde::Serialize;

use crate::dto::{
    ApiKey, Date, DisplayName, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Username,
};

use crate::structs::{Contribution, Goal, GoalActionType, Streak};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateResponse {
    pub api_key: ApiKey,
    pub created_at: Date,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum GoalDetailsResponse {
    Brief(GoalDetailsBriefResponse),
    Verbose(GoalDetailsVerboseResponse),
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDetailsBriefResponse {
    #[serde(flatten)]
    pub goal: Goal,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDetailsVerboseResponse {
    #[serde(flatten)]
    pub goal: Goal,
    pub streak: Option<Streak>,
    pub contributions_sum: u64,
    pub actions: Vec<GoalActionResponse>,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GoalActionResponse {
    pub goal: GoalNameId,
    pub kind: GoalActionType,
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Warning {
    pub code: &'static str,
    pub goal: Option<GoalNameId>,
    pub message: String,
}
impl Warning {
    pub fn actions_not_run() -> Self {
        Self {
            code: "ACTIONS_NOT_RUN",
            goal: None,
            message: "Goal's actions could not be run".to_string(),
        }
    }
    pub fn failed_action(goal: Option<GoalNameId>, message: String) -> Self {
        Self {
            code: "ACTION_ERROR",
            goal,
            message,
        }
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostContributionResponse {
    #[serde(flatten)]
    pub contribution: Contribution,
    pub warnings: Vec<Warning>,
}
