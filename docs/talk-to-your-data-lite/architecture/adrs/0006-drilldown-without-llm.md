# ADR-0006 — Chart-click drill-down without the LLM

- **Status:** Accepted
- **Date:** 2026-12-14
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

Clicking a chart item should feel instant. Routing a click through the agent costs 10–40 s on free models.

## Decision

We will answer a chart click with `POST /api/drilldown`: the clicked item (dimension = value) plus the
chart's filters become a small dashboard (KPIs, yearly trend, top products) built from the same catalog SQL.
The last clicks are also sent with the next chat message, so the agent understands 'this store'.

## Alternatives considered

- **Send the click to the agent** — consistent with chat, but slow and costly for a fixed view.

## Consequences

- Drill-down is sub-second and free; it only works for catalog dimensions.
- Free-SQL charts have no drill-down (their columns have no known dimension).

## References

- [SRS + SAD](../srs+sad.md)
