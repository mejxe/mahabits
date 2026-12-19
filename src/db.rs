use sqlx::SqlitePool;

use crate::{
    api::structs::{Contribution, Goal, User},
    dto::{Date, DisplayName, GoalNameDisplay, GoalNameId, GoalUnit, Id, Username},
};

#[derive(Debug, sqlx::FromRow)]
pub struct UserRow {
    pub(crate) id: Id,
    pub(crate) username: Username,
    pub(crate) display_name: DisplayName,
}
#[derive(Debug, sqlx::FromRow)]
pub struct GoalRow {
    pub(crate) id: Id,
    pub(crate) id_name: GoalNameId,
    pub(crate) display_name: GoalNameDisplay,
    pub(crate) unit: GoalUnit,
    pub(crate) user_id: Id,
}
#[derive(Debug, sqlx::FromRow)]
pub struct ContributionRow {
    pub(crate) id: Id,
    pub(crate) date: Date,
    pub(crate) value: u32,
    pub(crate) goal_id: Id,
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
    pub async fn migrate(&self) -> anyhow::Result<()> {
        sqlx::migrate!().run(&self.pool).await?;
        Ok(())
    }
    pub async fn find_user(&self, username: &Username) -> anyhow::Result<Option<UserRow>> {
        Ok(Some(
            sqlx::query_as::<_, UserRow>(
                "SELECT id, username, display_name FROM users WHERE username = ?",
            )
            .bind(username)
            .fetch_one(&self.pool)
            .await?,
        ))
    }
    pub(crate) async fn find_goal(
        &self,
        username: &Username,
        goal: &GoalNameId,
    ) -> anyhow::Result<Option<GoalRow>> {
        Ok(
            Some(sqlx::query_as::<_, GoalRow>(
                "SELECT g.id, g.id_name, g.display_name, unit, g.user_id FROM goals g JOIN users u on g.user_id = u.id WHERE u.username = ? AND g.id_name = ? ",
            )
                .bind(username).bind(goal)
            .fetch_one(&self.pool)
            .await?
            ))
    }

    pub(crate) async fn find_contrib(
        &self,
        goal_id: &Id,
        date: &Date,
    ) -> anyhow::Result<Option<ContributionRow>> {
        Ok(
            Some(sqlx::query_as::<_, ContributionRow>(
                "SELECT c.id, c.date, c.value, c.goal_id FROM contributions c JOIN goals g on g.id = c.goal_id WHERE g.id = ? AND date = ?"
            )
                .bind(goal_id).bind(date)
            .fetch_one(&self.pool)
            .await?
            ))
    }

    /*
     * Returns None if contribution didn't exist & previous ContributionRow
     */
    pub(crate) async fn insert_contribution(
        &self,
        goal: &Goal,
        contribution: &Contribution,
        overwrite: bool,
    ) -> anyhow::Result<Option<ContributionRow>> {
        const INSERT_OR_UPDATE: &str =
            "INSERT INTO contributions (date, value, goal_id) VALUES (?, ?, ?)
     ON CONFLICT (date, goal_id) DO UPDATE SET value = excluded.value";
        const INSERT_OR_SKIP: &str =
            "INSERT INTO contributions (date, value, goal_id) VALUES (?, ?, ?)
     ON CONFLICT (date, goal_id) DO NOTHING";

        let sql = if overwrite {
            INSERT_OR_UPDATE
        } else {
            INSERT_OR_SKIP
        };
        let request = sqlx::query(sql)
            .bind(&contribution.date)
            .bind(&contribution.contribution)
            .bind(&goal.id)
            .execute(&self.pool)
            .await?;

        if request.rows_affected() == 0 {
            return Ok(self.find_contrib(&goal.id, &contribution.date).await?);
        };

        Ok(None)
    }

    pub(crate) async fn get_goals(&self, user: &UserRow) -> anyhow::Result<Vec<GoalRow>> {
        Ok(
            sqlx::query_as::<_, GoalRow>(
                "SELECT id, id_name, display_name, unit, user_id FROM goals g JOIN users u on g.user_id = u.id WHERE u.username = ?",
            )
            .bind(&user.username)
            .fetch_all(&self.pool)
            .await?
        )
    }
}

impl From<GoalRow> for Goal {
    fn from(value: GoalRow) -> Self {
        Self {
            id: value.id,
            name_id: value.id_name,
            name_display: value.display_name,
            unit: value.unit,
        }
    }
}
impl From<UserRow> for User {
    fn from(value: UserRow) -> Self {
        Self {
            username: value.username,
        }
    }
}

impl From<ContributionRow> for Contribution {
    fn from(value: ContributionRow) -> Self {
        Self {
            date: value.date,
            contribution: value.value,
        }
    }
}
