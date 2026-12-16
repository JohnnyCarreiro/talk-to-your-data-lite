# Talk to Your Data Lite — SRS + SAD (combined)

Prototype tier: requirements (SRS) and architecture (SAD) live in one file, with the domain design and
functionalities absorbed in §3. Promote to separate `srs.md` + `sad.md` if the project ever grows past
`prototype` (it is not expected to: this is a throwaway showcase, see §1.5).

- **Status:** current as of 2026-12-16 (`dev` at `f126816`).
- **Decisions:** [ADR index](adrs/README.md) · **Threats:** [threat-model.md](threat-model.md)

## 1. Software Requirements (SRS)

### 1.1 Purpose

Talk to Your Data Lite is a demo of **Generative UI for business intelligence**: a person asks a question
about a business in plain language and gets the answer as interactive BI components (KPI cards, rankings,
trends, treemaps, bubble charts, tables) plus a short comment, instead of a wall of text. Clicking a chart
item drills down instantly, without the LLM.

It runs over the **Contoso V2** retail dataset (a public, fictitious company: 1M orders, 2.3M order lines,
2016–2025) loaded into DuckDB, with free OpenAI-compatible LLMs.

Audience:

- **Primary:** prospects and recruiters watching the portfolio screenshots and video; developers reading
  the repo to judge how the agent, the tools and the UI are built.
- **Secondary:** support / developers diagnosing an answer (SQL view, per-answer stats, agent trace).

### 1.2 Functional requirements

| ID | Requirement | Status |
|----|-------------|--------|
| REQ-001 | The user asks a question in plain language (EN or PT-BR) and the answer streams in as it is produced. | done |
| REQ-002 | The agent answers with one or more BI components picked per question: KPI cards, bar / horizontal bar / pie / treemap rankings, line / area / stacked trends, scatter / bubble comparisons, tables. | done |
| REQ-003 | Several components may come in one answer ("build a dashboard with X, Y and Z"). | done |
| REQ-004 | Each answer ends with a short comment (1–3 insights, only numbers returned by the tools) and 2–4 clickable follow-up questions. | done |
| REQ-005 | Follow-up questions keep the conversation context (previous tool calls and their summaries). | done |
| REQ-006 | Filters support inclusion, exclusion ("without X") and the sales channel (online store vs physical stores). "Redo the same analysis without X" repeats the same tools with only the filters changed. | done |
| REQ-007 | When no catalog tool fits, the agent reads the schema and writes its own read-only SQL, with a chart hint the server checks against the result. | done |
| REQ-008 | A failed tool call returns the error and a hint to the agent, which fixes the call and tries again (up to 3 SQL failures per answer). | done |
| REQ-009 | Clicking a chart item opens a drill-down panel (KPIs, yearly trend, top products) straight from the database, with no LLM call. | done |
| REQ-010 | The last chart clicks are given to the agent, so "this one" / "that store" refers to them. | done |
| REQ-011 | The welcome screen offers 6 ready-made dashboard prompts (the same ones listed in the README). | done |
| REQ-012 | **Show SQL** switch (off by default, remembered in the browser): every chart shows the SQL behind it. Debug / support view. | done |
| REQ-013 | **Show stats** switch (off by default): each answer shows total time, LLM time and steps, first-chunk wait, tokens in/out, tool time and DuckDB time. | done |
| REQ-014 | Every turn is traced to the server console and to `storage/app/traces/<millis>.json`: question, system prompt, tool specs, each step's model, text and tool calls, results sent to the model and the UI, timings. | done |
| REQ-015 | The UI works on phones (390 px wide): top bar fits, vertical bars become horizontal. | done |
| REQ-016 | `npm run eval` scores tool selection per model; `npm run qa` replays scripted conversations against a running app. | done |

### 1.3 Non-functional requirements

