use sqlx::SqlitePool;

use crate::{
    api::EncryptedApiKey,
    dto::{Date, DisplayName, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Id, Username},
    structs::{Contribution, Goal, GoalAction, GoalFrequency, User},
};
#[derive(thiserror::Error, Debug)]
pub enum DbError {
    #[error("SQL generic error")]
    SQLGenericError(#[from] sqlx::Error),
    #[error("User's unique constrain was violated")]
    UserUniqueConstraintViolated,
    #[error("Goal's unique constrain was violated")]
    GoalUniqueConstraintViolated,
    #[error("Contribution already exists")]
    ContributionAlreadyExists(Contribution),
    #[error("No matching data was found")]
    DataNotFound,
}

#[derive(Debug, sqlx::FromRow)]
pub struct UserRow {
    pub(crate) id: Id,
    pub(crate) username: Username,
    pub(crate) display_name: DisplayName,
    pub(crate) api_key: EncryptedApiKey,
    pub(crate) created_at: Date,
}
#[derive(Debug, sqlx::FromRow)]
pub struct GoalRow {
    pub(crate) id: Id,
    pub(crate) id_name: GoalNameId,
    pub(crate) display_name: GoalNameDisplay,
    pub(crate) unit: GoalUnit,
    pub(crate) created_at: Date,
    pub(crate) user_id: Id,
    pub(crate) period: Option<GoalPeriod>,
    pub(crate) hardcore: bool,
    pub(crate) read_only: bool,
}
#[derive(Debug, sqlx::FromRow)]
pub struct ContributionRow {
    pub(crate) id: Id,
    pub(crate) date: Date,
    pub(crate) value: u32,
    pub(crate) goal_id: Id,
}
#[derive(Debug, sqlx::FromRow)]
pub struct GoalActionRow {
    pub(crate) goal_id: Id,
    pub(crate) kind: String,
    pub(crate) config: String,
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
    #[cfg(test)]
    pub(crate) fn from_pool(pool: SqlitePool) -> Db {
        Self { pool }
    }
    pub async fn migrate(&self) -> anyhow::Result<()> {
        sqlx::migrate!().run(&self.pool).await?;
        Ok(())
    }
    pub async fn find_user(&self, username: &Username) -> anyhow::Result<Option<User>> {
        Ok(sqlx::query_as::<_, UserRow>(
            "SELECT id, username, display_name, api_key, created_at FROM users WHERE username = ?",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?
        .map(User::from))
    }
    pub(crate) async fn find_goal(
        &self,
        username: &Username,
        goal: &GoalNameId,
    ) -> anyhow::Result<Option<Goal>> {
        Ok(
            sqlx::query_as::<_, GoalRow>(
                "SELECT g.id, g.id_name, g.display_name, g.unit, g.user_id, g.created_at, g.frequency AS period, g.hardcore, g.read_only FROM goals g JOIN users u on g.user_id = u.id WHERE u.username = ? AND g.id_name = ? ",
            )
                .bind(username).bind(goal)
            .fetch_optional(&self.pool)
                .await?.map(Goal::from)
            )
    }
    pub(crate) async fn get_goals(&self, username: &Username) -> anyhow::Result<Vec<Goal>> {
        Ok(
            sqlx::query_as::<_, GoalRow>(
                "SELECT g.id, g.id_name, g.display_name, g.unit, g.user_id, g.created_at, g.frequency AS period, g.hardcore, g.read_only FROM goals g JOIN users u on g.user_id = u.id WHERE u.username = ?",
            )
                .bind(username)
            .fetch_all(&self.pool)
                .await?.into_iter().map(Goal::from).collect()
            )
    }

    pub(crate) async fn find_contrib(
        &self,
        goal_id: &Id,
        date: &Date,
    ) -> Result<Option<Contribution>, DbError> {
        Ok(
            sqlx::query_as::<_, ContributionRow>(
                "SELECT c.id, c.date, c.value, c.goal_id FROM contributions c JOIN goals g on g.id = c.goal_id WHERE g.id = ? AND date = ?"
            )
                .bind(goal_id).bind(date)
            .fetch_optional(&self.pool)
                .await?.map(Contribution::from)
            )
    }

    pub(crate) async fn get_all_contribs(&self, goal_id: &Id) -> anyhow::Result<Vec<Contribution>> {
        Ok(
            sqlx::query_as::<_, ContributionRow>(
                "SELECT c.id, c.date, c.value, c.goal_id FROM contributions c JOIN goals g on g.id = c.goal_id WHERE g.id = ?"
            )
                .bind(goal_id)
            .fetch_all(&self.pool)
                .await?.into_iter().map(Contribution::from).collect()
            )
    }

    pub(crate) async fn insert_contribution(
        &self,
        goal_id: &Id,
        contribution: &Contribution,
        overwrite: bool,
    ) -> Result<(), DbError> {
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
            .bind(&contribution.value)
            .bind(&goal_id)
            .execute(&self.pool)
            .await?;

        if request.rows_affected() == 0 {
            return Err(DbError::ContributionAlreadyExists(
                self.find_contrib(&goal_id, &contribution.date)
                    .await?
                    .expect("Has to exist"),
            ));
        };

        Ok(())
    }
    pub(crate) async fn increment_contribution(
        &self,
        goal_id: &Id,
        contribution: &Contribution,
    ) -> Result<Contribution, DbError> {
        let sql: &str = "INSERT INTO contributions (date, value, goal_id) VALUES (?, ?, ?)
     ON CONFLICT (date, goal_id) DO UPDATE SET value = value + excluded.value RETURNING value";

        let request = sqlx::query_scalar(sql)
            .bind(&contribution.date)
            .bind(&contribution.value)
            .bind(&goal_id)
            .fetch_one(&self.pool)
            .await?;

        Ok(Contribution {
            date: contribution.date,
            value: request,
        })
    }
    pub(crate) async fn get_goal_behaviours(
        &self,
        goal_id: &Id,
    ) -> anyhow::Result<Vec<GoalAction>> {
        Ok(sqlx::query_as::<_, GoalActionRow>(
            "SELECT goal_id, kind, config FROM goal_behaviours gb WHERE goal_id = ?",
        )
        .bind(goal_id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .filter_map(|bh_row| Some(GoalAction::try_from(bh_row).ok()?))
        .collect())
    }

    pub(crate) async fn create_user(
        &self,
        username: &Username,
        display_name: &DisplayName,
        api_key: &EncryptedApiKey,
        date: &Date,
    ) -> Result<(), DbError> {
        let request = sqlx::query("INSERT INTO users(username, display_name, api_key, created_at) VALUES (?, ?, ?, ?) ON CONFLICT (username) DO NOTHING")
            .bind(&username)
            .bind(&display_name)
            .bind(&api_key)
            .bind(&date)
            .execute(&self.pool)
            .await?;
        if request.rows_affected() == 0 {
            return Err(DbError::UserUniqueConstraintViolated);
        }
        Ok(())
    }
    pub(crate) async fn create_goal(
        &self,
        name_id: &GoalNameId,
        name_display: &GoalNameDisplay,
        unit: &GoalUnit,
        user_id: &Id,
        date: &Date,
        period: Option<GoalPeriod>,
        hardcore: bool,
    ) -> Result<(), DbError> {
        let request =
            sqlx::query("INSERT INTO goals(id_name, display_name, unit, user_id, created_at, read_only, frequency, hardcore) VALUES (?, ?, ?, ?, ?, ?, ? ,?) ON CONFLICT (id_name, user_id) DO NOTHING")
                .bind(&name_id)
                .bind(&name_display).bind(&unit).bind(&user_id).bind(&date).bind(false).bind(&period).bind(&hardcore)
                .execute(&self.pool)
                .await?;

        if request.rows_affected() == 0 {
            return Err(DbError::GoalUniqueConstraintViolated);
        }
        Ok(())
    }
    pub(crate) async fn get_goal_contribution_sum(&self, goal_id: &Id) -> Result<u64, DbError> {
        let request = sqlx::query_scalar("SELECT SUM(value) FROM goals g INNER JOIN contributions c on g.id = c.goal_id WHERE g.id = ?").bind(&goal_id).fetch_one(&self.pool).await?;
        Ok(request)
    }
    pub(crate) async fn verify_api_key(
        &self,
        username: &Username,
        key: &EncryptedApiKey,
    ) -> Result<User, DbError> {
        let request = sqlx::query_as::<_, UserRow>("SELECT id, username, display_name, api_key, created_at FROM users u where u.username = ? AND u.api_key = ?")
            .bind(&username)
            .bind(&key)
            .fetch_optional(&self.pool).await?;

        request.map(User::from).ok_or_else(|| {
            tracing::error!("API Key {} not correct for the user {}.", key, username);
            DbError::DataNotFound
        })
    }
}

impl From<GoalRow> for Goal {
    fn from(value: GoalRow) -> Self {
        Self {
            id: value.id,
            id_name: value.id_name,
            display_name: value.display_name,
            unit: value.unit,
            created_at: value.created_at,
            frequency: value.period.map(|period| GoalFrequency {
                period,
                hardcore: value.hardcore,
            }),
            read_only: value.read_only,
        }
    }
}
impl From<UserRow> for User {
    fn from(value: UserRow) -> Self {
        Self {
            id: value.id,
            username: value.username,
            display_name: value.display_name,
            created_at: value.created_at,
        }
    }
}

impl From<ContributionRow> for Contribution {
    fn from(value: ContributionRow) -> Self {
        Self {
            date: value.date,
            value: value.value,
        }
    }
}
impl TryFrom<GoalActionRow> for GoalAction {
    type Error = anyhow::Error;
    fn try_from(value: GoalActionRow) -> Result<Self, Self::Error> {
        Ok(match value.kind.as_str() {
            "set" => GoalAction::Set(serde_json::from_str(&value.config)?),
            "increment" => GoalAction::Increment(serde_json::from_str(&value.config)?),
            _other => anyhow::bail!("Goal behaviour mismatch"),
        })
    }
}

#[cfg(test)]
mod tests;
