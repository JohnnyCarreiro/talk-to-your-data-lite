# ADR-0008 — Per-turn agent trace to the console and to JSON files

- **Status:** Accepted
- **Date:** 2026-12-16
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

Diagnosing a bad answer ('why did the chart break?') needs the exact prompt, tool specs, model output and
tool results of that turn. Without it, the 2026-12-16 issues (exclusions, swapped chart axes, duplicated
next steps) could not have been found.

## Decision

We will trace every turn: one console line per step and tool (model, time, tool, rows, args), and a JSON
file `storage/app/traces/<millis>.json` with the question, locale, system prompt, tool specs, each step's
text and tool calls, what the UI and the model received, and the turn's stats. The folder is git-ignored.

## Alternatives considered

- **OpenTelemetry / a tracing backend** — right for a product, overkill for a local demo.
- **Logs only** — too lossy to replay a turn.

## Consequences

- Any turn can be inspected after the fact; the files contain full results, so they must never be committed or shared.
- No retention: the folder grows until cleaned by hand.

## References

- [SRS + SAD](../srs+sad.md)
