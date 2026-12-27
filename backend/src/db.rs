use sqlx::SqlitePool;

use crate::{
    api::{
        EncryptedApiKey,
        structs::{Contribution, Goal, User},
    },
    dto::{ApiKey, Date, DisplayName, GoalNameDisplay, GoalNameId, GoalUnit, Id, Username},
};
#[derive(thiserror::Error, Debug)]
pub enum DbError {
    #[error("SQL generic error")]
    SQLGenericError(#[from] sqlx::Error),
    #[error("User's unique constrain was violated")]
    UserUniqueConstraintViolated,
    #[error("Goal's unique constrain was violated")]
    GoalUniqueConstraintViolated,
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
        Ok(sqlx::query_as::<_, UserRow>(
            "SELECT id, username, display_name, api_key, created_at FROM users WHERE username = ?",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?)
    }
    pub(crate) async fn find_goal(
        &self,
        username: &Username,
        goal: &GoalNameId,
    ) -> anyhow::Result<Option<GoalRow>> {
        Ok(
            sqlx::query_as::<_, GoalRow>(
                "SELECT g.id, g.id_name, g.display_name, unit, g.user_id, g.created_at FROM goals g JOIN users u on g.user_id = u.id WHERE u.username = ? AND g.id_name = ? ",
            )
                .bind(username).bind(goal)
            .fetch_optional(&self.pool)
            .await?
            )
    }
    pub(crate) async fn get_goals(&self, username: &Username) -> anyhow::Result<Vec<GoalRow>> {
        Ok(
            sqlx::query_as::<_, GoalRow>(
                "SELECT g.id, g.id_name, g.display_name, unit, g.user_id, g.created_at FROM goals g JOIN users u on g.user_id = u.id WHERE u.username = ?",
            )
                .bind(username)
            .fetch_all(&self.pool)
            .await?
            )
    }

    pub(crate) async fn find_contrib(
        &self,
        goal_id: &Id,
        date: &Date,
    ) -> anyhow::Result<Option<ContributionRow>> {
        Ok(
            sqlx::query_as::<_, ContributionRow>(
                "SELECT c.id, c.date, c.value, c.goal_id FROM contributions c JOIN goals g on g.id = c.goal_id WHERE g.id = ? AND date = ?"
            )
                .bind(goal_id).bind(date)
            .fetch_optional(&self.pool)
            .await?
            )
    }

    pub(crate) async fn get_all_contribs(
        &self,
        goal_id: &Id,
    ) -> anyhow::Result<Vec<ContributionRow>> {
        Ok(
            sqlx::query_as::<_, ContributionRow>(
                "SELECT c.id, c.date, c.value, c.goal_id FROM contributions c JOIN goals g on g.id = c.goal_id WHERE g.id = ?"
            )
                .bind(goal_id)
            .fetch_all(&self.pool)
            .await?
            )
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
            .bind(&contribution.value)
            .bind(&goal.id)
            .execute(&self.pool)
            .await?;

        if request.rows_affected() == 0 {
            return Ok(self.find_contrib(&goal.id, &contribution.date).await?);
        };

        Ok(None)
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
    ) -> Result<(), DbError> {
        let request =
            sqlx::query("INSERT INTO goals(id_name, display_name, unit, user_id, created_at) VALUES (?, ?, ?, ?, ?) ON CONFLICT (id_name, user_id) DO NOTHING")
                .bind(&name_id)
                .bind(&name_display).bind(&unit).bind(&user_id).bind(&date)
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
    ) -> Result<UserRow, DbError> {
        let request = sqlx::query_as::<_, UserRow>("SELECT id, username, display_name, api_key, created_at FROM users u where u.username = ? AND u.api_key = ?")
            .bind(&username)
            .bind(&key)
            .fetch_optional(&self.pool).await?;

        if let Some(user) = request {
            return Ok(user);
        } else {
            tracing::error!("API Key {} not correct for the user {}.", key, username);
            return Err(DbError::DataNotFound);
        };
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

#[cfg(test)]
mod tests {
    use super::*;

    // Helpers

    fn username(value: &str) -> Username {
        Username::try_new(value.to_string()).unwrap()
    }
    fn goal_name(value: &str) -> GoalNameId {
        GoalNameId::try_new(value.to_string()).unwrap()
    }
    fn date(value: &str) -> Date {
        Date::try_new(value.to_string()).unwrap()
    }
    // The inner field is private, so the key is built through Deserialize.
    fn api_key(byte: u8) -> EncryptedApiKey {
        serde_json::from_value(serde_json::json!(vec![byte; 32])).unwrap()
    }
    fn contribution(day: &str, value: u32) -> Contribution {
        Contribution {
            date: date(day),
            value,
        }
    }

    async fn add_user(db: &Db, name: &str, key: u8) -> UserRow {
        let display_name = DisplayName::try_new(format!("{name} display")).unwrap();
        db.create_user(
            &username(name),
            &display_name,
            &api_key(key),
            &date("20260101"),
        )
        .await
        .unwrap();
        db.find_user(&username(name)).await.unwrap().unwrap()
    }
    async fn try_add_goal(db: &Db, user: &UserRow, name: &str) -> Result<(), DbError> {
        db.create_goal(
            &goal_name(name),
            &GoalNameDisplay::try_new(format!("{name} display")).unwrap(),
            &GoalUnit::try_new("pages".to_string()).unwrap(),
            &user.id,
            &date("20260101"),
        )
        .await
    }
    async fn add_goal(db: &Db, user: &UserRow, name: &str) -> Goal {
        try_add_goal(db, user, name).await.unwrap();
        db.find_goal(&user.username, &goal_name(name))
            .await
            .unwrap()
            .unwrap()
            .into()
    }

    // Users

    #[sqlx::test]
    async fn creates_and_finds_user(pool: SqlitePool) {
        let db = Db { pool };
        let user = add_user(&db, "alice", 1).await;

        assert_eq!(user.username.to_string(), "alice");
        assert_eq!(user.display_name.to_string(), "alice display");
        assert_eq!(user.api_key.to_string(), api_key(1).to_string());
        assert_eq!(user.created_at.to_string(), date("20260101").to_string());
    }

    #[sqlx::test]
    async fn missing_user_is_none(pool: SqlitePool) {
        let db = Db { pool };
        assert!(db.find_user(&username("nobody")).await.unwrap().is_none());
    }

    #[sqlx::test]
    async fn duplicate_username_is_rejected(pool: SqlitePool) {
        let db = Db { pool };
        let user = add_user(&db, "alice", 1).await;

        let result = db
            .create_user(
                &user.username,
                &user.display_name,
                &api_key(2),
                &date("20260101"),
            )
            .await;
        assert!(matches!(result, Err(DbError::UserUniqueConstraintViolated)));
    }

    #[sqlx::test]
    async fn api_key_works_only_for_its_owner(pool: SqlitePool) {
        let db = Db { pool };
        let alice = add_user(&db, "alice", 1).await;
        add_user(&db, "bob", 2).await;

        let verified = db.verify_api_key(&alice.username, &api_key(1)).await;
        assert_eq!(verified.unwrap().username.to_string(), "alice");

        let bobs_key = db.verify_api_key(&alice.username, &api_key(2)).await;
        assert!(matches!(bobs_key, Err(DbError::DataNotFound)));
    }

    // Goals

    #[sqlx::test]
    async fn creates_and_finds_goal(pool: SqlitePool) {
        let db = Db { pool };
        let user = add_user(&db, "alice", 1).await;
        let goal = add_goal(&db, &user, "reading").await;

        assert_eq!(goal.id_name.to_string(), "reading");
        assert_eq!(goal.display_name.to_string(), "reading display");
        assert_eq!(goal.unit.to_string(), "pages");
        assert_eq!(goal.created_at.to_string(), date("20260101").to_string());
    }

    #[sqlx::test]
    async fn goal_name_is_unique_per_user(pool: SqlitePool) {
        let db = Db { pool };
        let alice = add_user(&db, "alice", 1).await;
        let bob = add_user(&db, "bob", 2).await;
        add_goal(&db, &alice, "reading").await;

        let duplicate = try_add_goal(&db, &alice, "reading").await;
        assert!(matches!(
            duplicate,
            Err(DbError::GoalUniqueConstraintViolated)
        ));
        assert!(try_add_goal(&db, &bob, "reading").await.is_ok());
    }

    #[sqlx::test]
    async fn get_goals_returns_only_own_goals(pool: SqlitePool) {
        let db = Db { pool };
        let alice = add_user(&db, "alice", 1).await;
        let bob = add_user(&db, "bob", 2).await;
        add_goal(&db, &alice, "reading").await;
        add_goal(&db, &alice, "running").await;
        add_goal(&db, &bob, "chess").await;

        let mut names: Vec<String> = db
            .get_goals(&alice.username)
            .await
            .unwrap()
            .iter()
            .map(|goal| goal.id_name.to_string())
            .collect();
        names.sort();
        assert_eq!(names, ["reading", "running"]);
    }

    // Contributions

    #[sqlx::test]
    async fn inserts_and_finds_contribution(pool: SqlitePool) {
        let db = Db { pool };
        let user = add_user(&db, "alice", 1).await;
        let goal = add_goal(&db, &user, "reading").await;

        let previous = db
            .insert_contribution(&goal, &contribution("20260102", 3), false)
            .await
            .unwrap();
        assert!(previous.is_none());

        let found = db.find_contrib(&goal.id, &date("20260102")).await.unwrap();
        assert_eq!(found.unwrap().value, 3);
        let other_day = db.find_contrib(&goal.id, &date("20260103")).await.unwrap();
        assert!(other_day.is_none());
    }

    #[sqlx::test]
    async fn insert_without_overwrite_keeps_old_value(pool: SqlitePool) {
        let db = Db { pool };
        let user = add_user(&db, "alice", 1).await;
        let goal = add_goal(&db, &user, "reading").await;
        let day = "20260102";
        db.insert_contribution(&goal, &contribution(day, 3), false)
            .await
            .unwrap();

        let existing = db
            .insert_contribution(&goal, &contribution(day, 5), false)
            .await
            .unwrap();
        assert_eq!(existing.unwrap().value, 3);

        let stored = db.find_contrib(&goal.id, &date(day)).await.unwrap();
        assert_eq!(stored.unwrap().value, 3);
    }

    #[sqlx::test]
    async fn insert_with_overwrite_replaces_value(pool: SqlitePool) {
        let db = Db { pool };
        let user = add_user(&db, "alice", 1).await;
        let goal = add_goal(&db, &user, "reading").await;
        let day = "20260102";
        db.insert_contribution(&goal, &contribution(day, 3), false)
            .await
            .unwrap();

        db.insert_contribution(&goal, &contribution(day, 5), true)
            .await
            .unwrap();

        let stored = db.find_contrib(&goal.id, &date(day)).await.unwrap();
        assert_eq!(stored.unwrap().value, 5);
    }

    #[sqlx::test]
    async fn sum_counts_only_given_goal(pool: SqlitePool) {
        let db = Db { pool };
        let user = add_user(&db, "alice", 1).await;
        let reading = add_goal(&db, &user, "reading").await;
        let running = add_goal(&db, &user, "running").await;
        assert_eq!(db.get_goal_contribution_sum(&reading.id).await.unwrap(), 0);

        for (goal, day, value) in [
            (&reading, "20260102", 3),
            (&reading, "20260103", 4),
            (&running, "20260102", 10),
        ] {
            db.insert_contribution(goal, &contribution(day, value), false)
                .await
                .unwrap();
        }

        assert_eq!(db.get_goal_contribution_sum(&reading.id).await.unwrap(), 7);
    }
}
