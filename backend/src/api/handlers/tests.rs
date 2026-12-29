use sqlx::SqlitePool;

use super::*;
use crate::dto::DisplayName;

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
        db.insert_contribution(&goal.id, &contribution, false)
            .await
            .unwrap();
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
