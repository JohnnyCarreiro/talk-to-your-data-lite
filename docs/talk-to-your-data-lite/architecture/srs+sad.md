# Talk to Your Data Lite — SRS + SAD (combined)

For prototypes, requirements (SRS) and architecture (SAD) live in one file. Promote to separate `srs.md` + `sad.md` when the project graduates to `medium` tier.

## 1. Software Requirements (SRS)

### 1.1 Purpose

<!-- What is Talk to Your Data Lite? What problem does it solve? Who's the user? -->

### 1.2 Functional requirements

| ID | Requirement | Status |
|----|-------------|--------|
| REQ-001 | <!-- e.g. "User can run X with Y input" --> | planned |

### 1.3 Non-functional requirements

<!-- Performance, security, observability, accessibility, etc. -->

### 1.4 CLI / API surface (if applicable)

<!-- Subcommands, flags, exit codes. Or HTTP endpoints + verbs. -->

### 1.5 Out of scope

<!-- Explicit non-goals. -->

---

## 2. Software Architecture (SAD)

### 2.1 High-level shape

<!-- What's the project's structural model? Single binary? Workspace with crates? Service + UI? -->

```
talk-to-your-data-lite/
├── ...
└── ...
```

### 2.2 Modules / components

<!-- One paragraph per module. What does each own? -->

### 2.3 Dependencies

<!-- External crates / packages, daemons, system requirements. -->

### 2.4 Dataflow

<!-- For non-trivial flows: ASCII diagram or numbered steps. -->

### 2.5 Threat model summary

<!-- One paragraph. If serious, expand into threat-model.md. -->

### 2.6 Future directions

<!-- What's on the roadmap that affects architecture? -->

---

## 3. Tactical design & functionalities (absorbed SDD + FRD)

<!--
At prototype tier the SDD (tactical design of a coherent DOMAIN) and the FRD (the "what" of a
functionality) are BOTH absorbed here — the way SRS+SAD are combined above. Keep the logical
separation: §3.1/§3.2 are SDD-level (the model); §3.3 is FRD-level (per-functionality intent +
acceptance + validation + Tasks). When the project graduates to `small`, this promotes to the flat
file `architecture/sdds/sdd-<slug>.md` (one SDD per domain; FRD still absorbed in the SDD's §8); at
`medium`, FRDs split out into their own flat files `architecture/frds/frd-<slug>.md` (1:1 with a
Feature). Docs here are management-agnostic: a management Epic *references* this domain via `sdd:`
(Epic : SDD ≈ 1 : 1); the doc never points back.
-->

### 3.1 Aggregates / domain types

<!-- Name the aggregate roots / main types and their key invariants. Lightweight at this tier. -->

### 3.2 Use cases / operations

| Operation | Input | Output | Errors |
|-----------|-------|--------|--------|
|           |       |        |        |

### 3.3 Functionalities (absorbed FRDs)

<!-- One block per functionality: business intent · acceptance criteria · fine validation rules ·
Tasks (1–2 day units). Each functionality IS one Feature (1:1). Its Tasks are built bottom-up:
entity → aggregate+repo+use-cases → infra/routes. The feature's **card** is the ref-based
`../../roadmap/03-features/<EPIC-NNN>-<slug>.md` (the live trail — Tasks as a `- [ ]` checklist);
the **code is the Act** in the source tree. RPA is a mental discipline, not files: no
`research.md`/`plan.md`/`act.md`; durable decisions go to an ADR. -->

### 3.4 Behavioral API surface

<!-- Routes expose the use-case / intent, NOT status patches:
`POST /appointments/:id/confirm`, `…/cancel` — NOT `PATCH /appointments/:id {status}`.
See `playbook-base.md` §6.1. -->

| Method | Route | Use case |
|--------|-------|----------|
|        |       |          |
