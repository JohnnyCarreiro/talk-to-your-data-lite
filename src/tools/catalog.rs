//! Closed vocabulary of the catalog tools: the model picks enum keys, the SQL
//! fragments are fixed here. No model-written SQL reaches these queries.

use serde::{Deserialize, Serialize};

/// How a metric's value should be displayed.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Currency,
    Number,
    Percent,
    Days,
}

pub struct Metric {
    pub key: &'static str,
    pub label: &'static str,
    pub sql: &'static str,
    pub format: Format,
}

pub const METRICS: &[Metric] = &[
    Metric {
        key: "revenue",
        label: "Revenue",
        sql: "SUM(s.Quantity * s.NetPrice)",
        format: Format::Currency,
    },
    Metric {
        key: "cost",
        label: "Cost",
        sql: "SUM(s.Quantity * s.UnitCost)",
        format: Format::Currency,
    },
    Metric {
        key: "margin",
        label: "Gross margin",
        sql: "SUM(s.Quantity * (s.NetPrice - s.UnitCost))",
        format: Format::Currency,
    },
    Metric {
        key: "margin_pct",
        label: "Margin %",
        sql: "SUM(s.Quantity * (s.NetPrice - s.UnitCost)) / NULLIF(SUM(s.Quantity * s.NetPrice), 0)",
        format: Format::Percent,
    },
    Metric {
        key: "units",
        label: "Units sold",
        sql: "SUM(s.Quantity)",
        format: Format::Number,
    },
    Metric {
        key: "orders",
        label: "Orders",
        sql: "COUNT(DISTINCT s.OrderKey)",
        format: Format::Number,
    },
    Metric {
        key: "customers",
        label: "Customers",
        sql: "COUNT(DISTINCT s.CustomerKey)",
        format: Format::Number,
    },
    Metric {
        key: "avg_order_value",
        label: "Average order value",
        sql: "SUM(s.Quantity * s.NetPrice) / NULLIF(COUNT(DISTINCT s.OrderKey), 0)",
        format: Format::Currency,
    },
    Metric {
        key: "discount_pct",
        label: "Average discount",
        sql: "1 - SUM(s.Quantity * s.NetPrice) / NULLIF(SUM(s.Quantity * s.UnitPrice), 0)",
        format: Format::Percent,
    },
    Metric {
        key: "delivery_days",
        label: "Average delivery time",
        sql: "AVG(date_diff('day', s.OrderDate, s.DeliveryDate))",
        format: Format::Days,
    },
];

pub struct Dimension {
    pub key: &'static str,
    pub label: &'static str,
    pub sql: &'static str,
}

pub const DIMENSIONS: &[Dimension] = &[
    Dimension {
        key: "country",
        label: "Store country",
        sql: "st.CountryName",
    },
    Dimension {
        key: "state",
        label: "Store state",
        sql: "st.State",
    },
    Dimension {
        key: "store",
        label: "Store",
        sql: "st.Description",
    },
    Dimension {
        key: "category",
        label: "Category",
        sql: "p.CategoryName",
    },
    Dimension {
        key: "subcategory",
        label: "Subcategory",
        sql: "p.SubCategoryName",
    },
    Dimension {
        key: "brand",
        label: "Brand",
        sql: "p.Brand",
    },
    Dimension {
        key: "manufacturer",
        label: "Manufacturer",
        sql: "p.Manufacturer",
    },
    Dimension {
        key: "product",
        label: "Product",
        sql: "p.ProductName",
    },
    Dimension {
        key: "customer_continent",
        label: "Customer continent",
        sql: "c.Continent",
    },
    Dimension {
        key: "customer_country",
        label: "Customer country",
        sql: "c.CountryFull",
    },
    Dimension {
        key: "customer_gender",
        label: "Customer gender",
        sql: "c.Gender",
    },
    Dimension {
        key: "customer_age_band",
        label: "Customer age band",
        sql: "CASE WHEN c.Age < 25 THEN '18-24' WHEN c.Age < 35 THEN '25-34' WHEN c.Age < 45 THEN '35-44' \
              WHEN c.Age < 55 THEN '45-54' WHEN c.Age < 65 THEN '55-64' ELSE '65+' END",
    },
    Dimension {
        key: "currency",
        label: "Currency",
        sql: "s.CurrencyCode",
    },
    Dimension {
        key: "year",
        label: "Year",
        sql: "CAST(year(s.OrderDate) AS VARCHAR)",
    },
    Dimension {
        key: "weekday",
        label: "Day of week",
        sql: "dayname(s.OrderDate)",
    },
];

