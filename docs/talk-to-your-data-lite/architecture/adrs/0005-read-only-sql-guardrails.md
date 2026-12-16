# ADR-0005 — Guardrails in code for model-written SQL

- **Status:** Accepted
- **Date:** 2026-12-14
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

`run_query` executes SQL written by a model from untrusted chat input. The prompt alone cannot be trusted
to keep queries safe; the demo must show that the code holds the keys.

## Decision

We will enforce, in code: a **read-only** DuckDB connection with external access disabled; exactly **one**
statement starting with SELECT / WITH / FROM; a **row cap** (`QUERY_MAX_ROWS`, 2000) and a **timeout**
(`QUERY_TIMEOUT_MS`, 8 s) that interrupts DuckDB; a **block on personal-data columns** of `customer`
(names, address, birthday, coordinates); and a **failure budget** of 3 per turn. Errors go back to the model
with a hint so it can fix the query (self-correction). Catalog SQL escapes every value as a literal.

## Alternatives considered

- **Trust the prompt** — one jailbreak away from a write or a data dump.
- **A SQL parser / allow-list of tables** — stronger, but heavy for a demo; the read-only connection is the real guard.

## Consequences

- Writes are impossible even if the model tries; the 'single SELECT' check only makes errors clearer.
- The personal-data block is a column-name check, not row/column security per user — that belongs to the MVP's permissions engine.
- Self-correction is visible in the UI ('Attempt 2') and in the trace.

## References

- [SRS + SAD](../srs+sad.md)
