use laravel::console::{Console, command};

use crate::analytics::{WarehouseConfig, setup_warehouse};

/// Build the DuckDB warehouse from the Contoso V2 Parquet files.
#[command("data:setup")]
async fn data_setup(console: &mut Console) -> laravel::Result<()> {
    let config = laravel::config().section::<WarehouseConfig>().clone();
    console.info(format!(
        "Loading Parquet from `{}` into `{}`...",
        config.parquet_dir, config.path
    ));

    let counts = tokio::task::spawn_blocking(move || setup_warehouse(&config))
        .await
        .map_err(|e| laravel::Error::msg(e.to_string()))?
        .map_err(|e| laravel::Error::msg(e.to_string()))?;

    for (table, rows) in counts {
        console.line(format!("  {table:<18} {rows:>12} rows"));
    }
    console.success("Warehouse ready.");
    Ok(())
}

/// Print the warehouse schema (tables, columns, comments).
#[command("data:describe")]
async fn data_describe(console: &mut Console) -> laravel::Result<()> {
    let tables = crate::analytics::Warehouse::from_env().describe(None).await?;
    for table in tables {
        console.line(format!(
            "{} ({} rows) -- {}",
            table.name,
            table.rows.unwrap_or(0),
            table.comment.unwrap_or_default()
        ));
        for c in table.columns {
            console.line(format!(
                "    {} {}{}",
                c.name,
                c.data_type,
                c.comment.map(|t| format!(" -- {t}")).unwrap_or_default()
            ));
        }
    }
    Ok(())
}

/// Run a read-only SQL query against the warehouse and print the rows.
#[command("data:query")]
async fn data_query(
    /// The SELECT to run.
    sql: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let result = crate::analytics::Warehouse::from_env().query(&sql).await?;
    console.line(result.columns.join(" | "));
    for row in result.rows.iter().take(50) {
        console.line(row.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" | "));
    }
    console.line(format!("({} rows, {} ms)", result.rows.len(), result.elapsed_ms));
    Ok(())
}
