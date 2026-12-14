//! Free SQL: `describe_schema` (self-describing schema from DuckDB COMMENTs) and
//! `run_query` (the model's SELECT, read-only, with self-correction).

use serde::Deserialize;
use serde_json::{Value, json};

use super::{ToolResult, ToolState};
use crate::analytics::{Warehouse, WarehouseError};
use crate::llm::ToolSpec;

const MAX_SQL_FAILURES: usize = 3;
const PERSONAL_DATA: &[&str] = &[
    "GivenName",
    "Surname",
    "MiddleInitial",
    "StreetAddress",
    "Birthday",
    "Latitude",
    "Longitude",
];

// ---------------------------------------------------------------- describe_schema

#[derive(Debug, Deserialize)]
pub struct DescribeInput {
    #[serde(default)]
    tables: Vec<String>,
}

pub fn describe_schema_spec() -> ToolSpec {
    ToolSpec {
        name: "describe_schema",
        description: "Shows the warehouse tables (sales, orders, orderrows, customer, store, product, date, \
                      currencyexchange), their columns with descriptions, the JOIN keys and DuckDB SQL tips. Call it \
                      BEFORE writing SQL in run_query."
            .into(),
        parameters: json!({
            "type": "object",
            "properties": { "tables": { "type": "array", "items": { "type": "string" }, "description": "Optional: only these tables" } }
        }),
    }
}

const JOINS: &[&str] = &[
    "sales.StoreKey = store.StoreKey",
    "sales.ProductKey = product.ProductKey",
    "sales.CustomerKey = customer.CustomerKey",
    "CAST(sales.OrderDate AS DATE) = CAST(date.Date AS DATE)",
    "orders.OrderKey = orderrows.OrderKey (sales already has both joined)",
];

const RULES: &[&str] = &[
    "DuckDB dialect. Revenue = Quantity * NetPrice; cost = Quantity * UnitCost (USD).",
    "Dates: year(OrderDate), strftime(OrderDate, '%Y-%m'), date_trunc('month', OrderDate).",
    "Store names are in store.Description; 'Online store' has CountryName 'Online'.",
    "Never select customer names, addresses, birthdays or coordinates: aggregate instead.",
    "Always alias computed columns with readable names.",
];

pub async fn describe_schema(warehouse: &Warehouse, input: DescribeInput) -> ToolResult {
    let tables = match warehouse.describe(Some(&input.tables)).await {
        Ok(t) => t,
        Err(e) => return ToolResult::error(e.to_string()),
    };
    let text = std::iter::once("TABLES:".to_owned())
        .chain(tables.iter().map(|t| {
            let cols: Vec<String> = t
                .columns
                .iter()
                .map(|c| {
                    format!(
                        "{} {}{}",
                        c.name,
                        c.data_type,
                        c.comment.as_ref().map(|x| format!(" -- {x}")).unwrap_or_default()
                    )
                })
                .collect();
            format!(
                "- {} ({} rows){}\n  {}",
                t.name,
                t.rows.unwrap_or(0),
                t.comment.as_ref().map(|c| format!(": {c}")).unwrap_or_default(),
                cols.join("\n  ")
            )
        }))
        .chain(std::iter::once("JOINS:".to_owned()))
        .chain(JOINS.iter().map(|j| format!("- {j}")))
        .chain(std::iter::once("RULES:".to_owned()))
        .chain(RULES.iter().map(|r| format!("- {r}")))
        .collect::<Vec<_>>()
        .join("\n");

    ToolResult {
        ui: json!({ "tables": tables }),
        model: text,
        is_error: false,
    }
}

// ---------------------------------------------------------------- run_query

pub const CHART_TYPES: &[&str] = &[
    "bar",
    "horizontal-bar",
    "stacked-bar",
    "line",
    "area",
    "stacked-area",
    "combo",
    "pie",
    "treemap",
    "scatter",
    "kpi",
    "table",
];

#[derive(Debug, Deserialize)]
pub struct RunQueryInput {
    title: String,
    query: String,
    #[serde(default)]
    chart: Value,
}

pub fn run_query_spec() -> ToolSpec {
    ToolSpec {
        name: "run_query",
        description:
            "Runs ONE read-only DuckDB SELECT on the warehouse and renders it as a chart or table. Use it when \
                      no catalog tool answers the question (custom cohorts, ratios, joins with the calendar...). Call \
                      describe_schema first. Always choose how to visualize it in `chart`."
                .into(),
        parameters: json!({
            "type": "object",
            "required": ["title", "query", "chart"],
            "properties": {
                "title": { "type": "string", "description": "Short result title, in the response language" },
                "query": { "type": "string", "description": "A single DuckDB SELECT with readable aliases" },
                "chart": {
                    "type": "object",
                    "description": "How to visualize the result, using the column aliases of your SELECT",
                    "required": ["type", "x", "y"],
                    "properties": {
                        "type": { "type": "string", "enum": CHART_TYPES,
                                  "description": "bar/horizontal-bar: ranking; stacked-bar: parts per category (needs series); line/area: over time; stacked-area: composition over time (needs series); combo: first y = bars, others = lines on a right axis; pie: up to 6 slices; treemap: many items; scatter: x and y[0] numeric; kpi: one row of headline numbers; table: everything else" },
                        "x": { "type": "string", "description": "Category / time column" },
                        "y": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "Numeric column(s)" },
                        "series": { "type": "string", "description": "Optional column that splits series in long-format results" }
                    }
                }
            }
        }),
    }
}

