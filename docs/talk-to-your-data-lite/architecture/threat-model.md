# Talk to Your Data Lite — Threat Model

Kept because the demo turns **untrusted chat input** into model-written SQL and calls a paid-capable LLM
API with a secret key. Scope: the demo as it runs locally or behind a private link. Status: 2026-12-16.

## What this project defends against (in scope)

| # | Threat | Defense |
|---|--------|---------|
| T1 | Prompt injection makes the model write data (`DELETE`, `DROP`, `ATTACH`, `COPY ... TO`) | DuckDB connection opened **read-only** with external access disabled; one statement, SELECT/WITH/FROM only ([ADR-0005](adrs/0005-read-only-sql-guardrails.md)). Tested in `analytics::tests` |
| T2 | Model reads files or the network through DuckDB (`read_csv('/etc/...')`, `httpfs`) | `enable_external_access = false` and `lock_configuration = true` on every connection, so the SQL cannot turn access back on |
| T3 | Runaway query (cross join, huge result) hangs the server or the browser | `QUERY_TIMEOUT_MS` interrupts DuckDB; `QUERY_MAX_ROWS` caps rows to the UI; the model only receives a summary |
| T4 | Personal data dumped through free SQL ("list our customers' names and addresses") | Column-name block on `customer` names, address, birthday and coordinates; catalog only aggregates; system prompt says to aggregate. QA conversation covers it |
| T5 | SQL injection through catalog filters / drill-down values | Every value becomes an escaped literal (quotes doubled, control chars removed, length capped); dimensions and metrics come from a closed list |
| T6 | Cross-site page posts to `/api/chat` from the user's browser | Same-origin check: a browser `Origin` must match `Host`, else 403 |
| T7 | Agent loops forever or a model stalls | `LLM_MAX_STEPS` (8), SQL failure budget (3), first-chunk (60 s) and idle (90 s) stream timeouts |
| T8 | LLM key leaks through the repo | Key only in `.env` (git-ignored); `.env.example` has no values; the key is never logged |
| T9 | Model output rendered as HTML (XSS) | Text rendered as Markdown by assistant-ui (no raw HTML); chart labels rendered as text by Recharts |

## Out of scope (not defended against)

| # | Non-goal | Mitigation suggestion |
|---|----------|------------------------|
| N1 | Abuse of the LLM key / cost if the demo is public (no auth, no rate limit) | Keep the demo private or behind a link; add rate limiting and a spend cap at the provider before exposing it |
| N2 | Per-user row/column security, roles, masking | MVP permissions engine (out of scope here, see SRS §1.5) |
| N3 | Model answers that are wrong but well-formed | Prompt rule "only numbers returned by tools"; SQL view and trace for review; human judgment |
| N4 | Denial of service by many concurrent chats | Single-node demo; a reverse proxy with limits if exposed |
| N5 | Sensitive content in trace files (`storage/app/traces`) | Git-ignored; delete them before sharing a machine or a backup |

## Trust assumptions

- The **operator** (whoever runs the server and holds `.env`) is trusted.
- The **chat user** is not trusted: everything they type, and everything the model derives from it (tool
  arguments, SQL), is untrusted input checked in code.
- The **LLM provider** is trusted to process the questions and the tool summaries (which include aggregated
  business numbers from the dataset). The dataset is public and fictitious, so no real data leaves the machine.
- The **Contoso dataset** is trusted static data.

## Security-relevant defaults

| Setting | Default | Where |
|---------|---------|-------|
| DuckDB access mode | read-only, external access off, configuration locked | `analytics::open_read_only` |
| `QUERY_MAX_ROWS` / `QUERY_TIMEOUT_MS` | 2000 / 8000 ms | `.env.example` |
| `LLM_MAX_STEPS` | 8 | `.env.example` |
| SQL failures per turn | 3 | `tools/sql.rs` (`MAX_SQL_FAILURES`) |
| Show SQL / Show stats | off | browser localStorage |
| API origin check | same-origin | `http/handlers/chat.rs` |
| Ports | server 3333, Vite 3000 | `SERVER_PORT`, `VITE_PORT` |
