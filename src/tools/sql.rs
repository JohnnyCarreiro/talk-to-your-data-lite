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
                        "x": { "type": "string", "description": "The LABEL column (text category or time period), for EVERY type including horizontal-bar; for scatter, the numeric x" },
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

/// Types whose `x` is a label (category or period) and `y` numbers.
const LABEL_X: &[&str] = &[
    "bar",
    "horizontal-bar",
    "stacked-bar",
    "line",
    "area",
    "stacked-area",
    "combo",
    "pie",
    "treemap",
];

/// Fits the model's chart hint to the real result: swaps axes given the wrong way round
/// (a common slip with horizontal bars), drops unknown or non-numeric `y`, picks a label
/// column when `x` is missing, and falls back to a table when nothing can be plotted.
/// Returns the chart and, when something changed, a note for the model.
fn fit_chart(chart: &Value, columns: &[String], rows: &[Vec<Value>]) -> (Value, Option<String>) {
    let numeric = |c: &str| -> bool {
        let Some(i) = columns.iter().position(|x| x == c) else {
            return false;
        };
        let mut seen = false;
        for row in rows {
            match row.get(i) {
                Some(Value::Number(_)) => seen = true,
                Some(Value::Null) | None => {}
                Some(_) => return false,
            }
        }
        seen
    };
    let exists = |c: &str| columns.iter().any(|x| x == c);
    let text_cols: Vec<&String> = columns.iter().filter(|c| !numeric(c)).collect();
    let num_cols: Vec<&String> = columns.iter().filter(|c| numeric(c)).collect();

    let mut kind = chart["type"].as_str().unwrap_or("table").to_owned();
    let mut x = chart["x"].as_str().unwrap_or("").to_owned();
    let mut y: Vec<String> = chart["y"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    let mut series = chart["series"].as_str().map(str::to_owned);
    let original = (kind.clone(), x.clone(), y.clone(), series.clone());

    if LABEL_X.contains(&kind.as_str()) {
        if !exists(&x) || numeric(&x) {
            // the label went to y: swap
            if let Some(pos) = y.iter().position(|c| exists(c) && !numeric(c)) {
                let label = y.remove(pos);
                if exists(&x) {
                    y.insert(0, std::mem::take(&mut x));
                }
                x = label;
            } else if let Some(label) = text_cols.iter().find(|c| Some(c.as_str()) != series.as_deref()) {
                if exists(&x) && numeric(&x) && !y.contains(&x) {
                    y.insert(0, x.clone());
                }
                x = (*label).clone();
            }
        }
        y.retain(|c| c != &x && numeric(c));
        if y.is_empty() {
            y = num_cols.iter().take(3).map(|c| (*c).clone()).collect();
        }
        if series.as_deref().is_some_and(|s| s == x || !exists(s) || numeric(s)) {
            series = None;
        }
        if series.is_some() {
            y.truncate(1);
        }
        if series.is_none() {
            kind = match kind.as_str() {
                "stacked-bar" => "bar".into(),
                "stacked-area" => "area".into(),
                k => k.into(),
            };
        }
        if !exists(&x) || numeric(&x) || y.is_empty() {
            kind = "table".into();
        }
    } else if kind == "scatter" {
        y.retain(|c| numeric(c));
        if !numeric(&x) || y.is_empty() {
            match num_cols.as_slice() {
                [a, b, ..] => {
                    x = (*a).clone();
                    y = vec![(*b).clone()];
                }
                _ => kind = "table".into(),
            }
        }
    } else if kind == "kpi" {
        y.retain(|c| numeric(c));
        if y.is_empty() {
            y = num_cols.iter().take(4).map(|c| (*c).clone()).collect();
        }
        if y.is_empty() {
            kind = "table".into();
        }
    }

    let fitted = json!({ "type": kind, "x": x, "y": y, "series": series });
    let changed = (kind, x, y, series) != original;
    let note = changed.then(|| {
        format!(
            "Chart hint adjusted to the result columns: type={}, x={}, y={}{}",
            fitted["type"].as_str().unwrap_or(""),
            fitted["x"].as_str().unwrap_or(""),
            fitted["y"],
            fitted["series"]
                .as_str()
                .map(|s| format!(", series={s}"))
                .unwrap_or_default()
        )
    });
    (fitted, note)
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
            let (chart, adjusted) = fit_chart(&chart, &result.columns, &result.rows);
            let ui = merge(
                &common,
                json!({ "ok": true, "chart": chart, "columns": result.columns, "rows": result.rows, "truncated": result.truncated, "elapsedMs": result.elapsed_ms }),
            );
            let model = json!({
                "chartAdjusted": adjusted,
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

    fn cols(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn swapped_horizontal_bar_axes_are_fixed() {
        let columns = cols(&["subcategory", "revenue_2023", "growth_pct"]);
        let rows = vec![
            vec![json!("Fans"), json!(10.5), json!(6.2)],
            vec![json!("Lamps"), json!(3), json!(-8.8)],
        ];
        let hint = json!({ "type": "horizontal-bar", "x": "growth_pct", "y": "subcategory" });
        let (chart, note) = fit_chart(&normalize_chart(&hint), &columns, &rows);
        assert_eq!(chart["x"], "subcategory");
        assert_eq!(chart["y"], json!(["growth_pct"]));
        assert_eq!(chart["type"], "horizontal-bar");
        assert!(note.is_some());
    }

    #[test]
    fn good_hints_are_kept_and_unplottable_become_tables() {
        let columns = cols(&["country", "revenue"]);
        let rows = vec![vec![json!("Italy"), json!(1.0)]];
        let hint = normalize_chart(&json!({ "type": "bar", "x": "country", "y": ["revenue"] }));
        let (chart, note) = fit_chart(&hint, &columns, &rows);
        assert_eq!(chart, hint);
        assert!(note.is_none());

        let columns = cols(&["a", "b"]);
        let rows = vec![vec![json!("x"), json!("y")]];
        let (chart, _) = fit_chart(&hint, &columns, &rows);
        assert_eq!(chart["type"], "table");
    }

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
