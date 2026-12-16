//! Catalog tools: fixed SQL from the closed vocabulary in `catalog.rs`.

use serde::Deserialize;
use serde_json::{Value, json};

use super::catalog::{self, FROM, Filters};
use super::{ToolResult, lenient_usize};
use crate::analytics::{QueryResult, Warehouse};
use crate::llm::ToolSpec;

const MAX_RANK: usize = 25;
const MAX_PIE: usize = 6;
const MAX_SERIES: usize = 6;
const MAX_POINTS: usize = 300;

fn summary(title: &str, result: &QueryResult, sample: usize, extra: Value) -> Value {
    json!({
        "title": title,
        "columns": result.columns,
        "totalRows": result.rows.len(),
        "sample": result.rows.iter().take(sample).collect::<Vec<_>>(),
        "extra": extra,
        "note": "The user already sees the full chart. Comment on 1-3 highlights in 1-3 sentences, without repeating the table.",
    })
}

fn unknown(kind: &str, value: &str, valid: &[&str]) -> ToolResult {
    ToolResult::error(format!("Unknown {kind} `{value}`. Valid values: {}.", valid.join(", ")))
}

fn pick<'a>(value: &'a Option<String>, allowed: &[&str], default: &'a str) -> &'a str {
    value.as_deref().filter(|v| allowed.contains(v)).unwrap_or(default)
}

// ---------------------------------------------------------------- kpi_summary

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KpiInput {
    title: String,
    metrics: Vec<String>,
    /// Compare this year with the previous one.
    year: Option<i32>,
    #[serde(default)]
    filters: Filters,
}

pub fn kpi_summary_spec() -> ToolSpec {
    ToolSpec {
        name: "kpi_summary",
        description:
            "Headline KPI cards (e.g. revenue, margin %, orders, average order value). With `year`, each card \
                      compares that year with the previous one (growth %). Use for 'how are we doing', overviews and \
                      single numbers."
                .into(),
        parameters: json!({
            "type": "object",
            "required": ["title", "metrics"],
            "properties": {
                "title": { "type": "string", "description": "Short title, in the response language" },
                "metrics": { "type": "array", "minItems": 1, "maxItems": 6, "items": { "type": "string", "enum": catalog::metric_keys() } },
                "year": { "type": "integer", "description": "Optional: year to show, compared with the year before (data: 2016-2025)" },
                "filters": Filters::schema()
            }
        }),
    }
}

pub async fn kpi_summary(warehouse: &Warehouse, input: KpiInput) -> ToolResult {
    let mut metrics = Vec::new();
    for key in input.metrics.iter().take(6) {
        match catalog::metric(key) {
            Some(m) => metrics.push(m),
            None => return unknown("metric", key, &catalog::metric_keys()),
        }
    }
    if metrics.is_empty() {
        return ToolResult::error("Pass at least one metric.");
    }

    let select = |filters: &Filters| {
        let columns: Vec<String> = metrics.iter().map(|m| format!("{} AS \"{}\"", m.sql, m.key)).collect();
        format!("SELECT {} {FROM} {}", columns.join(", "), filters.where_sql())
    };

    let current_filters = match input.year {
        Some(y) => Filters {
            year_from: Some(y),
            year_to: Some(y),
            ..input.filters.clone()
        },
        None => input.filters.clone(),
    };
    let mut shown_sql = vec![select(&current_filters)];
    let current = match warehouse.query(&shown_sql[0]).await {
        Ok(r) => r,
        Err(e) => return ToolResult::error(e.to_string()),
    };
    let previous = match input.year {
        Some(y) => {
            let filters = Filters {
                year_from: Some(y - 1),
                year_to: Some(y - 1),
                ..input.filters.clone()
            };
            shown_sql.push(select(&filters));
            warehouse.query(&select(&filters)).await.ok()
        }
        None => None,
    };

    let cards: Vec<Value> = metrics
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let value = current.rows.first().and_then(|r| r[i].as_f64());
            let before = previous.as_ref().and_then(|p| p.rows.first()).and_then(|r| r[i].as_f64());
            let delta = match (value, before) {
                (Some(v), Some(b)) if b != 0.0 => Some((v - b) / b.abs()),
                _ => None,
            };
            json!({ "metric": m.key, "label": m.label, "format": m.format, "value": value, "previous": before, "delta": delta })
        })
        .collect();

    let ui = json!({ "title": input.title, "year": input.year, "cards": cards, "filters": input.filters, "elapsedMs": current.elapsed_ms, "sql": catalog::display_sql(&shown_sql) });
    let model = json!({ "title": input.title, "year": input.year, "cards": cards, "note": "The user sees the cards. Comment briefly." });
    ToolResult::ok(ui, model)
}

