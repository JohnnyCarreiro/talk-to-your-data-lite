# AGENTS.md — Talk to Your Data Lite (project root)


Read this before writing any code. Conventions are normative; deviate only by flagging in chat first.

## What this repo is

Talk to Your Data Lite — a "talk to your business data" demo: a chat agent that answers with interactive BI components (KPIs, charts, tables) over the Contoso V2 retail dataset. Single Laravel Rust app (Rust + Inertia/React/TypeScript/Tailwind/Vite Plus), DuckDB for analytics, SQLite for app state. Throwaway showcase built for portfolio screenshots and video; it is **not** the base of a product.

Canonical architecture docs live under `docs/talk-to-your-data-lite/architecture/` — kept in sync with the code. If something there is wrong or outdated, flag in chat or open a PR; never let code and docs diverge silently.

## Methodology

This project follows the conventions in `docs/talk-to-your-data-lite/architecture/playbook/`. The declarations below frame how the workflow operates here — fill them in and revisit when the project grows or shrinks.

**Two axes, one-way reference (management → docs).** DOCS live in `architecture/`: `SRS → SAD (+ADRs) → SDD → FRD` — **FRD is the last doc**; docs are management-agnostic (no `epic:`/`milestone:` fields). MANAGEMENT lives in roadmap/board/epics: `Milestone → Epic → Feature → Task`; it references docs by id (`sdd:`, `frd:`). An **SDD is a coherent DOMAIN** (`subdomain-type: core | supporting | generic`); an Epic *references* it via `sdd:`. The cardinality ruler (playbook §22.1):

| Pair | Cardinality | Note |
|---|---|---|
| Milestone : SDD | 1 : N | a milestone spans several domains/SDDs; cross-cutting/infra work sits in a milestone with **no** SDD |
| Epic : SDD | ≈ 1 : 1 | a domain epic references one SDD via `sdd:`; a cross-cutting epic references **none** |
| Feature : FRD | 1 : 1 | a Feature **is** the realization of one FRD |
| Task | = DAYS (1–2d) | smallest management unit; internal checklist = HOURS. XP/kanban-flow, not Scrum |