/// Time grains for trends.
pub const GRAINS: &[(&str, &str)] = &[
    ("year", "strftime(s.OrderDate, '%Y')"),
    ("quarter", "strftime(s.OrderDate, '%Y') || '-Q' || quarter(s.OrderDate)"),
    ("month", "strftime(s.OrderDate, '%Y-%m')"),
];

pub const FROM: &str = "FROM sales s \
    JOIN store st ON st.StoreKey = s.StoreKey \
    JOIN product p ON p.ProductKey = s.ProductKey \
    JOIN customer c ON c.CustomerKey = s.CustomerKey";

pub fn metric(key: &str) -> Option<&'static Metric> {
    METRICS.iter().find(|m| m.key == key)
}

pub fn dimension(key: &str) -> Option<&'static Dimension> {
    DIMENSIONS.iter().find(|d| d.key == key)
}

pub fn grain(key: &str) -> Option<&'static str> {
    GRAINS.iter().find(|(k, _)| *k == key).map(|(_, sql)| *sql)
}

pub fn metric_keys() -> Vec<&'static str> {
    METRICS.iter().map(|m| m.key).collect()
}

pub fn dimension_keys() -> Vec<&'static str> {
    DIMENSIONS.iter().map(|d| d.key).collect()
}

/// The catalog SQL laid out for reading (the "Show SQL" debug view): one clause per line,
/// several statements separated by a blank line.
pub fn display_sql(statements: &[String]) -> String {
    const BREAKS: &[&str] = &[
        " FROM ",
        " LEFT JOIN ",
        " JOIN ",
        " WHERE ",
        " GROUP BY ",
        " HAVING ",
        " ORDER BY ",
        " LIMIT ",
        " SELECT ",
    ];
    statements
        .iter()
        .map(|sql| {
            let mut out = sql.split_whitespace().collect::<Vec<_>>().join(" ");
            for b in BREAKS {
                out = out.replace(b, &format!("\n{}", b.trim_start()));
            }
            out.replace(" AND ", "\n  AND ").replace("\n\n", "\n")
        })
        .collect::<Vec<_>>()
        .join(";\n\n")
}

/// Accepts a year as 2024, 2024.0 or "2024" (models send all three); null or junk is no year.
pub fn lenient_year<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<i32>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value {
        serde_json::Value::Number(n) => n.as_f64().map(|v| v as i32),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    })
}

/// Optional filters shared by every catalog tool. Values become escaped SQL literals.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Filters {
    #[serde(deserialize_with = "lenient_year")]
    pub year_from: Option<i32>,
    #[serde(deserialize_with = "lenient_year")]
    pub year_to: Option<i32>,
    pub countries: Vec<String>,
    pub stores: Vec<String>,
    pub categories: Vec<String>,
    pub subcategories: Vec<String>,
    pub brands: Vec<String>,
    pub customer_continents: Vec<String>,
    /// Values to leave out; same keys as the inclusion lists.
    pub exclude: Exclusions,
    /// Sales channel: `online` (the online store only) or `stores` (physical stores only).
    pub channel: Option<String>,
}

/// Values to leave out of every query (e.g. "without the online store", "without Movie DVD").
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Exclusions {
    pub countries: Vec<String>,
    pub stores: Vec<String>,
    pub categories: Vec<String>,
    pub subcategories: Vec<String>,
    pub brands: Vec<String>,
    pub customer_continents: Vec<String>,
}

const MAX_VALUES: usize = 20;

fn literal(value: &str) -> String {
    let clean: String = value.chars().filter(|c| !c.is_control()).take(120).collect();
    format!("'{}'", clean.replace('\'', "''"))
}

fn in_list(column: &str, values: &[String]) -> Option<String> {
    list(column, "IN", values)
}

fn not_in_list(column: &str, values: &[String]) -> Option<String> {
    list(column, "NOT IN", values)
}

fn list(column: &str, op: &str, values: &[String]) -> Option<String> {
    let values: Vec<String> = values
        .iter()
        .filter(|v| !v.trim().is_empty())
        .take(MAX_VALUES)
        .map(|v| literal(v.trim()))
        .collect();
    (!values.is_empty()).then(|| format!("{column} {op} ({})", values.join(", ")))
}

