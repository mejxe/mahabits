use anyhow::bail;
use chrono::{DateTime, Utc};
use derive_more::Display;
use serde::{Deserialize, Serialize};

// Newtypes
#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Username(String);
#[derive(Debug, Deserialize, Serialize, Display)]
pub struct ApiKey(String);
#[derive(Debug, Deserialize, Serialize, Display, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Date(chrono::NaiveDate);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct GoalId(String);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct GoalName(String);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct GoalUnit(String);

// DTO's

#[derive(Debug, Deserialize)]
pub struct UserCreateDetails {
    pub name: Username,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserGoalPath {
    pub username: Username,
    pub goal: GoalId,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct UserGoalDatePath {
    pub name: Username,
    pub id: GoalId,
    pub date: Date,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateResponse {
    pub api_key: ApiKey,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct GoalCreateDetails {
    pub id: GoalId,
    pub name: GoalName,
    pub unit: GoalUnit,
}
#[derive(Debug, Deserialize)]
pub struct GoalDetails {
    pub name: GoalName,
    pub created_at: Date,
    pub contributions_sum: u32,
}
#[derive(Debug, Deserialize)]
pub struct GoalContribution {
    pub contribution: u32,
    pub date: Date,
}

impl TryFrom<String> for Username {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() < 3 || value.len() > 10 {
            bail!("Username not in the correct range.");
        }
        Ok(Username(value))
    }
}

impl TryFrom<String> for GoalId {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() < 3 || value.len() > 10 {
            bail!("Goal id not in the correct range.");
        }
        Ok(GoalId(value))
    }
}
impl TryFrom<String> for GoalUnit {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() < 3 || value.len() > 10 {
            bail!("Goal id not in the correct range.");
        }
        Ok(GoalUnit(value))
    }
}

impl TryFrom<String> for GoalName {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() < 1 || value.len() > 50 {
            bail!("Goal name not in the correct range.");
        }
        Ok(GoalName(value))
    }
}

impl TryFrom<String> for ApiKey {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() != 10 {
            bail!("Incorrect API Key");
        };
        Ok(ApiKey(value))
    }
}
impl TryFrom<String> for Date {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() != 8 {
            bail!("Incorrect date format!");
        };
        let date = chrono::NaiveDate::parse_from_str(&value, "%Y%m%d")?;
        Ok(Date(date))
    }
}