// ---------------------------------------------------------------- rank_by

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RankInput {
    title: String,
    dimension: String,
    metric: String,
    #[serde(default)]
    limit: Value,
    #[serde(default)]
    variant: Option<String>,
    #[serde(default)]
    ascending: bool,
    #[serde(default)]
    filters: Filters,
}

const RANK_VARIANTS: &[&str] = &["bar", "horizontal-bar", "pie", "treemap"];

pub fn rank_by_spec() -> ToolSpec {
    ToolSpec {
        name: "rank_by",
        description:
            "Top N (or bottom N) of stores, countries, categories, brands, products, customer segments or years \
                      by a metric. Renders bars, a pie or a treemap."
                .into(),
        parameters: json!({
            "type": "object",
            "required": ["title", "dimension", "metric"],
            "properties": {
                "title": { "type": "string", "description": "Short chart title, in the response language" },
                "dimension": { "type": "string", "enum": catalog::dimension_keys(), "description": "What goes in each bar" },
                "metric": { "type": "string", "enum": catalog::metric_keys() },
                "limit": { "type": "integer", "minimum": 1, "maximum": MAX_RANK, "default": 10 },
                "ascending": { "type": "boolean", "description": "true for the bottom N (worst first)" },
                "variant": { "type": "string", "enum": RANK_VARIANTS, "default": "bar",
                             "description": "pie only for composition with few slices (max 6); treemap for composition with many items; horizontal-bar for long names" },
                "filters": Filters::schema()
            }
        }),
    }
}

pub async fn rank_by(warehouse: &Warehouse, input: RankInput) -> ToolResult {
    let Some(dimension) = catalog::dimension(&input.dimension) else {
        return unknown("dimension", &input.dimension, &catalog::dimension_keys());
    };
    let Some(metric) = catalog::metric(&input.metric) else {
        return unknown("metric", &input.metric, &catalog::metric_keys());
    };
    let variant = pick(&input.variant, RANK_VARIANTS, "bar");
    let mut limit = lenient_usize(&input.limit, 1, MAX_RANK, 10);
    if variant == "pie" {
        limit = limit.min(MAX_PIE);
    }
    let order = if input.ascending { "ASC" } else { "DESC" };

    let sql = format!(
        "SELECT {d} AS label, {m} AS value {FROM} {w} GROUP BY 1 HAVING label IS NOT NULL ORDER BY 2 {order} NULLS LAST LIMIT {limit}",
        d = dimension.sql,
        m = metric.sql,
        w = input.filters.where_sql(),
    );
    let result = match warehouse.query(&sql).await {
        Ok(r) => r,
        Err(e) => return ToolResult::error(e.to_string()),
    };
    let rows: Vec<Value> = result
        .rows
        .iter()
        .map(|r| json!({ "label": r[0], "value": r[1] }))
        .collect();

    let ui = json!({
        "title": input.title, "variant": variant,
        "dimension": dimension.key, "dimensionLabel": dimension.label,
        "metric": metric.key, "metricLabel": metric.label, "format": metric.format,
        "rows": rows, "filters": input.filters, "elapsedMs": result.elapsed_ms, "sql": catalog::display_sql(&[sql]),
    });
    ToolResult::ok(ui, summary(&input.title, &result, 5, json!({ "metric": metric.label })))
}

// ---------------------------------------------------------------- trend_over_time

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrendInput {
    title: String,
    metric: String,
    #[serde(default)]
    grain: Option<String>,
    #[serde(default)]
    series_by: Option<String>,
    #[serde(default)]
    series_limit: Value,
    #[serde(default)]
    variant: Option<String>,
    #[serde(default)]
    filters: Filters,
}

