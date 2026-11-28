# Active Codeos Backlog

This index lists only current proposed, piloted, or in-progress Codeos work. Completed, closed, and
superseded briefs are preserved under `maintenance/archive/self-development/backlog/completed/`. Git records
implemented changes; this file is planning context, not workflow state or implementation authority.

Initiative folders are named `YYMMDD-<ID>`, where `YYMMDD` is the initiative's creation date (for
example `261122-REVIEWER-AVAIL`). Prose, commit messages, and the Feature ID column use the ID alone.
Legacy single-file briefs keep their original names.

Each initiative's own README or brief is authoritative for its state; this index only groups them.

## Active / blocking

| Feature ID | File | Title | Status |
|---|---|---|---|
| OBLIGATIONS | `261126-OBLIGATIONS/README.md` | Charter obligations to verified acceptance | DBA-39 (Feature Workflow v17) issued 2026-11-28; default stays DBA-38 until a real feature acceptance validates v17; push pending review |

## Queued

| Feature ID | File | Title | Status |
|---|---|---|---|
| BLAZE | `261128-BLAZE/README.md` | blaze as an optional local Rust accelerator (pilot) | WO-01..WO-04 open; starts after OBLIGATIONS |

## Waiting on external triggers

| Feature ID | File | Title | Status |
|---|---|---|---|
| REVIEW-SCALE | `261116-REVIEW-SCALE/README.md` | Deterministic review accounting | WO-03 waits for passing DBA-33 or later Stage 8 packets |
| LEARNING | `261115-LEARNING/README.md` | Default guided user learning (DBA-32) | DBA-32 issued and default; pilot (scenario 14) and acceptance pending |
| ECP | `261010-ECP/README.md` | Engineering Control Panel | WO-07 AUTO execution decision brief waits for JamFree AUTO evidence |
| SKELDEPS | `261123-SKELDEPS/README.md` | Vulnerable dependencies in the initializer skeleton | WO-03 waits for JamFree's next feature; WO-04 waits for Rust 1.94 |

## Deferred

| Feature ID | File | Title | Status |
|---|---|---|---|
| PLAT | `261020-PLAT/charter.md` | Platform Assurance and Live Health | WO-05 deferred (no qualified source); WO-06 deferred (no approved need) |
| DBAMON | `261122-DBAMON/README.md` | DBA Monitor (Power BI projection) | WO-06 deferred until real use shows value |

## Needs disposition

| Feature ID | File | Title | Status |
|---|---|---|---|
| DBA22-PILOT | `DBA22-PILOT-workflow-friction.md` | DBA-22 pilot workflow friction and hardening candidates | Proposed 2026-10-07; never analyzed |
| JAMFREE-F0001 | `JAMFREE-F0001-bound-event-evidence.md` | Canonically bound runtime-event verification | Implemented; the brief records `DO NOT ADVANCE` (no failure events). Whether its acceptance obligations were later met is not recorded |
| STAGE8-EVIDENCE | `STAGE8-inspectable-verification.md` | Stage 8 inspectable verification evidence | Implemented; the JamFree F-0001 proof is not recorded |

## Closed

| Feature ID | File | Title | Status |
|---|---|---|---|
| STAB | `261010-STAB/charter.md` | Delivery stabilization | Closed 2026-10-19 |
| FAI | `261015-FAI/charter.md` | Feature-atomic invalidation | WO-01..WO-04 accepted by 2026-10-17 |
| SPERF | `261015-SPERF/charter.md` | Status evaluation performance | Accepted 2026-10-16 |
| DQA | `261017-DQA/charter.md` | Delivery qualification and assurance | Closed 2026-10-19 |
| TSTAT | `261017-TSTAT/charter.md` | Compact terminal status | Accepted 2026-10-17 |
| VALIDITY | `261117-VALIDITY/README.md` | Dependency-accurate validity | Closed 2026-11-18 (DBA-35, DBA-36 issued) |
| REVIEWER-AVAIL | `261122-REVIEWER-AVAIL/README.md` | Reviewer unavailability diagnostics | Closed 2026-11-22 (WO-01 accepted) |
| CIFAST | `261126-CIFAST/README.md` | Fast, trustworthy CodeOS CI | Closed 2026-11-26 |

## Superseded

| Feature ID | File | Title | Status |
|---|---|---|---|
| REVIEW-BUDGET | `REVIEW-shared-evidence-budget.md` | Shared production evidence in Stage 8 packets | Superseded by REVIEW-SCALE 2026-11-15 |
