use std::io::{self, IsTerminal};

use sqlx::PgPool;

use crate::auth::{PasswordHash, PasswordTooShort};
use crate::types::{Email, EmailError, Slug, SlugError};

#[derive(Debug, thiserror::Error)]
pub enum CreateUserError {
    #[error("usage: create-user <name> <email> <slug>")]
    Usage,

    #[error("the name is empty")]
    EmptyName,

    #[error(transparent)]
    Email(#[from] EmailError),

    #[error(transparent)]
    Slug(#[from] SlugError),

    #[error(transparent)]
    Password(#[from] PasswordTooShort),

    #[error("no password given: run this in a terminal, or pipe one in")]
    NoPassword,

    #[error("the passwords don't match")]
    Mismatch,

    #[error("could not read the password: {0}")]
    Read(#[from] io::Error),

    #[error("that email or slug is already taken")]
    Taken,

    #[error("database error: {0}")]
    Database(sqlx::Error),
}

impl From<sqlx::Error> for CreateUserError {
    fn from(error: sqlx::Error) -> Self {
        let taken = error
            .as_database_error()
            .is_some_and(|e| e.is_unique_violation());
        if taken {
            Self::Taken
        } else {
            Self::Database(error)
        }
    }
}

/// `args` is what follows `create-user` on the command line.
pub async fn run(pool: &PgPool, args: &[String]) -> Result<Email, CreateUserError> {
    let [name, email, slug] = args else {
        return Err(CreateUserError::Usage);
    };
    let name = name.trim();
    if name.is_empty() {
        return Err(CreateUserError::EmptyName);
    }
    let email = Email::parse(email)?;
    let slug = Slug::parse(slug)?;
    let hash = PasswordHash::create(&read_password()?)?;

    sqlx::query(
        "INSERT INTO users (name, email, password_hash, slug)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(name)
    .bind(&email)
    .bind(hash)
    .bind(slug)
    .execute(pool)
    .await?;

    Ok(email)
}

/// Asks twice in a terminal. Otherwise reads one line.
fn read_password() -> Result<String, CreateUserError> {
    if !io::stdin().is_terminal() {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        let password = line.trim_end_matches(['\r', '\n']);
        return (!password.is_empty())
            .then(|| password.to_string())
            .ok_or(CreateUserError::NoPassword);
    }

    let first = rpassword::prompt_password("Password: ")?;
    let second = rpassword::prompt_password("Again: ")?;
    (first == second)
        .then_some(first)
        .ok_or(CreateUserError::Mismatch)
}
