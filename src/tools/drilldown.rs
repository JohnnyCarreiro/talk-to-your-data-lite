//! Chart click = fast path: no LLM. The clicked item (dimension = value) plus the
//! chart's filters become a small dashboard — KPIs, yearly trend, top products —
//! built from the same catalog SQL the tools use.

use serde::Deserialize;
use serde_json::{Value, json};

use super::catalog::{self, FROM, Filters};
use crate::analytics::{Warehouse, WarehouseError};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrilldownRequest {
    pub dimension: String,
    pub value: String,
    #[serde(default)]
    pub filters: Filters,
}

const KPIS: &[&str] = &["revenue", "margin_pct", "orders", "avg_order_value"];

fn literal(value: &str) -> String {
    let clean: String = value.chars().filter(|c| !c.is_control()).take(200).collect();
    format!("'{}'", clean.replace('\'', "''"))
}

pub async fn drilldown(warehouse: &Warehouse, request: &DrilldownRequest) -> Result<Value, WarehouseError> {
    let dimension = catalog::dimension(&request.dimension)
        .ok_or_else(|| WarehouseError::Duck(format!("unknown dimension `{}`", request.dimension)))?;
    let item = format!("({}) = {}", dimension.sql, literal(&request.value));
    let base = request.filters.where_sql();
    let where_sql = if base.is_empty() {
        format!("WHERE {item}")
    } else {
        format!("{base} AND {item}")
    };

    let metrics: Vec<&catalog::Metric> = KPIS.iter().filter_map(|k| catalog::metric(k)).collect();
    let kpi_sql = format!(
        "SELECT {} {FROM} {where_sql}",
        metrics
            .iter()
            .map(|m| format!("{} AS \"{}\"", m.sql, m.key))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let revenue = catalog::metric("revenue").map_or("0", |m| m.sql);
    let trend_sql = format!(
        "SELECT strftime(s.OrderDate, '%Y') AS period, {revenue} AS value {FROM} {where_sql} GROUP BY 1 ORDER BY 1"
    );
    let products_sql = format!(
        "SELECT p.ProductName AS label, {revenue} AS value {FROM} {where_sql} GROUP BY 1 ORDER BY 2 DESC NULLS LAST LIMIT 10"
    );

    let (kpis, trend, products) = tokio::try_join!(
        warehouse.query(&kpi_sql),
        warehouse.query(&trend_sql),
        warehouse.query(&products_sql)
    )?;

    let cards: Vec<Value> = metrics
        .iter()
        .enumerate()
        .map(|(i, m)| json!({ "metric": m.key, "label": m.label, "format": m.format, "value": kpis.rows.first().map(|r| r[i].clone()) }))
        .collect();

    Ok(json!({
        "dimension": dimension.key,
        "dimensionLabel": dimension.label,
        "value": request.value,
        "cards": cards,
        "trend": trend.rows.iter().map(|r| json!({ "period": r[0], "value": r[1] })).collect::<Vec<_>>(),
        "topProducts": products.rows.iter().map(|r| json!({ "label": r[0], "value": r[1] })).collect::<Vec<_>>(),
    }))
}
