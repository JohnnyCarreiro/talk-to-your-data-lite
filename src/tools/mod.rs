//! Generative UI tools. Each tool has a React component with the SAME name
//! (`resources/js/tools/`): what `execute` returns as `ui` is exactly what the
//! component receives; `model` is the short summary the LLM reads.

pub mod catalog;
mod charts;
pub mod drilldown;
mod next_steps;
mod sql;

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::analytics::Warehouse;
use crate::llm::ToolSpec;

/// What a tool call produced: full output for the UI, summary for the model.
#[derive(Debug, Clone)]
pub struct ToolResult {
    pub ui: Value,
    pub model: String,
    pub is_error: bool,
}

impl ToolResult {
    pub fn ok(ui: Value, model: Value) -> Self {
        Self {
            ui,
            model: model.to_string(),
            is_error: false,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        let message = message.into();
        Self {
            ui: json!({ "error": message }),
            model: json!({ "error": message }).to_string(),
            is_error: true,
        }
    }
}

/// Per-message state (free SQL failures are counted per answer).
#[derive(Debug, Default)]
pub struct ToolState {
    pub sql_failures: usize,
}

pub fn specs() -> Vec<ToolSpec> {
    vec![
        charts::kpi_summary_spec(),
        charts::rank_by_spec(),
        charts::trend_over_time_spec(),
        charts::compare_scatter_spec(),
        sql::describe_schema_spec(),
        sql::run_query_spec(),
        next_steps::spec(),
    ]
}

pub async fn execute(name: &str, args: Value, state: &mut ToolState) -> ToolResult {
    let warehouse = Warehouse::from_env();
    match name {
        "kpi_summary" => with_input(args, async |i| charts::kpi_summary(&warehouse, i).await).await,
        "rank_by" => with_input(args, async |i| charts::rank_by(&warehouse, i).await).await,
        "trend_over_time" => with_input(args, async |i| charts::trend_over_time(&warehouse, i).await).await,
        "compare_scatter" => with_input(args, async |i| charts::compare_scatter(&warehouse, i).await).await,
        "describe_schema" => with_input(args, async |i| sql::describe_schema(&warehouse, i).await).await,
        "run_query" => match parse(args) {
            Ok(input) => sql::run_query(&warehouse, input, state).await,
            Err(error) => error,
        },
        "suggest_next_steps" => with_input(args, async |i| next_steps::execute(i)).await,
        other => ToolResult::error(format!("Unknown tool `{other}`. Use one of the listed tools.")),
    }
}

fn parse<T: DeserializeOwned>(args: Value) -> Result<T, ToolResult> {
    serde_json::from_value(args).map_err(|e| {
        ToolResult::error(format!(
            "Invalid input: {e}. Fix the arguments and call the tool again."
        ))
    })
}

async fn with_input<T: DeserializeOwned>(args: Value, run: impl AsyncFnOnce(T) -> ToolResult) -> ToolResult {
    match parse(args) {
        Ok(input) => run(input).await,
        Err(error) => error,
    }
}

/// Accepts 10, "10" or 10.0 for integer presentation hints; clamps to the range.
pub(crate) fn lenient_usize(value: &Value, min: usize, max: usize, default: usize) -> usize {
    let n = match value {
        Value::Number(n) => n.as_f64().map(|f| f.round() as i64),
        Value::String(s) => s.trim().parse::<f64>().ok().map(|f| f.round() as i64),
        _ => None,
    };
    n.map_or(default, |n| (n.max(min as i64) as usize).min(max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lenient_ints_never_fail() {
        assert_eq!(lenient_usize(&json!("7"), 1, 20, 10), 7);
        assert_eq!(lenient_usize(&json!(99), 1, 20, 10), 20);
        assert_eq!(lenient_usize(&json!("lots"), 1, 20, 10), 10);
        assert_eq!(lenient_usize(&Value::Null, 1, 20, 10), 10);
    }

    #[test]
    fn every_tool_has_a_schema() {
        for spec in specs() {
            assert_eq!(spec.parameters["type"], "object", "{}", spec.name);
        }
    }
}
