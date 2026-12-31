use std::collections::HashMap;

use derive_more::Display;
use serde::{Deserialize, Serialize};

use crate::dto::{
    Date, DisplayName, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Id, Username,
};

#[derive(Debug)]
pub struct User {
    pub id: Id,
    pub username: Username,
    pub display_name: DisplayName,
    pub created_at: Date,
}

#[derive(Display, Debug, Serialize, Clone, Copy)]
#[display("{}: {}", date, value)]
pub struct Contribution {
    pub date: Date,
    pub value: u32,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Goal {
    #[serde(skip)]
    pub id: Id,
    pub id_name: GoalNameId,
    pub display_name: GoalNameDisplay,
    pub created_at: Date,
    pub unit: GoalUnit,
    pub frequency: Option<GoalFrequency>,
    pub read_only: bool,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Streak {
    pub length: u32,
    pub periods: GoalPeriod,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
pub struct GoalFrequency {
    pub period: GoalPeriod,
    pub hardcore: bool,
}

#[derive(Deserialize, Serialize, Debug, Clone, Copy, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum GoalActionType {
    Set,       //goal id
    Increment, // goal id
}

#[derive(Display, Debug, Serialize, Clone)]
#[display("{}: {}", contribution, mode)]
pub struct WriteContribution {
    pub contribution: Contribution,
    pub goal: Id,
    pub mode: WriteMode,
}
#[derive(Debug, Clone, Copy, Serialize, Display)]
pub enum WriteMode {
    Insert,
    Overwrite,
    Increment,
}
