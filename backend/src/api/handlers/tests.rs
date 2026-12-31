use sqlx::SqlitePool;

use super::helpers::*;
use super::*;
use crate::{dto::DisplayName, structs::GoalActionType};

// Tuesday; its week starts on Monday, 20261228
const TODAY: &str = "20261229";

// Helpers

fn date(value: &str) -> Date {
    Date::try_new(value.to_string()).unwrap()
}

/// Streak of a new goal with contributions on the given days.
async fn streak(
    pool: SqlitePool,
    period: Option<GoalPeriod>,
    today: &str,
    days: &[&str],
) -> Option<Streak> {
    let db = Db::from_pool(pool);
    let username = Username::try_new("alice".to_string()).unwrap();
    let goal_name = GoalNameId::try_new("reading".to_string()).unwrap();

    db.create_user(
        &username,
        &DisplayName::try_new("Alice".to_string()).unwrap(),
        &EncryptedApiKey::encrypt(&ApiKey::generate_key()),
        &date("20260101"),
    )
    .await
    .unwrap();
    let user = db.find_user(&username).await.unwrap().unwrap();

    db.create_goal(
        &goal_name,
        &GoalNameDisplay::try_new("Reading".to_string()).unwrap(),
        &GoalUnit::try_new("pages".to_string()).unwrap(),
        &user.id,
        &date("20260101"),
        period,
        false,
    )
    .await
    .unwrap();
    let goal = db.find_goal(&username, &goal_name).await.unwrap().unwrap();

    for day in days {
        let contribution = Contribution {
            date: date(day),
            value: 1,
        };
        let write = WriteContribution {
            contribution,
            goal: goal.id,
            mode: WriteMode::Insert,
        };
        let failed = db.apply_writes(vec![write]).await.unwrap();
        assert!(failed.is_empty());
    }

    calculate_streak(&goal, &date(today), &db).await.unwrap()
}

async fn length(pool: SqlitePool, period: GoalPeriod, today: &str, days: &[&str]) -> u32 {
    streak(pool, Some(period), today, days)
        .await
        .unwrap()
        .length
}

// No streak

#[sqlx::test]
async fn goal_without_frequency_has_no_streak(pool: SqlitePool) {
    assert!(streak(pool, None, TODAY, &[TODAY]).await.is_none());
}

#[sqlx::test]
async fn no_contributions_give_zero(pool: SqlitePool) {
    assert_eq!(length(pool, GoalPeriod::Daily, TODAY, &[]).await, 0);
}

// Daily

#[sqlx::test]
async fn daily_counts_consecutive_days(pool: SqlitePool) {
    // inserted out of order on purpose
    let days = ["20261228", "20261229", "20261227"];
    assert_eq!(length(pool, GoalPeriod::Daily, TODAY, &days).await, 3);
}

#[sqlx::test]
async fn daily_missing_today_keeps_streak(pool: SqlitePool) {
    let days = ["20261226", "20261227", "20261228"];
    assert_eq!(length(pool, GoalPeriod::Daily, TODAY, &days).await, 3);
}

#[sqlx::test]
async fn daily_missing_yesterday_kills_streak(pool: SqlitePool) {
    let days = ["20261225", "20261226", "20261227"];
    assert_eq!(length(pool, GoalPeriod::Daily, TODAY, &days).await, 0);
}

#[sqlx::test]
async fn daily_stops_at_gap(pool: SqlitePool) {
    let days = ["20261224", "20261225", "20261226", "20261228", "20261229"];
    assert_eq!(length(pool, GoalPeriod::Daily, TODAY, &days).await, 2);
}

#[sqlx::test]
async fn daily_ignores_future_contributions(pool: SqlitePool) {
    let days = ["20261228", "20261229", "20261230"];
    assert_eq!(length(pool, GoalPeriod::Daily, TODAY, &days).await, 2);
}

// Weekly

