use std::fmt;

#[derive(Debug, Clone, thiserror::Error)]
#[error("that is not an email address")]
pub struct EmailError;

/// An account's email address, in lowercase.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::Type)]
#[sqlx(transparent)]
pub struct Email(String);

impl Email {
    pub fn parse(input: &str) -> Result<Self, EmailError> {
        let email = input.trim().to_lowercase();
        email
            .split_once('@')
            .is_some_and(|(name, domain)| !name.is_empty() && !domain.is_empty())
            .then_some(Self(email))
            .ok_or(EmailError)
    }
}

impl fmt::Display for Email {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Email;

    #[test]
    fn emails() {
        let email = Email::parse(" Jo@Example.com ").unwrap();
        assert_eq!(email.to_string(), "jo@example.com");
        assert!(
            ["", "jo", "@example.com", "jo@"]
                .into_iter()
                .all(|text| Email::parse(text).is_err())
        );
    }
}
