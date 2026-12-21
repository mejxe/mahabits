use std::collections::HashMap;

use derive_more::Display;
use serde::Serialize;

use crate::dto::{Date, DisplayName, GoalNameDisplay, GoalNameId, GoalUnit, Id, Username};

#[derive(Debug)]
pub struct User {
    pub id: Id,
    pub username: Username,
    pub display_name: DisplayName,
}

#[derive(Display, Debug)]
#[display("{}: {}", date, contribution)]
pub struct Contribution {
    pub date: Date,
    pub contribution: u32,
}

#[derive(Serialize)]
pub struct Goal {
    #[serde(skip)]
    pub id: Id,
    #[serde(rename = "nameId")]
    pub name_id: GoalNameId,
    #[serde(rename = "nameDisplay")]
    pub name_display: GoalNameDisplay,
    #[serde(rename = "createdAt")]
    pub created_at: Date,
    #[serde(rename = "unit")]
    pub unit: GoalUnit,
}
