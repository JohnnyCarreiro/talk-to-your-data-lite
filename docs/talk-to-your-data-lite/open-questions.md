# Talk to Your Data Lite — Open Questions

Running list of things we haven't decided. Keep entries dated. Move to ADRs when resolved.

## Active

### OQ-001 — Should the lite demo be published as a public repo? (2026-12-16)

The repo is local only (`dev`). Publishing needs a check for absolute paths, `.env` and the trace files.

Options:
- (a) Public repo under the company org, MIT, with the README screenshots.
- (b) Keep private; share only screenshots and video.

Leaning (a). Decide with the human before any `gh repo create` / push.

### OQ-002 — Margin looks the same everywhere (2026-12-14)

Contoso's cost model gives ~56% gross margin for almost every store, category and year, so margin charts
look flat. Avoid margin-only charts in demos; no code change planned.

## Resolved

- **2026-12-14 — Stream timeouts for free models:** 60 s to first chunk, 90 s idle → [ADR-0004](architecture/adrs/0004-openai-compatible-free-models.md).
- **2026-12-16 — "Redo without X" drew different charts:** exclusion and channel filters on catalog tools → [ADR-0003](architecture/adrs/0003-genui-tool-equals-component.md).
- **2026-12-16 — Who sees the SQL:** switch off by default; behind a permission in a product → [ADR-0007](architecture/adrs/0007-debug-views-off-by-default.md).
- **2026-12-16 — Broken free-SQL charts (swapped axes):** server fits the chart hint to the result columns → [ADR-0003](architecture/adrs/0003-genui-tool-equals-component.md).