| ID | Requirement |
|----|-------------|
| NFR-001 | **Read-only data access.** No path from the chat to a write: DuckDB opened read-only, one statement, SELECT/WITH only (see [ADR-0005](adrs/0005-read-only-sql-guardrails.md)). |
| NFR-002 | **Bounded queries.** Row cap `QUERY_MAX_ROWS` (2000) and a timeout `QUERY_TIMEOUT_MS` (8 s) that interrupts DuckDB itself. |
| NFR-003 | **Personal data stays aggregated.** Name, address, birthday and coordinate columns of `customer` cannot be queried by free SQL; the catalog only aggregates. |
| NFR-004 | **Stalled models do not hang the chat.** No first chunk in 60 s moves to the next model; 90 s of silence mid-answer ends the answer with an error (env-configurable). |
| NFR-005 | **Bounded agent.** At most `LLM_MAX_STEPS` (8) LLM calls per user message. |
| NFR-006 | **Database speed.** Catalog queries over 2.3M rows answer in hundreds of milliseconds; nearly all of an answer's time is the LLM (shown by REQ-013). |
| NFR-007 | **Same-origin API.** `/api/chat` and `/api/drilldown` reject browser calls whose `Origin` does not match the `Host`. |
| NFR-008 | **No secrets in git.** The LLM key lives only in `.env` (git-ignored); `.env.example` lists every variable. |
| NFR-009 | **Quality gates.** `cargo fmt`, `cargo clippy -D warnings`, `cargo test`, `npm run check`, `npm run types:check`, `npm run build` all pass on `dev`. |

### 1.4 HTTP surface

| Method | Route | Body | Response |
|--------|-------|------|----------|
| GET | `/` | — | Inertia page `Chat` (the whole UI) |
| POST | `/api/chat` | `{ messages, locale, model?, uiContext? }` | SSE stream of events (below) |
| POST | `/api/drilldown` | `{ dimension, value, filters }` | JSON: cards, yearly trend, top products; 422 on unknown dimension |
| GET | `/api/version` | — | `{ laravel }` |

SSE events of `/api/chat`, in order of appearance:

| Event | Data | Meaning |
|-------|------|---------|
| `model` | `{ model }` | Model that answered the first step |
| `text-delta` | `{ delta }` | Piece of the assistant's comment |
| `tool-call` | `{ id, name, args }` | A tool is about to run; the UI shows its card in a loading state |
| `tool-result` | `{ id, name, result, isError, modelOutput }` | `result` is what the component renders; `modelOutput` is the compact summary the model saw (kept in history) |
| `error` | `{ message }` | The turn failed (all models failed, stream stalled, ...) |
| `stats` | `TurnStats` | Per-answer numbers (REQ-013) |
| `finish` | `{}` | End of the turn |

Console commands: `data:setup` (Parquet → DuckDB with comments), `data:describe` and `data:query`
(inspect the warehouse, read-only), `eval:tools` (REQ-016), `tools:run` (run one tool by hand).

### 1.5 Out of scope

- **Product concerns.** No login, no users, no tenants, no saved conversations; the conversation lives in
  the browser and is sent whole with each message. This demo is **not** the base of a product.
- **Roles, permissions, row/column security and masking per user.** Planned for the separate MVP
  ("Track B"), which starts from scratch with a permissions engine. The marketing material describes these
  as service capabilities; the demo does not implement them.
- **Other databases.** Only DuckDB over the bundled dataset; no connectors.
- **Writes of any kind** to the warehouse.
- **Production hardening:** rate limiting, auth on the API, horizontal scaling, cost controls.

---

## 2. Software Architecture (SAD)

### 2.1 High-level shape

One Laravel Rust binary serves the Inertia page, the JSON/SSE API and the console commands. React renders
the chat; DuckDB holds the analytics data; an OpenAI-compatible provider (OpenRouter by default) runs the
model. SQLite exists only because the skeleton needs an app DB (sessions/cache); no domain data lives there.

