# Features

The unit of deliverable work — **1 Feature = 1 FRD, 1:1**. A feature realizes one functionality of its epic; the feature card here is the **live build trail**, and **the code is the Act** (RPA is a mental discipline — no `research.md`/`plan.md`/`act.md`).

Cards live flat here as `<NNN>-<slug>.md`; status drives the `../00-dashboard/03-features.board.md` kanban (**Todo · Doing · Review · Done**). Create one with `.obsidian/templates/feature-template.md`.

## Containment is by reference

A feature card declares its parents in frontmatter — `epic: <id>-<slug>` and `frd: <slug>` — **not** by folder nesting. Re-parenting is a field edit; the hierarchy renders in `../00-dashboard/00-dashboard.md`.

## The FRD (spec) vs the feature card (trail)

- The **FRD** is the *specification* — acceptance criteria + Tasks. It lives in `../../architecture/frds/frd-<slug>.md`.
  - **At `small`** the FRD is **absorbed** in the owning SDD's "Functionalities" section (one block per functionality) — there is **no** separate `frd-<slug>.md` file. The feature card pulls its acceptance + Tasks from that SDD block.
  - **At `medium`+** the FRD **splits out** into its own flat file `frd-<slug>.md` (playbook §22). The feature card's `frd:` points at it.
- The **feature card** (here) is the *trail*: goal, the Tasks as a `- [ ]` checklist, notes/surprises, and a short retro on close.

## Workflow

1. **Todo** — Card created (promoted from backlog or spun off an active epic). `epic:` set; `frd:` set if the FRD exists.
2. **Doing** — Author/locate the FRD, pull its Tasks into the card as a checklist, write the code (the Act). Follow the project's branching for the feature (playbook §16.2 / project AGENTS).
3. **Review** — Human gates per playbook §16.3 (pull the branch, run it, review code + docs).
4. **Done** — Feature ships; check the Tasks; add a one-line retro. Update `../../architecture/playbook/` or `../../architecture/adrs/` if it produced durable rules/decisions.
