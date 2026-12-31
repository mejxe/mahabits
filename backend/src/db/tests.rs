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

async fn add_user(db: &Db, name: &str, key: u8) -> User {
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
async fn try_add_goal(db: &Db, user: &User, name: &str) -> Result<(), DbError> {
    db.create_goal(
        &goal_name(name),
        &GoalNameDisplay::try_new(format!("{name} display")).unwrap(),
        &GoalUnit::try_new("pages".to_string()).unwrap(),
        &user.id,
        &date("20260101"),
        None,
        false,
    )
    .await
}
async fn add_goal(db: &Db, user: &User, name: &str) -> Goal {
    try_add_goal(db, user, name).await.unwrap();
    db.find_goal(&user.username, &goal_name(name))
        .await
        .unwrap()
        .unwrap()
}

/// Single write, without the error collecting done by `apply_writes`.
async fn write(
    db: &Db,
    goal: &Goal,
    contribution: Contribution,
    mode: WriteMode,
) -> Result<(), DbError> {
    let mut conn = db.pool.acquire().await?;
    let write = WriteContribution {
        contribution,
        goal: goal.id,
        mode,
    };
    Db::write_contribution(&mut conn, write).await
}

// Users

#[sqlx::test]
async fn creates_and_finds_user(pool: SqlitePool) {
    let db = Db { pool };
    let user = add_user(&db, "alice", 1).await;

    assert_eq!(user.username.to_string(), "alice");
    assert_eq!(user.display_name.to_string(), "alice display");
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

    write(&db, &goal, contribution("20260102", 3), WriteMode::Insert)
        .await
        .unwrap();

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
    write(&db, &goal, contribution(day, 3), WriteMode::Insert)
        .await
        .unwrap();

    let result = write(&db, &goal, contribution(day, 5), WriteMode::Insert).await;
    assert!(matches!(
        result,
        Err(DbError::ContributionAlreadyExists(existing)) if existing.value == 3
    ));

    let stored = db.find_contrib(&goal.id, &date(day)).await.unwrap();
    assert_eq!(stored.unwrap().value, 3);
}

#[sqlx::test]
async fn insert_with_overwrite_replaces_value(pool: SqlitePool) {
    let db = Db { pool };
    let user = add_user(&db, "alice", 1).await;
    let goal = add_goal(&db, &user, "reading").await;
    let day = "20260102";
    write(&db, &goal, contribution(day, 3), WriteMode::Insert)
        .await
        .unwrap();

    write(&db, &goal, contribution(day, 5), WriteMode::Overwrite)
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
        write(&db, goal, contribution(day, value), WriteMode::Insert)
            .await
            .unwrap();
    }

    assert_eq!(db.get_goal_contribution_sum(&reading.id).await.unwrap(), 7);
}

#[sqlx::test]
async fn increment_creates_and_then_adds(pool: SqlitePool) {
    let db = Db { pool };
    let user = add_user(&db, "alice", 1).await;
    let goal = add_goal(&db, &user, "reading").await;
    let day = "20260102";

    for expected in [3, 6] {
        write(&db, &goal, contribution(day, 3), WriteMode::Increment)
            .await
            .unwrap();
        let stored = db.find_contrib(&goal.id, &date(day)).await.unwrap();
        assert_eq!(stored.unwrap().value, expected);
    }
}

#[sqlx::test]
async fn apply_writes_returns_failures_and_saves_the_rest(pool: SqlitePool) {
    let db = Db { pool };
    let user = add_user(&db, "alice", 1).await;
    let reading = add_goal(&db, &user, "reading").await;
    let running = add_goal(&db, &user, "running").await;
    let day = "20260102";
    write(&db, &reading, contribution(day, 3), WriteMode::Insert)
        .await
        .unwrap();

    // taken day, goal that does not exist, correct write
    let writes = [reading.id, Id::from(999_999), running.id]
        .map(|goal| WriteContribution {
            contribution: contribution(day, 5),
            goal,
            mode: WriteMode::Insert,
        })
        .to_vec();
    let failed = db.apply_writes(writes).await.unwrap();

    assert!(matches!(
        failed.as_slice(),
        [
            WriteError {
                source: DbError::ContributionAlreadyExists(_),
                ..
            },
            WriteError {
                source: DbError::SQLGenericError(_),
                ..
            }
        ]
    ));
    let kept = db.find_contrib(&reading.id, &date(day)).await.unwrap();
    assert_eq!(kept.unwrap().value, 3);
    let saved = db.find_contrib(&running.id, &date(day)).await.unwrap();
    assert_eq!(saved.unwrap().value, 5);
}

// Goal actions

#[sqlx::test]
async fn removes_single_target_of_action(pool: SqlitePool) {
    let db = Db { pool };
    let user = add_user(&db, "alice", 1).await;
    let main = add_goal(&db, &user, "main").await;
    let first = add_goal(&db, &user, "first").await;
    let second = add_goal(&db, &user, "second").await;
    db.create_goal_action(&main.id, vec![first.id, second.id], GoalActionType::Set)
        .await
        .unwrap();

    db.remove_goal_action(&main.id, &first.id).await.unwrap();

    let left = db.get_action_targets(&main.id).await.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].0.id, second.id);
    let again = db.remove_goal_action(&main.id, &first.id).await;
    assert!(matches!(again, Err(DbError::GoalActionNotFound)));
}

#[sqlx::test]
async fn duplicate_target_adds_nothing(pool: SqlitePool) {
    let db = Db { pool };
    let user = add_user(&db, "alice", 1).await;
    let main = add_goal(&db, &user, "main").await;
    let first = add_goal(&db, &user, "first").await;
    let second = add_goal(&db, &user, "second").await;
    db.create_goal_action(&main.id, vec![first.id], GoalActionType::Set)
        .await
        .unwrap();

    let result = db
        .create_goal_action(&main.id, vec![second.id, first.id], GoalActionType::Set)
        .await;

    assert!(matches!(
        result,
        Err(DbError::GoalActionUniqueConstraintViolated)
    ));
    assert_eq!(db.get_action_targets(&main.id).await.unwrap().len(), 1);
}