impl Filters {
    /// `WHERE ...` (or an empty string) for the catalog's `FROM`.
    pub fn where_sql(&self) -> String {
        let mut clauses: Vec<String> = Vec::new();
        if let Some(from) = self.year_from {
            clauses.push(format!("year(s.OrderDate) >= {from}"));
        }
        if let Some(to) = self.year_to {
            clauses.push(format!("year(s.OrderDate) <= {to}"));
        }
        clauses.extend(in_list("st.CountryName", &self.countries));
        clauses.extend(in_list("st.Description", &self.stores));
        clauses.extend(in_list("p.CategoryName", &self.categories));
        clauses.extend(in_list("p.SubCategoryName", &self.subcategories));
        clauses.extend(in_list("p.Brand", &self.brands));
        clauses.extend(in_list("c.Continent", &self.customer_continents));
        let ex = &self.exclude;
        clauses.extend(not_in_list("st.CountryName", &ex.countries));
        clauses.extend(not_in_list("st.Description", &ex.stores));
        clauses.extend(not_in_list("p.CategoryName", &ex.categories));
        clauses.extend(not_in_list("p.SubCategoryName", &ex.subcategories));
        clauses.extend(not_in_list("p.Brand", &ex.brands));
        clauses.extend(not_in_list("c.Continent", &ex.customer_continents));
        match self.channel.as_deref().map(str::to_ascii_lowercase).as_deref() {
            Some("online") => clauses.push("st.CountryName = 'Online'".into()),
            Some("stores" | "store" | "physical" | "offline") => clauses.push("st.CountryName <> 'Online'".into()),
            _ => {}
        }
        if clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", clauses.join(" AND "))
        }
    }

    /// JSON Schema of the filters, shared by the tools' input schemas.
    pub fn schema() -> serde_json::Value {
        let list =
            |what: &str| serde_json::json!({ "type": "array", "items": { "type": "string" }, "description": what });
        serde_json::json!({
            "type": "object",
            "description": "Optional filters. Use exact names as they appear in the data.",
            "properties": {
                "yearFrom": { "type": "integer", "description": "First order year (inclusive)" },
                "yearTo": { "type": "integer", "description": "Last order year (inclusive)" },
                "countries": list("Store countries, e.g. [\"Germany\", \"United States\"]"),
                "stores": list("Store names"),
                "categories": list("Product categories, e.g. [\"Computers\"]"),
                "subcategories": list("Product subcategories"),
                "brands": list("Product brands"),
                "customerContinents": list("Customer continents: Europe, North America, Australia"),
                "exclude": {
                    "type": "object",
                    "description": "Values to LEAVE OUT (\"without X\", \"excluding X\"). Same keys as above.",
                    "properties": {
                        "countries": list("Store countries to exclude"),
                        "stores": list("Store names to exclude"),
                        "categories": list("Product categories to exclude"),
                        "subcategories": list("Product subcategories to exclude, e.g. [\"Movie DVD\"]"),
                        "brands": list("Product brands to exclude"),
                        "customerContinents": list("Customer continents to exclude")
                    }
                },
                "channel": {
                    "type": "string",
                    "enum": ["online", "stores"],
                    "description": "online = only the online store; stores = only physical stores (\"without online\")"
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn years_may_come_as_text() {
        let filters: Filters =
            serde_json::from_value(serde_json::json!({ "yearFrom": "2023", "yearTo": 2024.0 })).unwrap();
        assert_eq!((filters.year_from, filters.year_to), (Some(2023), Some(2024)));
        let none: Filters = serde_json::from_value(serde_json::json!({ "yearFrom": null })).unwrap();
        assert_eq!(none.year_from, None);
    }

    #[test]
    fn filters_escape_quotes_and_drop_blanks() {
        let filters = Filters {
            countries: vec!["O'Brien land".into(), " ".into()],
            year_from: Some(2020),
            ..Default::default()
        };
        assert_eq!(
            filters.where_sql(),
            "WHERE year(s.OrderDate) >= 2020 AND st.CountryName IN ('O''Brien land')"
        );
    }

    #[test]
    fn exclusions_and_channel_become_not_in() {
        let filters = Filters {
            exclude: Exclusions {
                subcategories: vec!["Movie DVD".into()],
                ..Default::default()
            },
            channel: Some("stores".into()),
            ..Default::default()
        };
        assert_eq!(
            filters.where_sql(),
            "WHERE p.SubCategoryName NOT IN ('Movie DVD') AND st.CountryName <> 'Online'"
        );
    }

    #[test]
    fn empty_filters_have_no_where() {
        assert_eq!(Filters::default().where_sql(), "");
    }

    #[test]
    fn catalog_keys_are_unique() {
        let mut keys = metric_keys();
        keys.dedup();
        assert_eq!(keys.len(), METRICS.len());
        assert!(dimension("store").is_some() && metric("margin").is_some() && grain("month").is_some());
    }
}
