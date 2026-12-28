use std::collections::HashMap;

use derive_more::Display;
use serde::{Deserialize, Serialize};

use crate::dto::{Date, DisplayName, GoalNameDisplay, GoalNameId, GoalUnit, Id, Username};

#[derive(Debug)]
pub struct User {
    pub id: Id,
    pub username: Username,
    pub display_name: DisplayName,
    pub created_at: Date,
}

#[derive(Display, Debug, Serialize)]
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
}

#[derive(Serialize, Debug)]
pub enum GoalBehaviour {
    Set(Vec<GoalNameId>),
    Increment(Vec<GoalNameId>),
    Daily(GoalBehaviourHardcore),
    Weekly(GoalBehaviourHardcore),
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GoalBehaviourHardcore {
    hardcore: bool,
}