const TREND_VARIANTS: &[&str] = &["line", "area", "stacked-area", "bar"];
const TREND_GRAINS: &[&str] = &["year", "quarter", "month"];

pub fn trend_over_time_spec() -> ToolSpec {
    ToolSpec {
        name: "trend_over_time",
        description: "Evolution of a metric by year, quarter or month, optionally one line per country, category, \
                      brand... (the top N by that metric). Renders a line, area, stacked area or bar chart."
            .into(),
        parameters: json!({
            "type": "object",
            "required": ["title", "metric"],
            "properties": {
                "title": { "type": "string", "description": "Short chart title, in the response language" },
                "metric": { "type": "string", "enum": catalog::metric_keys() },
                "grain": { "type": "string", "enum": TREND_GRAINS, "default": "month" },
                "seriesBy": { "type": "string", "enum": catalog::dimension_keys(), "description": "Optional: one line per value of this dimension" },
                "seriesLimit": { "type": "integer", "minimum": 2, "maximum": MAX_SERIES, "default": 4 },
                "variant": { "type": "string", "enum": TREND_VARIANTS, "default": "line", "description": "stacked-area only with seriesBy" },
                "filters": Filters::schema()
            }
        }),
    }
}

pub async fn trend_over_time(warehouse: &Warehouse, input: TrendInput) -> ToolResult {
    let Some(metric) = catalog::metric(&input.metric) else {
        return unknown("metric", &input.metric, &catalog::metric_keys());
    };
    let grain_key = pick(&input.grain, TREND_GRAINS, "month");
    let period = catalog::grain(grain_key).unwrap_or("strftime(s.OrderDate, '%Y-%m')");
    let series_dim = match input.series_by.as_deref() {
        Some(key) => match catalog::dimension(key) {
            Some(d) => Some(d),
            None => return unknown("dimension", key, &catalog::dimension_keys()),
        },
        None => None,
    };
    let mut variant = pick(&input.variant, TREND_VARIANTS, "line");
    if variant == "stacked-area" && series_dim.is_none() {
        variant = "area";
    }
    let where_sql = input.filters.where_sql();

    let sql = match series_dim {
        None => format!(
            "SELECT {period} AS period, 'total' AS series, {m} AS value {FROM} {where_sql} GROUP BY 1, 2 ORDER BY 1",
            m = metric.sql
        ),
        Some(d) => {
            let limit = lenient_usize(&input.series_limit, 2, MAX_SERIES, 4);
            format!(
                "WITH top AS (SELECT {ds} AS series {FROM} {where_sql} GROUP BY 1 ORDER BY {m} DESC NULLS LAST LIMIT {limit}) \
                 SELECT {period} AS period, {ds} AS series, {m} AS value {FROM} {w2} {ds} IN (SELECT series FROM top) \
                 GROUP BY 1, 2 ORDER BY 1, 2",
                ds = d.sql,
                m = metric.sql,
                w2 = if where_sql.is_empty() {
                    "WHERE".to_owned()
                } else {
                    format!("{where_sql} AND")
                },
            )
        }
    };
    let result = match warehouse.query(&sql).await {
        Ok(r) => r,
        Err(e) => return ToolResult::error(e.to_string()),
    };

    // long format (period, series, value) -> wide points for the chart
    let mut series: Vec<String> = Vec::new();
    let mut points: Vec<serde_json::Map<String, Value>> = Vec::new();
    for row in &result.rows {
        let (Some(p), Some(s)) = (row[0].as_str(), row[1].as_str()) else {
            continue;
        };
        if !series.iter().any(|x| x == s) {
            series.push(s.to_owned());
        }
        match points
            .last_mut()
            .filter(|pt| pt.get("period").and_then(Value::as_str) == Some(p))
        {
            Some(point) => {
                point.insert(s.to_owned(), row[2].clone());
            }
            None => {
                let mut point = serde_json::Map::new();
                point.insert("period".into(), json!(p));
                point.insert(s.to_owned(), row[2].clone());
                points.push(point);
            }
        }
    }
    points.truncate(MAX_POINTS);
    // a "trend" with 2-3 periods reads better as grouped bars than as a line
    if points.len() <= 3 && matches!(variant, "line" | "area") {
        variant = "bar";
    }

    let ui = json!({
        "title": input.title, "variant": variant, "grain": grain_key,
        "metric": metric.key, "metricLabel": metric.label, "format": metric.format,
        "seriesBy": series_dim.map(|d| d.key), "seriesLabel": series_dim.map(|d| d.label),
        "series": series, "points": points, "filters": input.filters, "elapsedMs": result.elapsed_ms, "sql": catalog::display_sql(&[sql]),
    });
    let first = points.first().cloned();
    let last = points.last().cloned();
    ToolResult::ok(
        ui,
        json!({ "title": input.title, "series": series, "periods": points.len(), "first": first, "last": last,
                "note": "The user already sees the chart. Comment on the trend in 1-3 sentences." }),
    )
}

