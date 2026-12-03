use sqlx::SqlitePool;

use crate::{
    api::structs::User,
    dto::{Date, Username},
};

#[derive(Debug, sqlx::FromRow)]
pub struct UserRow {
    pub(crate) id: i64,
    pub(crate) username: String,
    pub(crate) display_name: String,
}
#[derive(Debug, sqlx::FromRow)]
pub struct GoalRow {
    pub(crate) id: i64,
    pub(crate) id_name: String,
    pub(crate) display_name: String,
    pub(crate) unit_id: String,
    pub(crate) user_id: i64,
}
#[derive(Debug, sqlx::FromRow)]
pub struct UnitRow {
    pub(crate) id: i64,
    pub(crate) goal_id: i64,
    pub(crate) goal_unit: String,
}
#[derive(Debug, sqlx::FromRow)]
pub struct ContributionRow {
    pub(crate) id: i64,
    pub(crate) date: Date,
    pub(crate) contribution: u32,
}
#[derive(Debug, Clone)]
pub struct Db {
    pool: SqlitePool,
}

impl Db {
    pub async fn try_create() -> anyhow::Result<Db> {
        let pool = SqlitePool::connect("sqlite://data.db?mode=rwc").await?;
        Ok(Self { pool })
    }
    pub async fn find_user(&self, username: &Username) -> anyhow::Result<Option<UserRow>> {
        Ok(Some(
            sqlx::query_as::<_, UserRow>("SELECT id, username, FROM users WHERE username = ?")
                .bind(username)
                .fetch_one(&self.pool)
                .await?,
        ))
    }

    pub(crate) async fn get_goals(&self, user: &UserRow) -> anyhow::Result<Vec<GoalRow>> {
        Ok(
            sqlx::query_as::<_, GoalRow>(
                "SELECT id, goal_name, unit_id FROM goals g JOIN users u on g.user_id = u.id WHERE u.username = ?",
            )
            .bind(&user.username)
            .fetch_all(&self.pool)
            .await?
        )
    }
}
