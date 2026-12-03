use std::collections::HashMap;

use anyhow::bail;
use axum::extract::{Path, Query, State};

use super::structs::*;
use crate::{
    AppState,
    db::{Db, GoalRow},
    dto::{
        Date, GoalContribution, GoalDetails, GoalId, GoalName, GoalUnit, UserGoalPath, Username,
    },
};

pub async fn req_get_goal_summary(p: Path<UserGoalPath>) -> String {
    let Path(path) = p;
    format!("username: {} graph: {}", path.username, path.goal)
}

#[axum::debug_handler]
pub async fn req_post_goal_contribution(
    p: Path<UserGoalPath>,
    q: Query<GoalContribution>,
    s: State<AppState>,
) -> String {
    let Path(path) = p;
    let Query(data) = q;
    let State(state) = s;
    // Map USER -> Check user has goal -> update goal -> return response

    let user: User = map_user(path.username, &state.db).await?;
    let mut goal: Goal = map_goal(&user, path.goal, &state.db);
    let update_response: String = update_goal(&user, &mut goal);
    update_response
    // format!(
    //     "goal: {} user: {} | contribution: {} date: {}",
    //     path.goal, path.username, data.contribution, data.date
    // )
}

async fn map_user(username: Username, db: &Db) -> anyhow::Result<User> {
    if let Some(user_row) = db.find_user(&username).await? {
        let goal_rows: Vec<GoalRow> = db.get_goals(&user_row).await?;
        let goals: Vec<Goal> = assign_goals(goal_rows);
        Ok(User::new(user_row.username, goals_rows))
    }
    todo!();
}

fn assign_goals(goal_rows: Vec<GoalRow>) -> Vec<Goal> {
    goal_rows.into_iter().map(|goal_row| {
        Goal::new(
            dto::GoalId(goal_row.id_name),
            dto::GoalName(goal_row.display_name),
            dto::GoalUnit(goal_row.unit_id),
        )
        todo!("Dodac konstruktory dto");
    })
}

fn map_goal(user: &User, goal: GoalId, db: &Db) -> Goal {
    todo!()
}

fn update_goal(user: &User, goal: &mut Goal) -> String {
    todo!()
}

async fn handle_set_contribution(user: User, goal: Goal, contribution: Contribution) {
    todo!();
}
