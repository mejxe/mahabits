use anyhow::bail;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// Newtypes
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct Username(String);
#[derive(Debug, Serialize)]
pub struct ApiKey(String);

#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct GoalId(String);
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct GoalName(String);
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct GoalUnit(String);

#[derive(Debug, Deserialize)]
struct UserCreateDetails {
    name: Username,
}

// DTO's

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserCreateResponse {
    api_key: ApiKey,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct GoalCreateDetails {
    id: GoalId,
    name: GoalName,
    unit: GoalUnit,
}
#[derive(Debug, Deserialize)]
pub struct GoalDetails {
    name: GoalName,
    created_at: DateTime<Utc>,
    contributions_sum: u32,
}
#[derive(Debug, Deserialize)]
pub struct GoalContribution {
    contribution: u32,
    date: DateTime<Utc>,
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
