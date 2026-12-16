# ADR-0002 — DuckDB in-process warehouse over Contoso V2

- **Status:** Accepted
- **Date:** 2026-12-14
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

The agent needs a realistic business dataset with enough volume for the speed to be visible (millions of
rows), joinable tables, and zero infrastructure. Contoso V2 (public, fictitious retail company) ships as
Parquet: 1M orders, 2.3M order lines, 2016–2025.

## Decision

We will load the Parquet files into a DuckDB file (`data/contoso.duckdb`) with `cargo run -- data:setup`,
adding `COMMENT`s on tables and columns that the model reads through `describe_schema`. Every query opens a
fresh **read-only** connection with external access disabled (see ADR-0005).

## Alternatives considered

- **PostgreSQL** — a server to run and seed; slower aggregates on a laptop; nothing the demo needs.
- **SQLite** — no columnar engine; aggregates over 2.3M rows would be visibly slow.
- **Querying Parquet directly** — works, but no place for comments and every query pays the scan setup.

## Consequences

- Catalog queries answer in hundreds of milliseconds; the stats line shows the database is never the bottleneck.
- Data files are generated and git-ignored; a fresh clone needs the Parquet download + `data:setup`.
- The schema is self-describing: changing a comment in `analytics/setup.rs` changes what the model knows.

## References

- [SRS + SAD](../srs+sad.md)
