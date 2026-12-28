use std::fmt;
use std::sync::LazyLock;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_login::{AuthUser, AuthnBackend};
use serde::Deserialize;
use sqlx::{FromRow, PgPool};

use crate::error::AppError;
use crate::types::{Email, UserId};

pub type AuthSession = axum_login::AuthSession<Backend>;

const MIN_PASSWORD_LENGTH: usize = 12;

#[derive(Debug, Clone, thiserror::Error)]
#[error(
    "the password needs at least {min} characters",
    min = MIN_PASSWORD_LENGTH
)]
pub struct PasswordTooShort;

/// Hides itself in logs. Never add `Serialize`.
#[derive(Clone, sqlx::Type)]
#[sqlx(transparent)]
pub struct PasswordHash(String);

impl PasswordHash {
    /// Slow on purpose.
    pub fn create(password: &str) -> Result<Self, PasswordTooShort> {
        (password.chars().count() >= MIN_PASSWORD_LENGTH)
            .then(|| Self(password_auth::generate_hash(password)))
            .ok_or(PasswordTooShort)
    }

    /// Slow on purpose.
    fn matches(&self, password: &str) -> bool {
        password_auth::verify_password(password, &self.0).is_ok()
    }
}

/// axum-login logs the whole user at debug level.
impl fmt::Debug for PasswordHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[hidden]")
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: UserId,
    pub name: String,
    password_hash: PasswordHash,
}

impl AuthUser for User {
    type Id = UserId;

    fn id(&self) -> UserId {
        self.id
    }

    /// A new password ends every other session.
    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.0.as_bytes()
    }
}

/// What the login form sends. Not `Debug`, so it can't be logged.
#[derive(Deserialize)]
pub struct Credentials {
    email: String,
    password: String,
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error(transparent)]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    Task(#[from] tokio::task::JoinError),
}

#[derive(Clone)]
pub struct Backend {
    pool: PgPool,
}

impl Backend {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn find(&self, email: &Email) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM users WHERE email = $1")
            .bind(email)
            .fetch_optional(&self.pool)
            .await
    }
}

/// Checked when there is no such user, so both failures take as long.
static NO_USER_HASH: LazyLock<PasswordHash> =
    LazyLock::new(|| PasswordHash(password_auth::generate_hash("nobody")));

impl AuthnBackend for Backend {
    type User = User;
    type Credentials = Credentials;
    type Error = AuthError;

    async fn authenticate(&self, creds: Credentials) -> Result<Option<User>, AuthError> {
        let user = match Email::parse(&creds.email) {
            Ok(email) => self.find(&email).await?,
            Err(_) => None,
        };

        // Hashing would hold up other requests, so it gets its own thread.
        let user = tokio::task::spawn_blocking(move || {
            let correct = user
                .as_ref()
                .map_or(&*NO_USER_HASH, |user| &user.password_hash)
                .matches(&creds.password);
            user.filter(|_| correct)
        })
        .await?;

        Ok(user)
    }

    async fn get_user(&self, id: &UserId) -> Result<Option<User>, AuthError> {
        let user = sqlx::query_as("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(user)
    }
}

/// The logged-in user. A handler that asks for this gives a 401 without a
/// login, whichever group its route is in.
pub struct CurrentUser(pub User);

impl<S: Send + Sync> FromRequestParts<S> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, AppError> {
        let session = parts
            .extensions
            .get::<AuthSession>()
            .cloned()
            .ok_or(AppError::Unauthorized)?;
        session.user().await.map(Self).ok_or(AppError::Unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use super::PasswordHash;

    #[test]
    fn short_passwords_are_refused() {
        assert!(PasswordHash::create("11 letters!").is_err());
        assert!(PasswordHash::create("12 letters!!").is_ok());
    }

    #[test]
    fn a_hash_matches_only_its_password() {
        let hash = PasswordHash::create("correct horse").unwrap();
        assert!(hash.matches("correct horse"));
        assert!(!hash.matches("wrong horse!!"));
    }

    #[test]
    fn a_logged_hash_is_hidden() {
        let hash = PasswordHash::create("correct horse").unwrap();
        assert_eq!(format!("{hash:?}"), "[hidden]");
    }
}