#[sqlx::test]
async fn weekly_counts_each_week_once(pool: SqlitePool) {
    let days = ["20261215", "20261221", "20261223", "20261227", "20261228"];
    assert_eq!(length(pool, GoalPeriod::Weekly, TODAY, &days).await, 3);
}

#[sqlx::test]
async fn weekly_missing_current_week_keeps_streak(pool: SqlitePool) {
    // Sunday two weeks ago, Monday and Sunday of the last week
    let days = ["20261220", "20261221", "20261227"];
    assert_eq!(length(pool, GoalPeriod::Weekly, TODAY, &days).await, 2);
}

#[sqlx::test]
async fn weekly_dead_streak_is_not_revived_by_many_contributions(pool: SqlitePool) {
    // nothing in the last week, but many contributions in the week before it
    let days = ["20261214", "20261215", "20261216", "20261217", "20261218"];
    assert_eq!(length(pool, GoalPeriod::Weekly, TODAY, &days).await, 0);
}

#[sqlx::test]
async fn weekly_continues_across_new_year(pool: SqlitePool) {
    // 20261231 and 20270101 are in the same week
    let days = ["20261227", "20261231", "20270101", "20270104"];
    assert_eq!(length(pool, GoalPeriod::Weekly, "20270105", &days).await, 3);
}

// Monthly

#[sqlx::test]
async fn monthly_counts_months_of_different_length(pool: SqlitePool) {
    let days = ["20260131", "20260201", "20260331"];
    assert_eq!(
        length(pool, GoalPeriod::Monthly, "20260331", &days).await,
        3
    );
}

#[sqlx::test]
async fn monthly_missing_current_month_keeps_streak_across_new_year(pool: SqlitePool) {
    let days = ["20261130", "20261201"];
    assert_eq!(
        length(pool, GoalPeriod::Monthly, "20270131", &days).await,
        2
    );
}

#[sqlx::test]
async fn monthly_missing_whole_month_kills_streak(pool: SqlitePool) {
    let days = ["20261031", "20261130"];
    assert_eq!(
        length(pool, GoalPeriod::Monthly, "20270101", &days).await,
        0
    );
}

// Goal actions

const DAY: &str = "20261229";

/// User "alice" with goals: "main" (has the actions), "inc" (target of increment),
/// "set1" and "set2" (targets of set).
struct ActionsSetup {
    db: Db,
    username: Username,
}

impl ActionsSetup {
    async fn new(pool: SqlitePool) -> Self {
        let db = Db::from_pool(pool.clone());
        let username = Username::try_new("alice".to_string()).unwrap();
        db.create_user(
            &username,
            &DisplayName::try_new("Alice".to_string()).unwrap(),
            &EncryptedApiKey::encrypt(&ApiKey::generate_key()),
            &date("20260101"),
        )
        .await
        .unwrap();
        let user = db.find_user(&username).await.unwrap().unwrap();

        for name in ["main", "inc", "set1", "set2"] {
            db.create_goal(
                &GoalNameId::try_new(name.to_string()).unwrap(),
                &GoalNameDisplay::try_new(name.to_string()).unwrap(),
                &GoalUnit::try_new("pages".to_string()).unwrap(),
                &user.id,
                &date("20260101"),
                None,
                false,
            )
            .await
            .unwrap();
        }

        let setup = Self { db, username };
        let main = setup.goal("main").await.id;
        let inc = setup.goal("inc").await.id;
        let set1 = setup.goal("set1").await.id;
        let set2 = setup.goal("set2").await.id;
        for (kind, targets) in [
            (GoalActionType::Increment, vec![inc]),
            (GoalActionType::Set, vec![set1, set2]),
        ] {
            setup
                .db
                .create_goal_action(&main, targets, kind)
                .await
                .unwrap();
        }
        setup
    }

    async fn goal(&self, name: &str) -> Goal {
        let name = GoalNameId::try_new(name.to_string()).unwrap();
        self.db
            .find_goal(&self.username, &name)
            .await
            .unwrap()
            .unwrap()
    }

