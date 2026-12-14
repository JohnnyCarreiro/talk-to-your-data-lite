# Software Design Documents (SDDs) — optional at prototype

At **prototype** the SDD is **optional**. Default: design lives in `../srs+sad.md` (combined) + `../adrs/`, and a functionality is just a **feature card** in `../../roadmap/03-features/`.

**Adopt an SDD only if the idea is well-formed** and the domain is worth mapping — then author the flat file `sdds/sdd-<ctx>.md` (identity = slug, no number; see `playbook-base.md` §22.1). List its functionalities in the SDD's §8 inline.

**There are no FRDs at this tier.** A functionality never gets its own `frd-<slug>.md` here — it's a feature card (or an §8 entry). FRDs turn on at `medium`+ (or `small`, absorbed in the SDD).

**Graduation → small/medium:** the SDD you wrote here carries over unchanged; FRDs split out then if needed.
