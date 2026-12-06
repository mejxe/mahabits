use std::collections::HashMap;

use derive_more::Display;

use crate::dto::{Date, GoalNameDisplay, GoalNameId, GoalUnit, Id, Username};

pub struct User {
    pub username: Username,
}

#[derive(Display)]
#[display("{}: {}", date, contribution)]
pub struct Contribution {
    pub date: Date,
    pub contribution: u32,
}

pub struct Goal {
    pub id: Id,
    pub name_id: GoalNameId,
    pub name_display: GoalNameDisplay,
    pub unit: GoalUnit,
}