/// Keeps presentation hints from ever failing a good query: invalid values fall back.
fn normalize_chart(chart: &Value) -> Value {
    let kind = chart["type"]
        .as_str()
        .filter(|t| CHART_TYPES.contains(t))
        .unwrap_or("table");
    let y: Vec<String> = match &chart["y"] {
        Value::Array(items) => items.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
        Value::String(s) => vec![s.clone()],
        _ => vec![],
    };
    json!({ "type": kind, "x": chart["x"].as_str().unwrap_or(""), "y": y, "series": chart["series"].as_str() })
}

fn clean_error(message: &str) -> String {
    message
        .replace("DESCRIBE (", "(")
        .lines()
        .take(6)
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(600)
        .collect()
}

fn mentions_personal_data(sql: &str) -> Option<&'static str> {
    let lower = sql.to_ascii_lowercase();
    PERSONAL_DATA
        .iter()
        .copied()
        .find(|c| lower.contains(&c.to_ascii_lowercase()))
}

pub async fn run_query(warehouse: &Warehouse, input: RunQueryInput, state: &mut ToolState) -> ToolResult {
    let chart = normalize_chart(&input.chart);
    let common = json!({ "title": input.title, "sql": input.query, "chart": chart, "attempt": state.sql_failures + 1 });

    if state.sql_failures >= MAX_SQL_FAILURES {
        let ui = merge(
            &common,
            json!({ "ok": false, "gaveUp": true, "error": "Attempt limit reached" }),
        );
        return ToolResult {
            ui,
            model: "Attempt limit reached for free SQL in this answer. Stop calling run_query; explain to the user \
                    what you could not answer and suggest a simpler question."
                .into(),
            is_error: true,
        };
    }

    if let Some(column) = mentions_personal_data(&input.query) {
        state.sql_failures += 1;
        let error = format!(
            "`{column}` is personal data and cannot be queried. Aggregate (count, by country, by age band) instead."
        );
        return ToolResult {
            ui: merge(&common, json!({ "ok": false, "gaveUp": false, "error": error })),
            model: error,
            is_error: true,
        };
    }

    match warehouse.query(&input.query).await {
        Ok(result) => {
            let ui = merge(
                &common,
                json!({ "ok": true, "columns": result.columns, "rows": result.rows, "truncated": result.truncated, "elapsedMs": result.elapsed_ms }),
            );
            let model = json!({
                "columns": result.columns,
                "totalRows": result.rows.len(),
                "sample": result.rows.iter().take(20).collect::<Vec<_>>(),
                "note": "The user already sees the chart/table. Comment on 1-3 highlights in 1-3 sentences.",
            });
            ToolResult::ok(ui, model)
        }
        Err(error) => {
            state.sql_failures += 1;
            let message = clean_error(&error.to_string());
            // a guessed name: answer with the real ones so the model fixes it in one step
            let hint = match &error {
                WarehouseError::Duck(m)
                    if m.contains("not found") || m.contains("does not exist") || m.contains("Binder Error") =>
                {
                    columns_hint(warehouse).await
                }
                _ => None,
            };
            let ui = merge(
                &common,
                json!({ "ok": false, "gaveUp": false, "error": message, "hint": hint }),
            );
            let model = json!({
                "error": message,
                "hint": hint,
                "attemptsLeft": MAX_SQL_FAILURES - state.sql_failures,
                "note": "Fix the SQL and call run_query again.",
            });
            ToolResult {
                ui,
                model: model.to_string(),
                is_error: true,
            }
        }
    }
}

async fn columns_hint(warehouse: &Warehouse) -> Option<String> {
    let tables = warehouse.describe(None).await.ok()?;
    let list: Vec<String> = tables
        .iter()
        .map(|t| {
            format!(
                "{}({})",
                t.name,
                t.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    Some(format!("Existing tables and columns: {}", list.join("; ")))
}

fn merge(base: &Value, extra: Value) -> Value {
    let mut out = base.clone();
    if let (Some(o), Value::Object(e)) = (out.as_object_mut(), extra) {
        o.extend(e);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_chart_hints_fall_back_to_table() {
        let chart = normalize_chart(&json!({ "type": "hologram", "x": "country", "y": "revenue" }));
        assert_eq!(chart["type"], "table");
        assert_eq!(chart["y"], json!(["revenue"]));
    }

    #[test]
    fn personal_data_columns_are_blocked() {
        assert_eq!(
            mentions_personal_data("select givenname from customer"),
            Some("GivenName")
        );
        assert_eq!(
            mentions_personal_data("select Country, count(*) from customer group by 1"),
            None
        );
    }
}
