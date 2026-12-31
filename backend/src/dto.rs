use std::ops::Sub;

use anyhow::bail;
use axum::body::Bytes;
use chrono::{Datelike, NaiveDate, TimeDelta, Utc};
use derive_more::Display;
use serde::{Deserialize, Serialize};

// Newtypes
#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type, Copy, PartialEq)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct Id(i64);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Username(String);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct DisplayName(String);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[sqlx(transparent)]
#[serde(try_from = "String")]
pub struct ApiKey(String);

#[derive(
    Debug, Deserialize, Display, sqlx::Type, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Date(chrono::NaiveDate);

// Serialize in the same format that is accepted on input (YYYYMMDD).
impl Serialize for Date {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0.format("%Y%m%d"))
    }
}
impl PartialEq<NaiveDate> for Date {
    fn eq(&self, other: &NaiveDate) -> bool {
        self.0.eq(&other)
    }
    fn ne(&self, other: &NaiveDate) -> bool {
        self.0.ne(&other)
    }
}
impl Sub<TimeDelta> for Date {
    type Output = Date;
    fn sub(self, rhs: TimeDelta) -> Self::Output {
        Date(self.0.sub(rhs))
    }
}

impl Date {
    pub fn now() -> Date {
        Date(Utc::now().date_naive())
    }
}

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type, PartialEq)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct GoalNameId(String);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct GoalNameDisplay(String);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct GoalUnit(String);

#[derive(Debug, Deserialize, Serialize, Display, Clone, sqlx::Type, Copy)]
#[sqlx(rename_all = "lowercase")]
pub enum GoalPeriod {
    #[serde(rename(serialize = "days"))]
    Daily,
    #[serde(rename(serialize = "weeks"))]
    Weekly,
    #[serde(rename(serialize = "months"))]
    Monthly,
}
impl GoalPeriod {
    pub fn start_of(&self, date: &Date) -> Date {
        Date(match self {
            Self::Daily => date.get_date(),
            Self::Weekly => {
                date.get_date()
                    - TimeDelta::days(date.get_date().weekday().num_days_from_monday().into())
            }
            Self::Monthly => date.get_date() - TimeDelta::days(date.get_date().day0().into()),
        })
    }
}

// Constructors

impl Username {
    pub fn try_new(value: String) -> anyhow::Result<Self> {
        if value.len() < 3 || value.len() > 10 {
            bail!("Username not in the correct range.");
        }
        if !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            bail!("Username may only contain ASCII letters, digits, '-' and '_'.");
        }
        Ok(Username(value))
    }
}

impl DisplayName {
    pub fn try_new(value: String) -> anyhow::Result<Self> {
        let len = value.chars().count();
        if !(2..=40).contains(&len) {
            bail!("Display name must be between 2 and 40 characters.");
        }
        Ok(DisplayName(value))
    }
}

impl GoalNameId {
    pub fn try_new(value: String) -> anyhow::Result<Self> {
        if value.len() < 3 || value.len() > 10 {
            bail!("Goal name id not in the correct range.");
        }
        Ok(GoalNameId(value))
    }
}

impl GoalUnit {
    pub fn try_new(value: String) -> anyhow::Result<Self> {
        if value.len() < 3 || value.len() > 10 {
            bail!("Goal id not in the correct range.");
        }
        Ok(GoalUnit(value))
    }
}

impl GoalNameDisplay {
    pub fn try_new(value: String) -> anyhow::Result<Self> {
        if value.len() < 1 || value.len() > 50 {
            bail!("Goal name not in the correct range.");
        }
        Ok(GoalNameDisplay(value))
    }
}

impl ApiKey {
    pub fn try_new(value: String) -> anyhow::Result<Self> {
        if value.len() != 22 {
            bail!("Incorrect API Key");
        };
        Ok(ApiKey(value))
    }
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl Date {
    pub fn try_new(value: String) -> anyhow::Result<Self> {
        if value.len() != 8 {
            bail!("Incorrect date format!");
        };
        let date = chrono::NaiveDate::parse_from_str(&value, "%Y%m%d")?;
        Ok(Date(date))
    }
    pub fn get_date(&self) -> NaiveDate {
        self.0
    }
}

// TryFrom

impl TryFrom<String> for Username {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl TryFrom<String> for DisplayName {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl TryFrom<String> for GoalNameId {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl From<i64> for Id {
    fn from(value: i64) -> Self {
        Id(value)
    }
}

impl TryFrom<String> for GoalUnit {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl TryFrom<String> for GoalNameDisplay {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl TryFrom<String> for ApiKey {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl TryFrom<String> for Date {
    type Error = anyhow::Error;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}
