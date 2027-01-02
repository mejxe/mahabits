use sqlx::{SqliteConnection, SqlitePool};

use crate::{
    api::EncryptedApiKey,
    dto::{Date, DisplayName, GoalNameDisplay, GoalNameId, GoalPeriod, GoalUnit, Id, Username},
    structs::{
        Contribution, Goal, GoalActionType, GoalFrequency, User, WriteContribution, WriteMode,
    },
};
#[cfg(debug_assertions)]
const DEF_DB_FILE: &str = "dev.db";

#[cfg(not(debug_assertions))]
const DEF_DB_FILE: &str = "data.db";

#[derive(thiserror::Error, Debug)]
pub enum DbError {
    #[error("SQL generic error")]
    SQLGenericError(#[from] sqlx::Error),
    #[error("User's unique constrain was violated")]
    UserUniqueConstraintViolated,
    #[error("Goal's unique constrain was violated")]
    GoalUniqueConstraintViolated,
    #[error("Action's unique constrain was violated")]
    GoalActionUniqueConstraintViolated,
    #[error("Goal action not found")]
    GoalActionNotFound,
    #[error("User not found")]
    UserNotFound,
    #[error("Contribution already exists")]
    ContributionAlreadyExists(Contribution),
    #[error("Contribution write failed")]
    ContributionWriteFailed(WriteContribution),
    #[error("No matching data was found")]
    DataNotFound,
}

#[derive(thiserror::Error, Debug)]
#[error("{source}")]
pub struct WriteError {
    pub goal: Id,
    pub source: DbError,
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
pub struct ActionTargetRow {
    #[sqlx(flatten)]
    pub(crate) goal: GoalRow,
    pub(crate) kind: GoalActionType,
}

#[derive(Debug, Clone)]
pub struct Db {
    pool: SqlitePool,
}

impl Db {
    pub async fn try_create() -> anyhow::Result<Db> {
        let url = std::env::var("MAHABITS_DB").unwrap_or_else(|_| DEF_DB_FILE.to_string());
        let pool = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", url)).await?;
        Ok(Self { pool })
    }
    #[cfg(test)]
    pub(crate) fn from_pool(pool: SqlitePool) -> Db {
        Self { pool }
    }
    #[cfg(debug_assertions)]
    pub async fn seed(&self) -> anyhow::Result<()> {
        let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await?;
        if users > 0 {
            return Ok(());
        }
        let mut tx = self.pool.begin().await?;
        for sql in [
            include_str!("../seeds/01_mejxe.sql"),
            include_str!("../seeds/02_test_users.sql"),
            include_str!("../seeds/03_test_actions.sql"),
        ] {
            sqlx::raw_sql(sql).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(())
    }
    pub async fn migrate(&self) -> anyhow::Result<()> {
        sqlx::migrate!().run(&self.pool).await?;
        Ok(())
    }
    pub async fn apply_writes(
        &self,
        actions: Vec<WriteContribution>,
    ) -> Result<Vec<WriteError>, DbError> {
        let mut tx = self.pool.begin().await?;
        let mut failed = vec![];
        for action in actions {
            let goal = action.goal;
            if let Err(source) = Db::write_contribution(&mut tx, action).await {
                tracing::warn!("write failed for goal {goal}: {source:?}");
                failed.push(WriteError { goal, source });
            }
        }
        tx.commit().await?;
        Ok(failed)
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
    pub(crate) async fn get_action_targets(
        &self,
        goal_id: &Id,
    ) -> Result<Vec<(Goal, GoalActionType)>, DbError> {
        Ok(sqlx::query_as::<_, ActionTargetRow>(
        "SELECT g.id, g.id_name, g.display_name, g.unit, g.user_id, g.created_at, g.frequency AS period, g.hardcore, g.read_only, ga.kind FROM goal_actions ga JOIN goals g ON g.id = ga.action_goal_id WHERE ga.goal_id = ?",
    )
    .bind(goal_id)
    .fetch_all(&self.pool)
    .await?
    .into_iter()
    .map(|row| (Goal::from(row.goal), row.kind))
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
            .bind(username)
            .bind(display_name)
            .bind(api_key)
            .bind(date)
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
                .bind(name_id)
                .bind(name_display).bind(unit).bind(user_id).bind(date).bind(false).bind(period).bind(hardcore)
                .execute(&self.pool)
                .await?;

        if request.rows_affected() == 0 {
            return Err(DbError::GoalUniqueConstraintViolated);
        }
        Ok(())
    }
    pub(crate) async fn create_goal_action(
        &self,
        main_goal_id: &Id,
        side_ids: Vec<Id>,
        kind: GoalActionType,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        for side_id in side_ids {
            let request = sqlx::query("INSERT INTO goal_actions(goal_id, action_goal_id, kind) VALUES (?, ?, ?) ON CONFLICT DO NOTHING")
                .bind(main_goal_id)
                .bind(side_id)
                .bind(kind)
                .execute(&mut *tx)
                .await?;
            if request.rows_affected() == 0 {
                return Err(DbError::GoalActionUniqueConstraintViolated);
            }
        }
        tx.commit().await?;
        Ok(())
    }
    pub(crate) async fn remove_goal_action(
        &self,
        main_goal_id: &Id,
        side_id: &Id,
    ) -> Result<(), DbError> {
        let request =
            sqlx::query("DELETE FROM goal_actions WHERE goal_id = ? AND action_goal_id = ?")
                .bind(main_goal_id)
                .bind(side_id)
                .execute(&self.pool)
                .await?;

        if request.rows_affected() == 0 {
            return Err(DbError::GoalActionNotFound);
        }
        Ok(())
    }
    pub(crate) async fn remove_user(&self, user_id: &Id) -> Result<(), DbError> {
        let request = sqlx::query("DELETE FROM users WHERE id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if request.rows_affected() == 0 {
            return Err(DbError::UserNotFound);
        }
        Ok(())
    }
    pub(crate) async fn get_goal_contribution_sum(&self, goal_id: &Id) -> Result<u64, DbError> {
        let request = sqlx::query_scalar("SELECT SUM(value) FROM goals g INNER JOIN contributions c on g.id = c.goal_id WHERE g.id = ?").bind(goal_id).fetch_one(&self.pool).await?;
        Ok(request)
    }
    pub(crate) async fn verify_api_key(
        &self,
        username: &Username,
        key: &EncryptedApiKey,
    ) -> Result<User, DbError> {
        let request = sqlx::query_as::<_, UserRow>("SELECT id, username, display_name, api_key, created_at FROM users u where u.username = ? AND u.api_key = ?")
            .bind(username)
            .bind(key)
            .fetch_optional(&self.pool).await?;

        request.map(User::from).ok_or_else(|| {
            tracing::error!("API Key {} not correct for the user {}.", key, username);
            DbError::DataNotFound
        })
    }
    async fn write_contribution(
        tx: &mut SqliteConnection,
        write: WriteContribution,
    ) -> Result<(), DbError> {
        let sql = write.mode.get_sql();
        let request = sqlx::query(sql)
            .bind(write.contribution.date)
            .bind(write.contribution.value)
            .bind(write.goal)
            .execute(&mut *tx)
            .await?;

        if request.rows_affected() == 0 {
            match write.mode {
                WriteMode::Overwrite | WriteMode::Increment => {
                    return Err(DbError::ContributionWriteFailed(write));
                }
                WriteMode::Insert => {
                    let contrib =
                        Db::find_contrib_with_conn(tx, &write.goal, &write.contribution.date)
                            .await?
                            .unwrap();
                    return Err(DbError::ContributionAlreadyExists(contrib));
                }
            }
        }
        Ok(())
    }
    async fn find_contrib_with_conn(
        conn: &mut SqliteConnection,
        goal_id: &Id,
        date: &Date,
    ) -> Result<Option<Contribution>, DbError> {
        Ok(
            sqlx::query_as::<_, ContributionRow>(
                "SELECT c.id, c.date, c.value, c.goal_id FROM contributions c JOIN goals g on g.id = c.goal_id WHERE g.id = ? AND date = ?"
            )
                .bind(goal_id).bind(date)
            .fetch_optional(conn)
                .await?.map(Contribution::from)
            )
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

impl From<GoalActionType> for WriteMode {
    fn from(value: GoalActionType) -> Self {
        match value {
            GoalActionType::Increment => Self::Increment,
            GoalActionType::Set => Self::Insert,
        }
    }
}

impl WriteMode {
    fn get_sql(&self) -> &'static str {
        match *self {
            Self::Increment => {
                "INSERT INTO contributions (date, value, goal_id) VALUES (?, ?, ?) ON CONFLICT (date, goal_id) DO UPDATE SET value = value + excluded.value RETURNING value"
            }
            Self::Overwrite => {
                "INSERT INTO contributions (date, value, goal_id) VALUES (?, ?, ?) ON CONFLICT (date, goal_id) DO UPDATE SET value = excluded.value"
            }
            Self::Insert => {
                "INSERT INTO contributions (date, value, goal_id) VALUES (?, ?, ?) ON CONFLICT (date, goal_id) DO NOTHING"
            }
        }
    }
    pub fn mode_from_overwrite(overwrite: bool) -> WriteMode {
        if overwrite {
            WriteMode::Overwrite
        } else {
            WriteMode::Insert
        }
    }
}

#[cfg(test)]
mod tests;
