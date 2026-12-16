# ADR-0004 — OpenAI-compatible client, free models with fallback and stream timeouts

- **Status:** Accepted
- **Date:** 2026-12-14
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

The demo should run at zero LLM cost, on free models (OpenRouter), and still be swappable to paid
providers. Free models queue, rate-limit (429) and sometimes stall mid-stream; a frozen chat on video is
not acceptable.

## Decision

We will use a small in-house OpenAI-compatible streaming client (`src/llm`) with tool calling. Models are
tried in `LLM_MODELS` order (NVIDIA Nemotron 3.5 Super, Nemotron 3 Ultra, Gemma 4 31B): a model that errors
or sends nothing within `LLM_FIRST_CHUNK_TIMEOUT_SECS` (60 s) is skipped; once output started, silence longer
than `LLM_IDLE_TIMEOUT_SECS` (90 s) ends the answer with an error. The request asks for token usage
(`stream_options.include_usage`). The UI lets the user pick the model.

## Alternatives considered

- **A provider SDK / agent framework** — another dependency and abstraction for ~400 lines of client.
- **Short timeouts (20 s / 45 s)** — fine for paid models; free models legitimately queue longer (decided 2026-12-14).

## Consequences

- Any OpenAI-compatible endpoint works by changing two env vars.
- Free models are slow (most of an answer's 15–45 s is LLM time) and less reliable with tool arguments; the
  tools are lenient where it is safe (years as text, stray filter keys) and strict otherwise.
- `tests/llm_timeouts.rs` covers both timeouts with a stalling fake provider.

## References

- [SRS + SAD](../srs+sad.md)
