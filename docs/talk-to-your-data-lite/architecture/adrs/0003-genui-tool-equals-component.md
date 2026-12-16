# ADR-0003 — Generative UI: tool name = component, catalog first, free SQL as fallback

- **Status:** Accepted
- **Date:** 2026-12-14
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

The answer must be interactive components, not text. Letting the model emit UI markup is fragile and
unsafe; letting it write SQL for everything gives inconsistent charts (the same question twice draws two
different charts) and more errors with free models.

## Decision

We will expose tools whose **name is the component** that renders their result (`kpi_summary` →
`KpiCards`, `rank_by` → `RankChart`, ...). Most questions go through **catalog tools** with a closed
vocabulary (10 metrics, 15 dimensions, include/exclude/channel filters) whose SQL is built in code. Only
when nothing fits, the model reads the schema and calls `run_query` with its own SELECT plus a chart hint
`{type, x, y, series}`; the server **fits the hint** to the real result columns before the UI sees it.
Every result carries two payloads: `ui` for the component and a compact `model` summary for the LLM.

## Alternatives considered

- **Model returns JSON UI specs / JSX** — more freedom, but unvalidated and different on every run.
- **Free SQL only** — the 'redo without X' test produced different charts and more failures (2026-12-16 traces).

## Consequences

- Charts are consistent across runs and follow-ups; a new chart type is one tool + one component.
- History stays small: past turns keep the summaries, never the rows.
- The catalog limits what can be asked without SQL; free SQL covers the rest, at the cost of more LLM steps.

## References

- [SRS + SAD](../srs+sad.md)
