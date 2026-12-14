//! Self-describing schema: tables, columns and their DuckDB `COMMENT`s.

use serde::Serialize;
use serde_json::Value;

use super::{Warehouse, WarehouseError};

#[derive(Debug, Clone, Serialize)]
pub struct TableInfo {
    pub name: String,
    pub comment: Option<String>,
    pub rows: Option<i64>,
    pub columns: Vec<ColumnInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ColumnInfo {
    pub name: String,
    #[serde(rename = "type")]
    pub data_type: String,
    pub comment: Option<String>,
}

impl Warehouse {
    /// Reads tables and columns (with comments) from DuckDB's catalog.
    pub async fn describe(&self, only: Option<&[String]>) -> Result<Vec<TableInfo>, WarehouseError> {
        let tables = self
            .query("SELECT table_name, comment, estimated_size FROM duckdb_tables() WHERE schema_name = 'main' ORDER BY table_name")
            .await?;
        let columns = self
            .query("SELECT table_name, column_name, data_type, comment FROM duckdb_columns() WHERE schema_name = 'main' ORDER BY table_name, column_index")
            .await?;

        let text = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned);
        let wanted =
            |name: &str| only.is_none_or(|list| list.is_empty() || list.iter().any(|t| t.eq_ignore_ascii_case(name)));

        Ok(tables
            .rows
            .iter()
            .filter_map(|row| {
                let name = text(&row[0])?;
                if !wanted(&name) {
                    return None;
                }
                let cols = columns
                    .rows
                    .iter()
                    .filter(|c| c[0].as_str() == Some(name.as_str()))
                    .map(|c| ColumnInfo {
                        name: text(&c[1]).unwrap_or_default(),
                        data_type: text(&c[2]).unwrap_or_default(),
                        comment: text(&c[3]),
                    })
                    .collect();
                Some(TableInfo {
                    comment: text(&row[1]),
                    rows: row[2].as_i64(),
                    columns: cols,
                    name,
                })
            })
            .collect())
    }
}
