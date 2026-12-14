//! Read-only access to the Contoso warehouse (DuckDB).
//!
//! Every query — catalog tools, drill-downs and the model's free SQL — goes through
//! [`Warehouse::query`]: a fresh read-only connection with external access disabled,
//! a row cap and a timeout that interrupts DuckDB itself (not just the future).

mod schema;
mod setup;

pub use schema::{ColumnInfo, TableInfo};

pub use setup::setup_warehouse;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use duckdb::{AccessMode, Config, Connection};
use laravel::config::Section;
use serde::Serialize;
use serde_json::Value;

/// Warehouse settings, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct WarehouseConfig {
    /// DuckDB file built by `data:setup`.
    #[env("DUCKDB_PATH", default = "data/contoso.duckdb")]
    pub path: String,

    /// Folder with the Contoso V2 Parquet files.
    #[env("CONTOSO_PARQUET_DIR", default = "data/raw")]
    pub parquet_dir: String,

    /// Hard cap on rows returned to the UI.
    #[env("QUERY_MAX_ROWS", default = 2000)]
    pub max_rows: usize,

    /// Queries running longer than this are interrupted.
    #[env("QUERY_TIMEOUT_MS", default = 8000)]
    pub timeout_ms: u64,
}

/// Rows of a query, column-ordered, ready to serialize for the UI.
#[derive(Debug, Clone, Serialize)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    /// True when the result hit `max_rows` and was cut.
    pub truncated: bool,
    pub elapsed_ms: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum WarehouseError {
    #[error("only a single SELECT (or WITH ... SELECT) statement is allowed")]
    NotASelect,
    #[error("query timed out after {0} ms")]
    Timeout(u64),
    #[error("{0}")]
    Duck(String),
    #[error("warehouse not found at `{0}`; run `cargo run -- data:setup` first")]
    Missing(String),
}

impl From<duckdb::Error> for WarehouseError {
    fn from(error: duckdb::Error) -> Self {
        Self::Duck(error.to_string())
    }
}

#[derive(Debug, Clone)]
pub struct Warehouse {
    path: PathBuf,
    max_rows: usize,
    timeout: Duration,
}

impl Warehouse {
    pub fn new(config: &WarehouseConfig) -> Self {
        Self {
            path: PathBuf::from(&config.path),
            max_rows: config.max_rows,
            timeout: Duration::from_millis(config.timeout_ms),
        }
    }

    pub fn from_env() -> Self {
        Self::new(laravel::config().section::<WarehouseConfig>())
    }

    /// Runs one read-only SELECT and returns its rows as JSON values.
    pub async fn query(&self, sql: &str) -> Result<QueryResult, WarehouseError> {
        let sql = single_select(sql)?.to_owned();
        if !self.path.exists() {
            return Err(WarehouseError::Missing(self.path.display().to_string()));
        }
        let connection = open_read_only(&self.path)?;
        let interrupt = connection.interrupt_handle();
        let max_rows = self.max_rows;
        let started = Instant::now();

        let work = tokio::task::spawn_blocking(move || run(&connection, &sql, max_rows));
        tokio::pin!(work);

        let outcome = tokio::select! {
            joined = &mut work => joined.map_err(|e| WarehouseError::Duck(e.to_string()))?,
            () = tokio::time::sleep(self.timeout) => {
                interrupt.interrupt();
                let _ = work.await;
                return Err(WarehouseError::Timeout(self.timeout.as_millis() as u64));
            }
        };

        let (columns, rows, truncated) = outcome?;
        Ok(QueryResult {
            columns,
            rows,
            truncated,
            elapsed_ms: started.elapsed().as_millis() as u64,
        })
    }
}

fn open_read_only(path: &PathBuf) -> Result<Connection, WarehouseError> {
    let config = Config::default().access_mode(AccessMode::ReadOnly)?;
    let connection = Connection::open_with_flags(path, config)?;
    // the model's SQL must not read files or URLs (read_csv, httpfs...)
    connection.execute_batch("SET enable_external_access = false; SET lock_configuration = true;")?;
    Ok(connection)
}

type Rows = (Vec<String>, Vec<Vec<Value>>, bool);

/// Wraps the query so DuckDB serializes each row to JSON: dates, decimals and
/// huge integers come out right without a per-type conversion here.
fn run(connection: &Connection, sql: &str, max_rows: usize) -> Result<Rows, WarehouseError> {
    let columns: Vec<String> = {
        let mut describe = connection.prepare(&format!("DESCRIBE ({sql})"))?;
        let names = describe.query_map([], |row| row.get::<_, String>(0))?;
        names.collect::<Result<_, _>>()?
    };

    let wrapped = format!(
        "SELECT CAST(to_json(_q) AS VARCHAR) FROM ({sql}) AS _q LIMIT {}",
        max_rows + 1
    );
    let mut statement = connection.prepare(&wrapped)?;
    let objects = statement.query_map([], |row| row.get::<_, String>(0))?;

    let mut rows = Vec::new();
    for object in objects {
        let object: serde_json::Map<String, Value> =
            serde_json::from_str(&object?).map_err(|e| WarehouseError::Duck(e.to_string()))?;
        rows.push(
            columns
                .iter()
                .map(|c| object.get(c).cloned().unwrap_or(Value::Null))
                .collect(),
        );
    }

    let truncated = rows.len() > max_rows;
    rows.truncate(max_rows);
    Ok((columns, rows, truncated))
}

/// Accepts exactly one statement that starts with SELECT or WITH.
/// DuckDB's read-only mode is the real guard; this keeps error messages clear.
fn single_select(sql: &str) -> Result<&str, WarehouseError> {
    let trimmed = sql.trim().trim_end_matches(';').trim();
    let lower = trimmed.to_ascii_lowercase();
    let starts_ok = lower.starts_with("select") || lower.starts_with("with") || lower.starts_with("from");
    if !starts_ok || trimmed.contains(';') {
        return Err(WarehouseError::NotASelect);
    }
    Ok(trimmed)
}

#[cfg(test)]
mod tests {
    use super::single_select;

    #[test]
    fn accepts_select_and_with() {
        assert!(single_select("SELECT 1;").is_ok());
        assert!(single_select("  with t as (select 1) select * from t").is_ok());
    }

    #[test]
    fn rejects_writes_and_multiple_statements() {
        assert!(single_select("DELETE FROM sales").is_err());
        assert!(single_select("SELECT 1; DROP TABLE sales").is_err());
        assert!(single_select("ATTACH 'x.db'").is_err());
    }
}
