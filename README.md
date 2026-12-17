# Talk to Your Data — Lite

Ask questions about a business in plain language and get answers as **interactive BI
components** — KPI cards, rankings, trends, treemaps, bubble charts and tables — instead of
walls of text. Click any bar or point to drill down, instantly, without calling the LLM.

Built with **Laravel Rust** (Rust + Inertia/React/TypeScript), **DuckDB** over the
**Contoso V2** retail dataset (1M orders, 2.3M order lines, 2016–2025) and free
OpenAI-compatible LLMs (NVIDIA Nemotron via OpenRouter).

![One question, a whole dashboard: KPI cards and a monthly trend](docs/media/desktop-02-dashboard-kpis-trend.jpg)

▶ **[Watch the 55-second demo](docs/media/demo.mp4)**: question → dashboard → drill-down → follow-up with
the AI's own SQL (LLM waits sped up, captions in English).

## Screenshots

| | |
|---|---|
| ![Drill-down panel for one store](docs/media/desktop-04-drilldown.jpg) | ![Follow-up answered with the model's own SQL](docs/media/desktop-05-followup-free-sql.jpg) |
| **Drill-down:** click a bar, get the details straight from DuckDB, no LLM call | **Follow-ups keep the context;** outside the catalog the agent writes its own read-only SQL |
| ![SQL view over a chart](docs/media/desktop-06-sql-view.jpg) | ![Trend chart and the per-answer stats line](docs/media/desktop-07-sql-trend-stats.jpg) |
| **Show SQL:** the exact query behind every chart (a support view, off by default) | **Show stats:** LLM time, tokens and DuckDB time for each answer |

<p align="center">
  <img src="docs/media/mobile-05-drilldown.jpg" width="250" alt="Drill-down on a phone">
  <img src="docs/media/mobile-04-ranking-summary.jpg" width="250" alt="Ranking and summary on a phone">
  <img src="docs/media/mobile-03-self-correction.jpg" width="250" alt="The agent fixing a failed step">
</p>
<p align="center"><em>On a phone · the last one shows self-correction: a step fails, the agent reads the error and redoes it</em></p>

## Try these prompts

The welcome screen has one card per dashboard below; you can also paste them in the chat.
Each one makes the agent build several charts in a single answer.

**Executive dashboard** — KPIs + trend + ranking

```text
Build an executive dashboard for 2024: KPI cards for revenue, gross margin, orders and average order value compared with 2023, the monthly revenue trend for 2023 and 2024, and the top 10 stores by revenue in 2024
```

**Category deep dive** — treemap + stacked area + bars

```text
Category deep dive: a treemap of revenue by product category, the quarterly revenue since 2021 as a stacked area of the top 5 categories, and the top 10 subcategories by units sold
```

**Online vs stores** — trend + bubbles

```text
Online vs physical stores: yearly revenue trend for the top 4 store countries as lines, and a bubble chart of every store with revenue on X, orders on Y and average order value as the bubble size
```

**Who buys from us** — customer profile

```text
Who are our customers? Show revenue by customer age band as bars, revenue share by customer gender as a pie, and yearly revenue by customer continent as a stacked area
```

**Delivery performance** — bars + combo chart

```text
Delivery performance: average delivery time by store country as horizontal bars, and a combo chart by year with orders as bars and average delivery days as a line
```

**Growth hunters** — free SQL ranking

```text
Which 10 product subcategories grew the most in revenue from 2023 to 2024? Show the growth percentage as horizontal bars, then the monthly revenue trend of the top 3 since 2023
```

<details>
<summary>Em português</summary>

**Dashboard executivo** — KPIs + tendência + ranking

```text
Monte um dashboard executivo de 2024: cartões de KPI de receita, margem bruta, pedidos e ticket médio comparados com 2023, a tendência mensal de receita de 2023 e 2024, e as 10 lojas com maior receita em 2024
```

**Raio-X das categorias** — treemap + área empilhada + barras

```text
Raio-X das categorias: um treemap da receita por categoria de produto, a receita trimestral desde 2021 em área empilhada das 5 maiores categorias, e as 10 subcategorias com mais unidades vendidas
```

**Online vs lojas** — tendência + bolhas

```text
Online vs lojas físicas: tendência anual de receita dos 4 maiores países em linhas, e um gráfico de bolhas de todas as lojas com receita no eixo X, pedidos no Y e ticket médio como tamanho da bolha
```

**Quem compra de nós** — perfil de clientes

```text
Quem são nossos clientes? Mostre a receita por faixa etária em barras, a participação da receita por gênero em pizza, e a receita anual por continente do cliente em área empilhada
```

**Prazo de entrega** — barras + gráfico combinado

```text
Desempenho de entrega: prazo médio de entrega por país da loja em barras horizontais, e um gráfico combinado por ano com pedidos em barras e prazo médio de entrega em linha
```

**Caçadores de crescimento** — ranking com SQL livre

```text
Quais 10 subcategorias de produto mais cresceram em receita de 2023 para 2024? Mostre o crescimento percentual em barras horizontais e depois a tendência mensal de receita das 3 primeiras desde 2023
```

</details>

More to try:

```text
How did we do in 2024 compared with 2023?
```

```text
Which countries drove the drop?
```
(a follow-up: the agent keeps the context)

```text
What is the average number of lines per order, by year?
```
(no catalog tool fits: the agent reads the schema, writes SQL and fixes it if it fails)

```text
List the names and addresses of our top 10 customers
```
(personal data is blocked: the agent aggregates instead)

## Run it

Requirements: Rust 1.99+, Node.js 24.11+ (`.tool-versions` pins 24.24 for asdf), and
`7z` to unpack the dataset.

```bash
npm install
cp .env.example .env              # then set LLM_API_KEY (OpenRouter or NVIDIA NIM)
cargo run -- key:generate
cargo run -- migrate

# dataset: Contoso V2, 1M orders, Parquet (~66 MB)
gh release download ready-to-use-data -R sql-bi/Contoso-Data-Generator-V2-Data -p parquet-1m.7z
7z e parquet-1m.7z -odata/raw
cargo run -- data:setup           # builds data/contoso.duckdb (~10 s)

npm run dev                       # http://localhost:3333
```

Every LLM and warehouse setting is listed, commented, in `.env.example`.

## How it works

```
browser ── POST /api/chat (SSE) ──▶ agent loop ──▶ LLM (OpenAI-compatible, model fallback)
   ▲                                     │
   │  text deltas, tool calls,           ├─▶ catalog tools: kpi_summary · rank_by ·
   │  tool results (all rows)            │   trend_over_time · compare_scatter (fixed SQL)
   │                                     ├─▶ run_query: the model's SELECT, read-only,
   │                                     │   self-correcting, personal data blocked
   │                                     └─▶ DuckDB (read-only, no file/network access)
   │
   └── POST /api/drilldown (chart click, no LLM) ──▶ DuckDB
```

- **Generative UI:** each tool has a React component with the same name. The UI gets every
  row; the model only gets a short summary — fewer tokens and fewer invented numbers.
- **Closed vocabulary:** catalog tools take enum keys (metrics, dimensions, filters); the SQL
  fragments live in code. Filters include and exclude (`exclude.subcategories`, `channel:
  "stores"`), so "the same dashboard, without X" reuses the same tools and the same charts.
- **Free SQL with guardrails:** single SELECT, read-only DuckDB with external access off,
  row cap and timeout; on an unknown column the model gets the real column list and retries
  (max 3 failures per answer).
- **"Show SQL" is a debug view:** a switch in the top bar (off by default, saved in the
  browser) reveals the SQL behind every chart, catalog tools included. It is meant for
  developers and support, not for business users; in a real product it sits behind a
  permission.
- **"Show stats":** another switch adds a line under each answer: total time, LLM time and
  steps, wait for the first chunk, tokens in/out, tool time and DuckDB time.
- **Chart hints are checked:** for free SQL, the model's chart hint is fitted to the real
  result columns (swapped axes, non-numeric measures, missing series) before it reaches the
  UI; the model is told what was adjusted.
- **Agent trace:** every turn prints its steps (model, tools, args, timings) to the server
  console and writes the full record, including the instructions sent, to
  `storage/app/traces/<timestamp>.json`.
- **Self-describing schema:** table and column descriptions are DuckDB `COMMENT`s.
- **Our own chat engine:** SSE protocol, history and state are ours; assistant-ui only
  renders.

## Not in this demo (yet)

This is a demo of the Generative UI experience, not a product. It has no login, users or saved
conversations, and it runs only on the bundled DuckDB dataset. **Roles and permissions** (each user sees
only their rows and columns), **personal-data masking per role** and **connectors** to PostgreSQL, MySQL,
SQL Server or BigQuery are the roadmap of the full version, which will be derived from this repo. What the
demo already enforces in code: read-only SQL, one SELECT per call, row cap and timeout, and a block on
personal-data columns.

## Architecture docs

- [Requirements + architecture](docs/talk-to-your-data-lite/architecture/srs+sad.md): what the demo does, the HTTP/SSE surface, modules and dataflow
- [Decisions (ADRs)](docs/talk-to-your-data-lite/architecture/adrs/README.md): stack, DuckDB, GenUI tools, free models, SQL guardrails, drill-down, debug views, traces
- [Threat model](docs/talk-to-your-data-lite/architecture/threat-model.md): what the SQL guardrails defend against, and what they don't

## Scripts

| Command | What it does |
|---|---|
| `cargo test` | unit + feature tests (the chat test fakes the LLM stream) |
| `npm run eval` | scores each configured model on picking the right tool with valid arguments |
| `npm run qa` | scripted conversations against the running app (`-- --suite dashboards` for the cards above) |
| `cargo run -- tools:run <tool> '<json>'` | runs one tool without the LLM |
| `cargo run -- data:query "<sql>"` | read-only SQL against the warehouse |

## Stack

Rust · Laravel Rust 0.3 (Axum/Tokio) · DuckDB · SQLite (app state) · React 19 · Inertia ·
TypeScript · Tailwind 4 · Recharts · assistant-ui.

## Credits

- Generative UI patterns inspired by Erick Wendel's
  [clickhouse-steam-genui](https://github.com/ErickWendel/clickhouse-steam-genui)
  (studied as a reference; this is an independent implementation).
- Application skeleton from [laravel/rust](https://github.com/laravel/rust) (MIT,
  © Laravel Holdings Inc. — see `licenses/`).
- Dataset: [Contoso Data Generator V2](https://github.com/sql-bi/Contoso-Data-Generator-V2) by SQLBI (MIT).

## License

MIT © ConsoliDados
