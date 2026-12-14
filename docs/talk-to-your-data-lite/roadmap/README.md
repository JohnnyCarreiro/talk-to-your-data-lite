# Roadmap — the production pipeline (prototype tier)

A **prototype** validates an idea fast (solo, ~1–2 months). The roadmap is **ref-based** like the higher tiers — so it **graduates to `small` with zero rework** — but stripped to the essentials:

- **No milestone.** The POC *is* the milestone — it ships as the `v0.1.0` tag, not a card/folder. (`01-milestones/` does not exist here; it appears on promotion to `small`.)
- **SDD optional.** If the idea is well-formed, author `architecture/sdds/sdd-<ctx>.md`. **No FRDs** at this tier — a functionality is just a feature card (or a line in the SDD's §8, if you keep one).
- **Two levels: epic → feature.** `02-epics/` + `03-features/` (ref-based; a feature **inherits its epic's number** — playbook §16.2).

## Layout

```
roadmap/
├── 00-dashboard/   (optional) 00-dashboard.md + 02-epics / 03-features boards
├── 02-epics/       <NNN>-<slug>.md        (+ README)
└── 03-features/    <EPIC-NNN>-<slug>.md   (+ README)
```

No `01-milestones/`, no `frds/`, no `sprints/`. Containment is by **reference** (`epic:` / optional `frd:` frontmatter).

## Branches & CI — the backbone is kept

`epic/<NNN>-<slug>` + `feat/<EPIC-NNN>-<slug>` → feat merges **locally** into the epic → **PR `epic → dev`** (CI runs) → **`dev → main`** + tag `v0.1.0` at PoC delivery. **No `release/` branch** (no milestone to stabilise). The PR-gate stays even solo — the **CI/CD actions** are worth it, and keeping `epic`/`feat` is what makes graduation free.

## Flow (solo, collapsed — no tech-lead/dev roles, no `docs/plan-*` spec branch)

1. `architecture/srs+sad.md` (the essentials — WIP) + an SDD if the idea merits it.
2. Create `epic/<NNN>-<slug>`; list the features in the **epic card** (order/deps live there).
3. `feat/<EPIC-NNN>-<slug>` → build (code = the Act) → merge locally → durable decision → **ADR**.
4. `epic → dev` (PR/CI) → POC delivered → `dev → main` + `v0.1.0`.

## Graduation → small

Add `01-milestones/`, turn on FRDs + the spec/roles flow (methodology §4.0). Nothing is lost — `srs+sad.md` seeds the SDD; the ADRs are already there.
