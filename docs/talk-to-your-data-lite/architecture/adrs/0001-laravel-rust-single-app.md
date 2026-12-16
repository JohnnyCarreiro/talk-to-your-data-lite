# ADR-0001 — Laravel Rust single app with Inertia + React

- **Status:** Accepted
- **Date:** 2026-12-13
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

The demo must look like a real product in screenshots and video, be quick to build, and show the Rust side
of the ConsoliDados stack. It needs HTTP, server-sent events, a React UI and console commands (data setup,
eval). A separate API + SPA would double the setup for a throwaway showcase.

## Decision

We will build one Laravel Rust (0.3) application: Rust handlers and console commands, Inertia delivering a
single React + TypeScript page built with Vite Plus and styled with Tailwind v4. SQLite is the app DB only
because the skeleton needs one; no domain data lives there.

## Alternatives considered

- **Separate Rust API (axum) + Vite SPA** — two projects, CORS, two deploys; nothing gained for a demo.
- **Next.js + Vercel AI SDK** — fastest path for GenUI, but does not show the Rust stack, which is part of what the demo sells.

## Consequences

- One binary, one `npm run dev`; config from env with defaults.
- The framework is young (0.3): APIs must be read from the installed docs (`.agents/skills/`), never guessed from Laravel PHP.
- SQLite migrations (users, sessions, cache, jobs) come from the skeleton and are unused by the demo.

## References

- [SRS + SAD](../srs+sad.md)
