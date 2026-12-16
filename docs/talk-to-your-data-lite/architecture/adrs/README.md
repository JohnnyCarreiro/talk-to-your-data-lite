# Architecture Decision Records (ADRs)

ADRs capture decisions that have lasting structural consequences. Short, dated, and linked from the playbook / SAD when relevant.

## Status legend

- **Draft** — title and context noted; decision not yet made or not yet written down.
- **Proposed** — content drafted, awaiting review.
- **Accepted** — decision is in force; implementation reflects it.
- **Superseded** — replaced by a later ADR (link to successor).

## Index

| # | Title | Status | Milestone / Sprint |
|---|-------|--------|----------------|
| [0001](0001-laravel-rust-single-app.md) | Laravel Rust single app with Inertia + React | Accepted | bootstrap |
| [0002](0002-duckdb-read-only-warehouse.md) | DuckDB in-process warehouse over Contoso V2 | Accepted | bootstrap |
| [0003](0003-genui-tool-equals-component.md) | Generative UI: tool name = component, catalog first, free SQL as fallback | Accepted | bootstrap |
| [0004](0004-openai-compatible-free-models.md) | OpenAI-compatible client, free models with fallback and stream timeouts | Accepted | bootstrap |
| [0005](0005-read-only-sql-guardrails.md) | Guardrails in code for model-written SQL | Accepted | bootstrap |
| [0006](0006-drilldown-without-llm.md) | Chart-click drill-down without the LLM | Accepted | bootstrap |
| [0007](0007-debug-views-off-by-default.md) | SQL view and per-answer stats as switches, off by default | Accepted | bootstrap |
| [0008](0008-per-turn-trace-files.md) | Per-turn agent trace to the console and to JSON files | Accepted | bootstrap |

## Template

```markdown
# ADR-NNNN — Title

- **Status:** Draft | Proposed | Accepted | Superseded by ADR-XXXX
- **Date:** YYYY-MM-DD
- **Milestone / Sprint:** N

## Context

What problem are we solving? What constraints exist?

## Decision

State as a sentence: "We will use X."

## Alternatives considered

- (a) ... — rejected because ...
- (b) ... — rejected because ...

## Consequences

Positive and negative. What becomes easier? What becomes harder? What needs follow-up?

## References

Links to issues, prior art, related ADRs.
```

The Templater plugin (in `.obsidian/templates/adr-template.md`) auto-generates this skeleton with prompts for ID, title, and milestone.

## When to write a new ADR

See `../playbook/playbook-base.md` § "ADRs". In short: changing a default that affects security posture, adding a new external dep, changing a public surface, or picking between approaches with lasting trade-offs.
