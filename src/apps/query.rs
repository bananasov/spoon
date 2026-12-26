//! App name query filtering.

use anyhow::{Context, Result};
use regex::{Regex, RegexBuilder};

/// Case-insensitive regex filter for app names.
#[derive(Debug, Clone)]
pub struct AppQuery {
    pattern: Option<Regex>,
}

impl AppQuery {
    /// Builds a query filter from an optional user pattern.
    ///
    /// `None` and an empty pattern match every app name.
    ///
    /// # Errors
    ///
    /// Returns an error if the pattern is not a valid regular expression.
    pub fn new(query: Option<&str>) -> Result<Self> {
        let pattern = query
            .filter(|query| !query.is_empty())
            .map(|query| {
                RegexBuilder::new(query)
                    .case_insensitive(true)
                    .build()
                    .with_context(|| format!("invalid query regex '{query}'"))
            })
            .transpose()?;

        Ok(Self { pattern })
    }

    /// Returns whether `name` matches the query.
    #[must_use]
    pub fn matches(&self, name: &str) -> bool {
        self.pattern
            .as_ref()
            .is_none_or(|pattern| pattern.is_match(name))
    }
}
