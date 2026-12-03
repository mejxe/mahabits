use std::collections::HashMap;

use crate::dto::{Date, GoalId, GoalName, GoalUnit, Username};

pub struct User {
    username: Username,
    user_goals: Vec<Goal>,
}

impl User {
    pub fn new(username: Username, user_goals: Vec<Goal>) -> Self {
        Self {
            username,
            user_goals,
        }
    }
}

pub struct Contribution {
    date: Date,
    value: u32,
}

pub struct Goal {
    id: GoalId,
    name: GoalName,
    unit: GoalUnit,
    contributions: HashMap<Date, Contribution>,
}

impl Goal {
    pub fn new(id: GoalId, name: GoalName, unit: GoalUnit) -> Self {
        Self {
            id,
            name,
            unit,
            contributions: HashMap::new(),
        }
    }
}