```
            browser (React + assistant-ui + Recharts)
              │  POST /api/chat (SSE)        POST /api/drilldown
              ▼                               ▼
   ┌──────────────── Laravel Rust app (one binary) ────────────────┐
   │ http/handlers/chat.rs ── same-origin check                    │
   │        │                                │                     │
   │        ▼                                ▼                     │
   │   agent::run ──► llm::complete ──► OpenAI-compatible provider │
   │        │  (loop ≤ 8 steps, trace, stats)                      │
   │        ▼                                                      │
   │   tools::execute ── catalog tools ─┐                          │
   │                  └─ run_query ─────┤                          │
   │   tools::drilldown ────────────────┤                          │
   │                                    ▼                          │
   │                       analytics::Warehouse (read-only)        │
   └────────────────────────────────────┼──────────────────────────┘
                                        ▼
                           data/contoso.duckdb (built by data:setup)
```

```
talk-to-your-data-lite/
├── src/
│   ├── agent/        agent loop, system prompt, per-turn trace
│   ├── llm/          OpenAI-compatible streaming client with model fallback and timeouts
│   ├── tools/        GenUI tools: catalog (SQL builder), charts, sql, drilldown, next_steps
│   ├── analytics/    DuckDB warehouse: read-only queries, schema, data:setup
│   ├── http/         handlers (chat, drilldown, welcome) + Inertia middleware
│   ├── console/      data:setup, data:describe, data:query, eval:tools, tools:run
│   └── routes/       web.rs, api.rs
├── resources/js/
│   ├── chat/         runtime over assistant-ui ExternalStore, SSE reader, types
│   ├── tools/        one component per tool (toolkit.tsx maps tool name → component)
│   ├── components/   thread (messages, composer, stats line)
│   └── pages/Chat.tsx  top bar (model, language, Show SQL, Show stats, New chat)
├── scripts/qa.mjs    scripted conversations against a running app
├── tests/            feature tests (chat SSE, API, LLM timeouts)
└── data/             Parquet + DuckDB (generated, git-ignored)
```

### 2.2 Modules / components

- **`agent`** — Turns the browser's message list into LLM messages (system prompt + history, where past
  tool calls carry only their compact `modelOutput`, never rows). Runs the loop: call the model, stream its
  text, run the requested tools, feed results back, until the answer has a comment and next steps, or
  `LLM_MAX_STEPS`. Holds back `suggest_next_steps` asked for before the comment. Accumulates `TurnStats`
  and writes the trace (`trace.rs`). The system prompt (`prompt.rs`) carries the rules: catalog first,
  exclusions via filters, repeat the same tools on "redo without X", never invent numbers, no personal data.
- **`llm`** — Minimal OpenAI-compatible `/chat/completions` client with streaming tool calls. Tries the
  models in `LLM_MODELS` order; a model that fails or stays silent before its first chunk is skipped.
  Returns text, tool calls, token usage and first-chunk time.
- **`tools`** — The Generative UI layer. **Tool name = component name** ([ADR-0003](adrs/0003-genui-tool-equals-component.md)).
  Each tool returns two payloads: `ui` (what the component renders, rows included, plus the SQL) and
  `model` (a compact summary for the LLM).
  - `catalog.rs`: closed vocabulary of 10 metrics and 15 dimensions, filters (include / exclude / channel)
    and the SQL builder with escaped literals; `display_sql` formats SQL for the SQL view.
  - `charts.rs`: `kpi_summary`, `rank_by`, `trend_over_time`, `compare_scatter`.
  - `sql.rs`: `describe_schema` and `run_query` (free SELECT, personal-data block, failure budget,
    `fit_chart` that repairs a chart hint against the real result columns).
  - `drilldown.rs`: the chart-click dashboard, no LLM ([ADR-0006](adrs/0006-drilldown-without-llm.md)).
  - `next_steps.rs`: follow-up question buttons.
  - `mod.rs`: dispatch, input parsing with clear error messages, lifting stray filter keys into `filters`.
- **`analytics`** — `Warehouse::query`: a fresh read-only DuckDB connection per query, external access
  off, row cap, timeout that interrupts DuckDB. `describe` reads tables/columns and their `COMMENT`s.
  `setup` builds `data/contoso.duckdb` from Parquet and writes the comments the model reads.
