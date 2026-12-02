use axum::extract::{Path, Query};

use crate::dto::{GoalContribution, GoalDetails, UserGoalPath};

pub async fn get_goal_summary(p: Path<UserGoalPath>) -> String {
    let Path(path) = p;
    format!("username: {} graph: {}", path.username, path.goal)
}

pub async fn post_goal_contribution(p: Path<UserGoalPath>, q: Query<GoalContribution>) -> String {
    let Path(path) = p;
    let Query(data) = q;
    format!(
        "graph: {} | contribution: {} date: {}",
        path.goal, data.contribution, data.date
    )
}