    async fn value(&self, goal: &str) -> Option<u32> {
        let goal = self.goal(goal).await;
        self.db
            .find_contrib(&goal.id, &date(DAY))
            .await
            .unwrap()
            .map(|contribution| contribution.value)
    }

    async fn post(&self, goal: &str, value: u32) -> Result<PostContributionResponse, AppError> {
        self.send(goal, value, false, false).await
    }

    async fn post_special(
        &self,
        goal: &str,
        value: u32,
    ) -> Result<PostContributionResponse, AppError> {
        self.send(goal, value, false, true).await
    }

    async fn send(
        &self,
        goal: &str,
        value: u32,
        overwrite: bool,
        special: bool,
    ) -> Result<PostContributionResponse, AppError> {
        let user = self.db.find_user(&self.username).await.unwrap().unwrap();
        let ApiResponse(status, response) = req_post_goal_contribution_handler(
            Path(UserGoalPath {
                username: self.username.clone(),
                goal: GoalNameId::try_new(goal.to_string()).unwrap(),
            }),
            State(AppState {
                db: self.db.clone(),
            }),
            AuthUser { user },
            Json(GoalContributionPostBody {
                contribution: value,
                date: date(DAY),
                overwrite,
                special,
            }),
        )
        .await?;
        assert_eq!(status, StatusCode::OK);
        Ok(response)
    }
}

#[sqlx::test]
async fn actions_are_applied_without_warnings(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    setup.post("inc", 10).await.unwrap();

    let response = setup.post_special("main", 5).await.unwrap();

    assert!(response.warnings.is_empty());
    assert_eq!(response.contribution.value, 5);
    assert_eq!(setup.value("main").await, Some(5));
    assert_eq!(setup.value("inc").await, Some(15));
    assert_eq!(setup.value("set1").await, Some(5));
    assert_eq!(setup.value("set2").await, Some(5));
}

#[sqlx::test]
async fn failed_action_gives_warning_and_keeps_the_rest(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    setup.post("set1", 10).await.unwrap();

    let response = setup.post_special("main", 5).await.unwrap();

    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].code, "ACTION_ERROR");
    let failed_goal = response.warnings[0].goal.as_ref().unwrap();
    assert_eq!(failed_goal.to_string(), "set1");
    assert_eq!(setup.value("main").await, Some(5));
    assert_eq!(setup.value("inc").await, Some(5));
    assert_eq!(setup.value("set1").await, Some(10));
    assert_eq!(setup.value("set2").await, Some(5));
}

#[sqlx::test]
async fn goal_without_actions_changes_only_itself(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;

    let response = setup.post_special("inc", 5).await.unwrap();

    assert!(response.warnings.is_empty());
    assert_eq!(setup.value("inc").await, Some(5));
    assert_eq!(setup.value("main").await, None);
}

#[sqlx::test]
async fn repeated_post_is_rejected_and_does_not_run_actions_again(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    setup.post_special("main", 5).await.unwrap();

    let result = setup.post_special("main", 5).await;

    assert_eq!(setup.value("inc").await, Some(5));
    assert!(matches!(
        result,
        Err(AppError::ContributionAlreadyExists(existing)) if existing.value == 5
    ));
}

#[sqlx::test]
async fn actions_do_not_run_without_special(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    // would give a warning if the actions were run
    setup.post("set1", 10).await.unwrap();

    let response = setup.post("main", 5).await.unwrap();

    assert!(response.warnings.is_empty());
    assert_eq!(setup.value("main").await, Some(5));
    assert_eq!(setup.value("inc").await, None);
    assert_eq!(setup.value("set1").await, Some(10));
    assert_eq!(setup.value("set2").await, None);
}

