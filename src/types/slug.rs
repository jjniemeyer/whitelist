#[derive(Debug, Clone, thiserror::Error)]
#[error(
    "the slug can have lowercase letters, digits, and single hyphens \
     between them"
)]
pub struct SlugError;

/// The end of a booking page's address, such as `jo` in `/book/jo`.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::Type)]
#[sqlx(transparent)]
pub struct Slug(String);

impl Slug {
    pub fn parse(input: &str) -> Result<Self, SlugError> {
        let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        input
            .split('-')
            .all(|part| !part.is_empty() && part.chars().all(allowed))
            .then(|| Self(input.to_string()))
            .ok_or(SlugError)
    }
}

#[cfg(test)]
mod tests {
    use super::Slug;

    #[test]
    fn slugs() {
        assert!(
            ["jo", "jo-smith", "jo2"]
                .into_iter()
                .all(|text| Slug::parse(text).is_ok())
        );
        assert!(
            ["", "-jo", "jo-", "jo--smith", "Jo", "jo smith", "jo/x"]
                .into_iter()
                .all(|text| Slug::parse(text).is_err())
        );
    }
}