- **Tier**: prototype — see playbook §21 (layered application).
- **Feature placement mode**: C — flat — see playbook §23. The feature card is the ref-based file `roadmap/03-features/<NNN>-<slug>.md` (one Feature = one FRD; the FRD spec stays in `architecture/frds/`; the code is the Act in the source tree). Mode B (project default) fits 1–2 contributors running kanban-flow; Mode C is prototype-tier flow without the epic/sprint apparatus; Mode A adds a `sprints/sprint-NN/` overlay over the roadmap when 3+ contributors / capacity-bound.
- **Sprint planning**: collapsed into the active epic's README (Mode C).
- **Documentation language**: English (default). Override only with a one-line justification, e.g.: `pt_BR — client mandate; code and code-comments stay in English`. See playbook §24. Code is always English — no override possible.
- **Active artefacts** (check what's currently in use; cross-reference promotion triggers in playbook §22):
  - [ ] `architecture/sdds/` — flat files `sdd-<slug>.md`, the bible of a coherent domain (an Epic references one via `sdd:`). See promotion trigger (3+ ADRs on a context, etc.)
  - [ ] `architecture/frds/` (medium+) — flat files `frd-<slug>.md`, per-functionality "what" (child of an SDD, 1:1 with a Feature). Absorbed into the SDD at prototype/small.
  - [ ] `roadmap/01-milestones/` — delivery groupings (Milestone : SDD = 1 : N) + `roadmap/archived/` for delivered work.
  - [ ] `architecture/data-model.md` — see promotion trigger (versioned migrations, etc.)
  - [ ] `architecture/threat-model.md` — required if untrusted input or sensitive data
  - [ ] `dev-pipeline/` — required when 3+ contributors edit shared docs

**RPA is a mental discipline, not files** — Research → Plan → Act produces exactly one artifact per node (the flat `sdd-<slug>.md`, the flat `frd-<slug>.md`, or the Feature's code + `README.md`). No `research.md`/`plan.md`/`act.md` by default; durable decisions go to an ADR. (Rare-audit exception: one `research.md` next to a node for audit/sensitive handoff — RARE; see playbook §23.)

When any promotion trigger fires, log the moment in `open-questions.md` (resolved section) or the active epic's progress log.

### Portability

This methodology is **portable by design** — workflow concepts map 1:1 to mainstream ticketing tools. If you're onboarding from another system, the quick translation is:

| Our concept | Jira | Linear | GitHub Projects |
|---|---|---|---|
| Backlog card | Issue (Backlog) | Issue (Backlog) | Issue + `backlog` label |
| Roadmap card | Issue (Committed) | Issue (Up Next) | Issue in Project |
| Milestone | Initiative | Project / Initiative | Milestone |
| Epic | Epic | Project | Milestone |
| Feature (1:1 FRD) | Story | Issue | Issue |
| Task (1–2 day unit) | Sub-task | Sub-issue | Task checklist item |
| Sprint | Sprint | Cycle | Iteration |
| `kind` field | Issue Type | Type | Label |
| `exits_with` | Epic checklist | Project completion | Milestone tasks |
| Architecture docs (SDD/FRD/ADR/SRS/SAD) / playbook / AGENTS.md | **stay in git** | **stay in git** | **stay in git** |

Full table, migration effort, and the hybrid (Jira+git) recommendation are in `docs/talk-to-your-data-lite/architecture/playbook/playbook-base.md` §25. The TL;DR: workflow can migrate to a ticketing tool in 1–3 days if the project ever outgrows markdown; docs always stay in git.

## Agent-first architecture

This codebase is authored by AI agents collaborating with the human author. The agent's context window is the binding constraint, so:

- **Distinctive, greppable names** (target: <5 hits project-wide for unique identifiers).
- **Small, focused files** (≤ 500 lines, ideally 200–300).
- **Rich doc-comments on domain code** so agents don't have to chase definitions.
- **AGENTS.md at every module/context root** so agents read context before editing.

Read [[docs/talk-to-your-data-lite/architecture/playbook/playbook-base.md]] before writing code — it's the long-form version of these rules.

## Priority reading

In order, when starting a session here:

1. This `AGENTS.md` — declarations + project-specific overrides.
2. `docs/talk-to-your-data-lite/methodology.md` — operating guide (narrative): lifecycle, Day 1 onboarding, Day N feature loop, common recipes, FAQ.
3. `docs/talk-to-your-data-lite/architecture/playbook/playbook-base.md` — normative language-agnostic conventions.
4. `docs/talk-to-your-data-lite/architecture/playbook/playbook-rust.md` and `playbook-ts.md` — stack-specific rules and examples. Framework conventions: `docs/talk-to-your-data-lite/architecture/playbook/laravel-rust-skeleton-AGENTS.md` (upstream skeleton guide) and the skills in `.agents/skills/` (read the installed framework docs; never guess Laravel Rust APIs from Laravel PHP).
5. `docs/talk-to-your-data-lite/architecture/sad.md` (or `srs+sad.md` for prototype tier) — system architecture.
6. `docs/talk-to-your-data-lite/architecture/srs.md` (medium+) — requirements contract.
7. `docs/talk-to-your-data-lite/architecture/adrs/` — locked-in decisions; check before deviating.
8. `docs/talk-to-your-data-lite/architecture/sdds/sdd-<slug>.md` (when present) — flat-file tactical bible of a domain (an Epic references one via `sdd:`). `docs/talk-to-your-data-lite/architecture/frds/frd-<slug>.md` (medium+) — the "what" of each functionality (1:1 with a Feature).
9. `docs/talk-to-your-data-lite/roadmap/02-epics/` — active epic card + its `sdd:` ref + `exits_with`.
10. `docs/talk-to-your-data-lite/roadmap/03-features/` — the feature **cards** in **Doing** (live trail; `epic:`/`frd:` refs by slug, each feature carries its **epic's** number — §16.2). The **code is the Act** in the source tree. Under the Mode A overlay a `sprints/sprint-NN/` grouping boxes active features; Modes B/C have no overlay. The FRD spec stays in `architecture/frds/` (no `frds/` folder in the roadmap).

If a decision in an ADR conflicts with what you intend to do, either follow the ADR or flag the discrepancy. Never silently deviate.

## Key directories

| Path | Purpose |
|------|---------|
| `src/` | Laravel Rust app: routes, handlers, middleware, config, models. |
| `src/routes/` | `web.rs` (Inertia pages), `api.rs` (chat JSON + SSE API, `/api`). |
| `resources/js/` | React + TypeScript: Inertia pages, chat UI, GenUI renderers. |
| `database/` | App DB (SQLite) migrations and seeders. |
| `data/` | Contoso V2 Parquet + DuckDB file (generated; git-ignored). |
| `tests/` | `#[laravel::test]` feature tests and component tests. |
| `docs/talk-to-your-data-lite/` | Architecture, playbooks, sprint cards. |
| `.github/workflows/` | CI: lint, typecheck, tests on every PR (see playbook §17.4). |

## Conventions

### Code style

- **Lint + format**: `cargo fmt --check` + `cargo clippy --all-targets -- -D warnings`; frontend `npm run check` (Vite Plus) + `npm run types:check`.
- **Indentation**: 4 spaces (Rust, TS per skeleton `vite.config.ts` fmt), 2 spaces (JSON, YAML, MD).

### Commits

Conventional Commits per playbook §16.1. Scopes for this repo:

`(app)`, `(agent)`, `(llm)`, `(data)`, `(ui)`, `(meta)`, `(docs)`, `(ci)`.

### Branching

Git Flow per playbook §16.2:
- `main` — production. Receives merges from release branches only (after bootstrap).
- `dev` — default working branch.
- Feature work on `feat/<slug>` branches off `dev`. Push, wait for human review, then PR (§16.3).

### Bootstrap-phase exception

Until the `EPIC-001 — bootstrap` epic closes (its `exits_with` all checked), direct commits to `dev` are allowed for scaffolding work. After bootstrap, every feature goes through the §16.3 loop. The `.bootstrap-complete` marker file (or repo tag) signals the transition.

### Errors

- **Rust**: `thiserror` + one enum per module. No `anyhow` in domain/application; only in `main.rs`.
- **TypeScript**: `Result<T, E>` pattern (or whatever the playbook-ts addendum specifies). No throwing for expected control flow.

### Tests

- Unit tests next to the code; integration tests in a top-level `tests/` directory (or `__tests__/`).
- `cargo test` (Rust) · `npm run types:check` (TS) · `npm run eval` (tool-selection eval against the LLM) · `npm run qa` (scripted conversations).

## Definition of Done

<!--
Trim this checklist to the tier of this project. The blocks below are cumulative —
small includes feature-level; medium includes feature-level + small; etc.
A card is **not** Done until every applicable box is checked.
-->

### Feature-level (every tier)

- [ ] Acceptance criteria / validation rules **from the FRD** (or the SDD's §8 "Functionalities" at prototype/small, where the FRD is absorbed) are all checked.
- [ ] Feature `README.md` closing retro written (at minimum: what shipped, what got punted, surprises). **The code is the Act**; there is no separate `act.md`.
- [ ] Code merged into `dev` via PR squash-merge, after the human-validation pause (playbook §16.3).
- [ ] CI green: format + lint + typecheck + tests (playbook §17.4).
- [ ] No `TODO`/`FIXME` left without a matching entry in `open-questions.md` or an issue.

### Additional for `small`+

- [ ] Module `AGENTS.md` updated if the public surface changed.
- [ ] Tests cover happy path and at least one negative case (per playbook §10.5).

### Additional for `medium`+

- [ ] ADR written if a non-trivial lock-in decision was made (playbook §18).
- [ ] SDD updated if invariants or operations of a bounded context changed; FRD updated if acceptance criteria or validation rules changed.
- [ ] Doc-comments on new public items carry provenance (invariants, emitted events, consumers, ADR link — see playbook §12).

### Additional for `large`

- [ ] Redlines under `docs/talk-to-your-data-lite/dev-pipeline/redlines/` opened for non-trivial doc changes (SAD/SRS/SDD/FRD/data-model).
- [ ] Threat-model revisited if user-facing input shape changed.
- [ ] Migrations rehearsed against a production-like dataset.

### Epic-level (when this card closes an epic)

- [ ] All `exits_with` items in the epic file are checked.
- [ ] Epic moved to **Done** on the epics kanban.
- [ ] Release performed per playbook §16.4 (`dev → main`, tag, `CHANGELOG.md` entry).

## Local dev

```bash
# Initial setup (run once after clone)
npm install && cargo build
cp .env.example .env && cargo run -- key:generate && cargo run -- migrate

# Day-to-day
npm run dev                     # server (SERVER_PORT, default 3333) + queue + Vite (VITE_PORT, default 3000)
cargo test
cargo clippy --all-targets && npm run check
```

## Skills

- `.agents/skills/` — upstream Laravel Rust skills (framework docs lookup, database, Inertia, auth, testing, queues, validation, upgrading). Load the relevant one before touching that area.

## Things to NOT do

<!-- Anti-patterns specific to this repo. Add as the project teaches you. Examples: -->

- **Don't commit secrets.** `.env` is git-ignored; keep `.env.example` in sync when new vars are added.
- **Don't bypass Conventional Commits.**
- **Don't reference other projects** by hardcoded paths. If cross-project context matters, document it explicitly.
- **Don't mix domain and infra concerns** in the same module.

## Per-module AGENTS.md

Each `<crate>/`, `<package>/`, or `<app>/` has its own `AGENTS.md` with surface-specific conventions, commands, and points of attention. **Read it when you enter the directory.** A template lives at `docs/talk-to-your-data-lite/architecture/playbook/agents/module-AGENTS.template.md`.