- **`http`** — Thin handlers: same-origin check, JSON body parsing, SSE channel to `agent::run`.
- **Front (`resources/js`)** — `use-talk-runtime.ts` adapts the SSE events to assistant-ui's external
  store, keeps the conversation, the last chart clicks and the two switches (localStorage
  `talk:show-sql`, `talk:show-stats`). `toolkit.tsx` maps each tool to its component; all components share
  `ToolCard` (title, SQL button, footer with DuckDB time). `DrilldownPanel` calls `/api/drilldown`.

### 2.3 Dependencies

| Dependency | Why |
|------------|-----|
| `laravel-rust` 0.3 (sqlite feature) | HTTP, routing, Inertia, SSE, config from env, console, tests |
| `duckdb` (bundled, json) | Analytics over 2.3M rows in-process ([ADR-0002](adrs/0002-duckdb-read-only-warehouse.md)) |
| `tokio` (time) | Query and stream timeouts |
| `serde`, `serde_json`, `thiserror`, `tracing`, `mimalloc` | Serialization, errors, logs, allocator |
| `@assistant-ui/react` (+ markdown) | Chat thread, composer, tool-call rendering over an external store |
| `recharts` | Charts |
| `@inertiajs/react`, Vite Plus, Tailwind v4 | Page delivery, build, styling |
| OpenAI-compatible provider (OpenRouter by default) | The LLM; free NVIDIA Nemotron models first, Gemma as fallback ([ADR-0004](adrs/0004-openai-compatible-free-models.md)) |

Runtime config (all in `.env.example`): `LLM_BASE_URL`, `LLM_API_KEY`, `LLM_MODELS`, `LLM_TEMPERATURE`,
`LLM_MAX_STEPS`, `LLM_FIRST_CHUNK_TIMEOUT_SECS`, `LLM_IDLE_TIMEOUT_SECS`, `DUCKDB_PATH`,
`CONTOSO_PARQUET_DIR`, `QUERY_MAX_ROWS`, `QUERY_TIMEOUT_MS`, `SERVER_PORT` (3333), `VITE_PORT` (3000).

### 2.4 Dataflow

One chat turn:

1. The browser posts the whole conversation, the locale, the chosen model and the last chart clicks.
2. `agent::run` builds the system prompt (rules + recent clicks) and the history; starts the trace.
3. Step loop (≤ 8):
   1. `llm::complete` streams the model; text deltas go out as `text-delta`.
   2. For each tool call: emit `tool-call`, run it (`tools::execute` → `Warehouse::query`), emit
      `tool-result` with `ui` for the component and `modelOutput` for the model, append the summary to the
      LLM messages.
   3. Stop when the answer has a comment and next steps, or the model calls no tool.
4. Emit `stats`, write the trace file, emit `finish`.

A chart click skips all of this: `POST /api/drilldown` → catalog SQL → JSON → side panel.

### 2.5 Threat model summary

Untrusted input reaches the system as chat text, which a model turns into tool arguments and SQL. The
model is **not** a security boundary: the guardrails live in code (read-only connection, single SELECT,
caps, personal-data block, escaped literals in catalog SQL, same-origin API). The main residual risk is
cost/abuse of the LLM key if the demo is exposed publicly without rate limiting. Full table in
[threat-model.md](threat-model.md).

### 2.6 Future directions

- The **MVP** ("Track B") is a separate codebase: a permissions engine (row/column rules per role,
  masking, audit) between the agent and the database, connectors to real databases, users and saved
  conversations. This demo stays as it is.
- In a product, the **SQL view** is a support feature behind a permission ([ADR-0007](adrs/0007-debug-views-off-by-default.md)).
- The trace file could become an OpenTelemetry span tree if the MVP needs it ([ADR-0008](adrs/0008-per-turn-trace-files.md)).

---

## 3. Tactical design & functionalities (absorbed SDD + FRD)

### 3.1 Domain types