// ---------------------------------------------------------------- compare_scatter

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScatterInput {
    title: String,
    dimension: String,
    x: String,
    y: String,
    #[serde(default)]
    size: Option<String>,
    #[serde(default)]
    limit: Value,
    #[serde(default)]
    filters: Filters,
}

pub fn compare_scatter_spec() -> ToolSpec {
    ToolSpec {
        name: "compare_scatter",
        description:
            "Compares two metrics across items of a dimension (e.g. stores: revenue × margin %, bubble size = \
                      orders). Renders a scatter or bubble chart. Good for finding outliers and trade-offs."
                .into(),
        parameters: json!({
            "type": "object",
            "required": ["title", "dimension", "x", "y"],
            "properties": {
                "title": { "type": "string", "description": "Short chart title, in the response language" },
                "dimension": { "type": "string", "enum": catalog::dimension_keys(), "description": "Each point is one of these" },
                "x": { "type": "string", "enum": catalog::metric_keys() },
                "y": { "type": "string", "enum": catalog::metric_keys() },
                "size": { "type": "string", "enum": catalog::metric_keys(), "description": "Optional bubble size" },
                "limit": { "type": "integer", "minimum": 5, "maximum": 200, "default": 60, "description": "Top items by x" },
                "filters": Filters::schema()
            }
        }),
    }
}

pub async fn compare_scatter(warehouse: &Warehouse, input: ScatterInput) -> ToolResult {
    let Some(dimension) = catalog::dimension(&input.dimension) else {
        return unknown("dimension", &input.dimension, &catalog::dimension_keys());
    };
    let (Some(x), Some(y)) = (catalog::metric(&input.x), catalog::metric(&input.y)) else {
        return unknown("metric", &format!("{} / {}", input.x, input.y), &catalog::metric_keys());
    };
    let size = input.size.as_deref().and_then(catalog::metric);
    let limit = lenient_usize(&input.limit, 5, 200, 60);

    let sql = format!(
        "SELECT {d} AS label, {xs} AS x, {ys} AS y, {ss} AS size {FROM} {w} GROUP BY 1 HAVING label IS NOT NULL ORDER BY 2 DESC NULLS LAST LIMIT {limit}",
        d = dimension.sql,
        xs = x.sql,
        ys = y.sql,
        ss = size.map_or("NULL", |s| s.sql),
        w = input.filters.where_sql(),
    );
    let result = match warehouse.query(&sql).await {
        Ok(r) => r,
        Err(e) => return ToolResult::error(e.to_string()),
    };
    let points: Vec<Value> = result
        .rows
        .iter()
        .map(|r| json!({ "label": r[0], "x": r[1], "y": r[2], "size": r[3] }))
        .collect();

    let ui = json!({
        "title": input.title, "variant": if size.is_some() { "bubble" } else { "scatter" },
        "dimension": dimension.key, "dimensionLabel": dimension.label,
        "x": { "key": x.key, "label": x.label, "format": x.format },
        "y": { "key": y.key, "label": y.label, "format": y.format },
        "size": size.map(|s| json!({ "key": s.key, "label": s.label, "format": s.format })),
        "points": points, "filters": input.filters, "elapsedMs": result.elapsed_ms, "sql": catalog::display_sql(&[sql]),
    });
    ToolResult::ok(
        ui,
        summary(&input.title, &result, 8, json!({ "x": x.label, "y": y.label })),
    )
}
