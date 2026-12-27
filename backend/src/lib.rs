use db::Db;
use sqlx::SqlitePool;

pub mod api;
pub mod db;
mod docs;
pub mod dto;
pub use docs::docs_rotuer;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: Db,
}

impl AppState {
    pub async fn try_create() -> anyhow::Result<AppState> {
        let db = db::Db::try_create().await?;
        Ok(Self { db })
    }
}
