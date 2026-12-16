# ADR-0007 — SQL view and per-answer stats as switches, off by default

- **Status:** Accepted
- **Date:** 2026-12-16
- **Milestone / Sprint:** bootstrap (Track A demo)

## Context

Showing the SQL behind each chart and the timing/token numbers is great for a demo and for support, but in
a product the SQL exposes the schema and how data is filtered: it must not be visible to every user.

## Decision

We will ship two UI switches, **Show SQL** and **Show stats**, off by default and remembered per browser
(localStorage). Every chart, catalog or free SQL, carries its formatted SQL. The README and the marketing
material describe the SQL view as a **debug / support feature that sits behind a permission in a product**.

## Alternatives considered

- **Always show SQL** — leaks the schema; noisy for business users.
- **Remove it** — loses the strongest proof of 'the AI writes the SQL, the code checks it'.

## Consequences

- Screenshots and videos can show or hide the views as needed.
- The MVP must gate both views by role (e.g. support, admin).

## References

- [SRS + SAD](../srs+sad.md)