#[sqlx::test]
async fn overwrite_without_special_does_not_run_actions_again(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    setup.post_special("main", 5).await.unwrap();

    let response = setup.send("main", 8, true, false).await.unwrap();

    assert!(response.warnings.is_empty());
    assert_eq!(setup.value("main").await, Some(8));
    assert_eq!(setup.value("inc").await, Some(5));
    assert_eq!(setup.value("set1").await, Some(5));
}

#[sqlx::test]
async fn overwrite_with_special_runs_actions_again(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    setup.post_special("main", 5).await.unwrap();

    let response = setup.send("main", 8, true, true).await.unwrap();

    assert_eq!(setup.value("main").await, Some(8));
    // increment is added again, set does not replace existing values
    assert_eq!(setup.value("inc").await, Some(13));
    assert_eq!(setup.value("set1").await, Some(5));
    assert_eq!(setup.value("set2").await, Some(5));
    assert_eq!(response.warnings.len(), 2);
}

#[sqlx::test]
async fn database_error_in_actions_gives_warning(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool.clone()).await;
    sqlx::query("DROP TABLE goal_actions")
        .execute(&pool)
        .await
        .unwrap();

    let response = setup.post_special("main", 5).await.unwrap();

    assert_eq!(response.warnings.len(), 1);
    assert_eq!(response.warnings[0].code, "ACTIONS_NOT_RUN");
    assert_eq!(setup.value("main").await, Some(5));
    assert_eq!(setup.value("inc").await, None);
}

fn action_path() -> Path<GoalActionPath> {
    Path(GoalActionPath {
        username: Username::try_new("alice".to_string()).unwrap(),
        goal: GoalNameId::try_new("main".to_string()).unwrap(),
    })
}

#[sqlx::test]
async fn remove_handler_removes_only_given_goal(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    let remove = async || {
        let user = setup.db.find_user(&setup.username).await.unwrap().unwrap();
        req_goal_action_remove_handler(
            action_path(),
            State(AppState {
                db: setup.db.clone(),
            }),
            AuthUser { user },
            Json(GoalActionRemoveBody {
                goal: GoalNameId::try_new("set1".to_string()).unwrap(),
            }),
        )
        .await
    };

    remove().await.unwrap();
    assert!(matches!(remove().await, Err(AppError::GoalActionNotFound)));

    setup.post_special("main", 5).await.unwrap();
    assert_eq!(setup.value("set1").await, None);
    assert_eq!(setup.value("set2").await, Some(5));
}

#[sqlx::test]
async fn action_cannot_target_its_own_goal(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool).await;
    let user = setup.db.find_user(&setup.username).await.unwrap().unwrap();

    let result = req_goal_action_add_handler(
        action_path(),
        State(AppState {
            db: setup.db.clone(),
        }),
        AuthUser { user },
        Json(GoalActionAddBody {
            action: GoalActionType::Set,
            goals: vec![GoalNameId::try_new("main".to_string()).unwrap()],
        }),
    )
    .await;

    assert!(matches!(result, Err(AppError::GoalActionTargetsItself)));
}

#[sqlx::test]
async fn action_respects_rules_of_target_goal(pool: SqlitePool) {
    let setup = ActionsSetup::new(pool.clone()).await;
    // DAY is in the past, so a daily goal rejects it
    for sql in [
        "UPDATE goals SET frequency = 'daily' WHERE id_name = 'inc'",
        "UPDATE goals SET read_only = 1 WHERE id_name = 'set1'",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }

    let response = setup.post_special("main", 5).await.unwrap();

    let mut failed: Vec<String> = response
        .warnings
        .iter()
        .map(|warning| warning.goal.as_ref().unwrap().to_string())
        .collect();
    failed.sort();
    assert_eq!(failed, ["inc", "set1"]);
    assert!(response.warnings.iter().all(|w| w.code == "ACTION_ERROR"));
    assert_eq!(setup.value("main").await, Some(5));
    assert_eq!(setup.value("inc").await, None);
    assert_eq!(setup.value("set1").await, None);
    assert_eq!(setup.value("set2").await, Some(5));
}
