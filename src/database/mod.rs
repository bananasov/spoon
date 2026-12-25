use std::path::Path;

use anyhow::{Context, Result};
use turso::{Builder, Connection, Row, Value};

const SCHEMA: &str = r"
CREATE TABLE IF NOT EXISTS app (
    name TEXT NOT NULL COLLATE NOCASE,
    description TEXT NOT NULL,
    version TEXT NOT NULL,
    bucket VARCHAR NOT NULL,
    manifest JSON NOT NULL,
    binary TEXT,
    shortcut TEXT,
    dependency TEXT,
    suggest TEXT,
    PRIMARY KEY (name, version, bucket)
)
";

/// A cached app manifest record.
#[derive(Debug, Clone)]
pub struct AppRecord {
    pub name: String,
    pub description: String,
    pub version: String,
    pub bucket: String,
    pub manifest: String,
    pub binary: Option<String>,
    pub shortcut: Option<String>,
    pub dependency: Option<String>,
    pub suggest: Option<String>,
}

/// Scoop's SQLite-compatible manifest cache.
pub struct Database {
    connection: Connection,
}

impl Database {
    /// Opens or creates the Scoop database and ensures the schema exists.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot be opened or initialized.
    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_string_lossy();
        let database = Builder::new_local(path.as_ref())
            .build()
            .await
            .context("failed to open Scoop database")?;
        let connection = database
            .connect()
            .context("failed to connect to Scoop database")?;
        drop(database);

        let database = Self { connection };
        database.initialize().await?;
        Ok(database)
    }

    async fn initialize(&self) -> Result<()> {
        self.connection
            .execute(SCHEMA, ())
            .await
            .context("failed to initialize Scoop database schema")?;
        Ok(())
    }

    /// Inserts or replaces an app record.
    ///
    /// # Errors
    ///
    /// Returns an error if the record cannot be written.
    pub async fn upsert_app(&self, app: &AppRecord) -> Result<()> {
        self.connection
            .execute(
                "INSERT OR REPLACE INTO app (name, description, version, bucket, manifest, binary, shortcut, dependency, suggest) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                (
                    app.name.as_str(),
                    app.description.as_str(),
                    app.version.as_str(),
                    app.bucket.as_str(),
                    app.manifest.as_str(),
                    app.binary.as_deref(),
                    app.shortcut.as_deref(),
                    app.dependency.as_deref(),
                    app.suggest.as_deref(),
                ),
            )
            .await
            .context("failed to upsert app record")?;
        Ok(())
    }

    /// Deletes all cached records for a bucket.
    ///
    /// # Errors
    ///
    /// Returns an error if the records cannot be deleted.
    pub async fn delete_bucket(&self, bucket: &str) -> Result<()> {
        self.connection
            .execute("DELETE FROM app WHERE bucket = ?1", [bucket])
            .await
            .context("failed to delete bucket records")?;
        Ok(())
    }

    /// Searches cached apps by name, binary, or shortcut.
    ///
    /// # Errors
    ///
    /// Returns an error if the query fails or a row cannot be decoded.
    pub async fn search(&self, pattern: &str) -> Result<Vec<AppRecord>> {
        let pattern = format!("%{pattern}%");
        let mut rows = self
            .connection
            .query(
                "SELECT name, description, version, bucket, manifest, binary, shortcut, dependency, suggest FROM app WHERE name LIKE ?1 OR binary LIKE ?1 OR shortcut LIKE ?1",
                [pattern.as_str()],
            )
            .await
            .context("failed to search app records")?;

        let mut records = Vec::new();
        while let Some(row) = rows.next().await.context("failed to read app record")? {
            records.push(row_to_record(&row)?);
        }

        Ok(records)
    }
}

fn row_to_record(row: &Row) -> Result<AppRecord> {
    Ok(AppRecord {
        name: text_column(row, 0)?,
        description: text_column(row, 1)?,
        version: text_column(row, 2)?,
        bucket: text_column(row, 3)?,
        manifest: text_column(row, 4)?,
        binary: optional_text_column(row, 5)?,
        shortcut: optional_text_column(row, 6)?,
        dependency: optional_text_column(row, 7)?,
        suggest: optional_text_column(row, 8)?,
    })
}

fn text_column(row: &Row, index: usize) -> Result<String> {
    match row
        .get_value(index)
        .with_context(|| format!("failed to read database column {index}"))?
    {
        Value::Text(value) => Ok(value),
        other => anyhow::bail!("expected text column at index {index}, got {other:?}"),
    }
}

fn optional_text_column(row: &Row, index: usize) -> Result<Option<String>> {
    match row
        .get_value(index)
        .with_context(|| format!("failed to read database column {index}"))?
    {
        Value::Null => Ok(None),
        Value::Text(value) => Ok(Some(value)),
        other => anyhow::bail!("expected nullable text column at index {index}, got {other:?}"),
    }
}
