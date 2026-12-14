//! Builds the DuckDB warehouse from the Contoso V2 Parquet files.
//!
//! Tables keep the dataset's own names; descriptions go into DuckDB `COMMENT`s so the
//! schema describes itself to the model (`describe_schema` reads them back).

use std::path::Path;

use duckdb::Connection;

use super::{WarehouseConfig, WarehouseError};

/// (table, parquet file, description)
const TABLES: &[(&str, &str, &str)] = &[
    (
        "sales",
        "sales",
        "One row per order line, with the order's date, customer, store, product, quantity, prices, cost and currency. The main fact table for revenue, cost and margin.",
    ),
    (
        "orders",
        "orders",
        "Order headers: customer, store, order and delivery dates, currency.",
    ),
    (
        "orderrows",
        "orderrows",
        "Order lines: product, quantity, unit price, net price, unit cost.",
    ),
    (
        "customer",
        "customer",
        "Customers (fictitious but realistic): demographics and geography.",
    ),
    (
        "store",
        "store",
        "Physical and online stores: country, state, size, open/close dates, status.",
    ),
    (
        "product",
        "product",
        "Product catalog: brand, manufacturer, category, subcategory, list cost and price.",
    ),
    (
        "date",
        "date",
        "Calendar table: year, quarter, month, day of week, working day.",
    ),
    (
        "currencyexchange",
        "currencyexchange",
        "Daily exchange rates between currencies.",
    ),
];

/// Column descriptions, matched case-insensitively and ignoring `_`/spaces.
const COLUMNS: &[(&str, &str)] = &[
    ("orderkey", "Order identifier"),
    ("linenumber", "Line number inside the order"),
    ("orderdate", "Date the order was placed"),
    ("deliverydate", "Date the order was delivered"),
    ("customerkey", "Customer id (joins customer.customerkey)"),
    ("storekey", "Store id (joins store.storekey)"),
    ("productkey", "Product id (joins product.productkey)"),
    ("quantity", "Units sold in the line"),
    ("unitprice", "List price per unit, in USD"),
    ("netprice", "Price actually charged per unit after discounts, in USD"),
    ("unitcost", "Cost per unit, in USD"),
    ("currencycode", "Currency the customer paid in"),
    ("exchangerate", "USD to the order currency rate on the order date"),
    ("countryname", "Store country"),
    ("countrycode", "Store country code"),
    ("squaremeters", "Store floor area in square meters"),
    ("opendate", "Date the store opened"),
    ("closedate", "Date the store closed (null if open)"),
    ("brand", "Product brand"),
    ("manufacturer", "Product manufacturer"),
    ("categoryname", "Product category"),
    ("subcategoryname", "Product subcategory"),
    ("productname", "Product name"),
    ("continent", "Customer continent"),
    ("birthday", "Customer birth date (personal data)"),
    ("age", "Customer age in years"),
    ("givenname", "Customer first name (personal data)"),
    ("surname", "Customer last name (personal data)"),
];

/// Creates (or recreates) the warehouse file from the Parquet folder.
pub fn setup_warehouse(config: &WarehouseConfig) -> Result<Vec<(String, i64)>, WarehouseError> {
    let parquet_dir = Path::new(&config.parquet_dir);
    for (_, file, _) in TABLES {
        let path = parquet_dir.join(format!("{file}.parquet"));
        if !path.exists() {
            return Err(WarehouseError::Duck(format!("missing {}", path.display())));
        }
    }

    let db_path = Path::new(&config.path);
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| WarehouseError::Duck(e.to_string()))?;
    }
    let _ = std::fs::remove_file(db_path);
    let connection = Connection::open(db_path)?;

    let mut counts = Vec::new();
    for (table, file, description) in TABLES {
        let source = parquet_dir.join(format!("{file}.parquet"));
        connection.execute_batch(&format!(
            "CREATE TABLE \"{table}\" AS SELECT * FROM read_parquet('{}');
             COMMENT ON TABLE \"{table}\" IS '{}';",
            source.display(),
            description.replace('\'', "''"),
        ))?;
        comment_columns(&connection, table)?;
        let rows: i64 = connection.query_row(&format!("SELECT count(*) FROM \"{table}\""), [], |r| r.get(0))?;
        counts.push(((*table).to_owned(), rows));
    }
    connection.execute_batch("CHECKPOINT;")?;
    Ok(counts)
}

fn comment_columns(connection: &Connection, table: &str) -> Result<(), WarehouseError> {
    let mut statement = connection
        .prepare("SELECT column_name FROM information_schema.columns WHERE table_name = ? ORDER BY ordinal_position")?;
    let columns: Vec<String> = statement
        .query_map([table], |row| row.get(0))?
        .collect::<Result<_, _>>()?;

    for column in columns {
        let key = normalize(&column);
        if let Some((_, text)) = COLUMNS.iter().find(|(name, _)| *name == key) {
            connection.execute_batch(&format!(
                "COMMENT ON COLUMN \"{table}\".\"{column}\" IS '{}';",
                text.replace('\'', "''")
            ))?;
        }
    }
    Ok(())
}

fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}