| Type | Where | Invariants |
|------|-------|-----------|
| `ChatRequest` / `UiMessage` | `agent/mod.rs` | History from the browser; past tool calls carry `modelOutput`, never rows |
| `TurnStats` | `agent/mod.rs` | Sums per turn: steps, LLM ms, first-chunk ms, tokens in/out, tool calls, tool ms, DuckDB ms, models used |
| `ToolSpec` / `ToolResult` | `llm`, `tools/mod.rs` | A result always has `ui` (for the component) and `model` (for the LLM); errors carry a fix hint |
| `ToolState` | `tools/mod.rs` | Per-turn SQL failure counter (budget 3) |
| `Filters` / `Exclusions` | `tools/catalog.rs` | Every value becomes an escaped literal; blanks dropped; years accept `2024`, `2024.0`, `"2024"`; channel ∈ `online`, `stores` |
| Metric / Dimension catalog | `tools/catalog.rs` | Closed vocabulary; unknown keys are an error with the list of valid ones |
| `QueryResult` | `analytics/mod.rs` | Column-ordered rows, `truncated` flag, `elapsed_ms` |
| `LlmConfig` / `WarehouseConfig` | `llm`, `analytics` | Read from env with defaults |

### 3.2 Operations (tools)

| Tool | Input | Output (UI) | Errors |
|------|-------|-------------|--------|
| `kpi_summary` | metrics[], year, filters | cards with value and change vs previous year; SQL of both years | unknown metric |
| `rank_by` | dimension, metric, limit, variant (bar, horizontal-bar, pie, treemap), ascending, filters | ranked rows; SQL | unknown dimension/metric |
| `trend_over_time` | metric, grain (year, quarter, month), seriesBy, seriesLimit, variant (line, area, stacked-area, bar), filters | series by period; SQL | unknown metric/series |
| `compare_scatter` | dimension, x, y, size?, limit, filters | points; SQL | unknown metric |
| `describe_schema` | tables[]? | tables, columns, comments | — |
| `run_query` | title, query, chart {type, x, y[], series?} | columns, rows, fitted chart, SQL, attempt | not a SELECT, personal data, DuckDB error (with hint), timeout, budget exhausted |
| `suggest_next_steps` | suggestions[] (1–4) | buttons | — |

### 3.3 Functionalities (absorbed FRDs)

**F1 — Ask and get components.** *Intent:* answer a business question with the right components and a short
comment. *Acceptance:* each of the 6 showcase prompts produces its charts in one answer (QA suite
`dashboards`, 12/12 on 2026-12-14); the comment cites only numbers returned by tools; next steps come last,
once. *Validation:* tool inputs parsed strictly, with lenient years and stray filter keys lifted.

**F2 — Exclusions and "redo without X".** *Intent:* "the same analysis without the online store / without
Movie DVD" keeps the same charts. *Acceptance:* the agent repeats the same tools and variants, changing only
`filters.exclude` or `filters.channel`; it does not switch to free SQL to exclude something.

**F3 — Free SQL with self-correction.** *Intent:* questions outside the catalog still get an answer.
*Acceptance:* the agent reads the schema, runs one SELECT, and on error receives the message plus a hint and
retries (≤ 3 failures per turn); a chart hint with swapped or non-numeric axes is repaired against the
result and the model is told; an unplottable result becomes a table.

**F4 — Drill-down.** *Intent:* click → details, instantly. *Acceptance:* `/api/drilldown` answers with
KPIs, yearly trend and top products for the clicked item under the chart's filters, with no LLM call.

**F5 — Debug views and trace.** *Intent:* support can see why an answer looks the way it does.
*Acceptance:* Show SQL and Show stats are off by default and remembered per browser; every chart has its
SQL; the stats line matches the `stats` event; each turn writes one trace file.

**F6 — Resilient model calls.** *Intent:* free models queue and stall; the chat must not hang.
*Acceptance:* covered by `tests/llm_timeouts.rs` (silent model skipped after the first-chunk timeout;
answer that stops midway ends with an error).

### 3.4 Behavioral API surface

| Method | Route | Use case |
|--------|-------|----------|
| POST | `/api/chat` | Ask (one user turn, streamed) |
| POST | `/api/drilldown` | Drill into a chart item |
