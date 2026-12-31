use axum::extract::{FromRequestParts, Path};
use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use rand::random;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{AppState, dto::ApiKey, structs::User};

use super::{handlers::AppError, requests::UsernamePath};

#[derive(Debug)]
pub struct AuthUser {
    pub user: User,
}

#[derive(Debug, Deserialize, Serialize, Clone, sqlx::Type, derive_more::Display)]
#[sqlx(transparent)]
#[display("{}", hex::encode(_0))]
pub struct EncryptedApiKey([u8; 32]);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;
    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Path(p) = Path::<UsernamePath>::from_request_parts(parts, state)
            .await
            .map_err(anyhow::Error::from)?;

        let api_key = parts
            .headers
            .get("api-key")
            .and_then(|key| ApiKey::try_new(key.to_str().ok()?.to_string()).ok())
            .ok_or(AppError::IncorrectAuthentication)?;

        let encrypted_key = encrypt_key(&api_key);
        let user = state
            .db
            .verify_api_key(&p.username, &encrypted_key)
            .await
            .map_err(|_| AppError::IncorrectAuthentication)?;

        // api key verified
        Ok(AuthUser { user: user.into() })
    }
}

impl EncryptedApiKey {
    pub fn encrypt(key: &ApiKey) -> Self {
        encrypt_key(key)
    }
}

fn encrypt_key(key: &ApiKey) -> EncryptedApiKey {
    let hash = Sha256::digest(key.as_bytes());
    let encrpyted_key: [u8; 32] = hash.into();
    EncryptedApiKey(encrpyted_key)
}

impl ApiKey {
    pub fn generate_key() -> ApiKey {
        let key: [u8; 16] = rand::random();
        let key_encoded = BASE64_URL_SAFE_NO_PAD.encode(key);
        ApiKey::try_new(key_encoded).unwrap()
    }
}
