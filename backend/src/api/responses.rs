use std::collections::BTreeMap;

use serde::Serialize;

use crate::dto::{
    ApiKey, Date, DisplayName, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Username,
};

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
    #[serde(flatten)]
    pub goal: Goal,
    pub streak: Option<Streak>,
    pub contributions_sum: u64,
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
