# OBLIGATIONS — Charter Obligations to Verified Acceptance

Planning context only. Git remains authoritative. Opened after the fact on 2026-11-26 to hold the
change report of the DBA-38 candidate.

## Origin

The EvidenceAtlas Charter-to-Intent review found 100% ID-level coverage (12/12 O, 22/22 R, 25/27 C)
yet real gaps: compound requirements only partly specified (R-8), cross-feature obligations without
end-to-end proof (C-20, C-27, C-3), and milestones without an acceptance owner. Root causes in CodeOS:
R-items were not a CodeOS concept, trace was ID-level and Intent-targeted, non-feature obligations
had no owner type, and coverage was never separated from verification.

## Human decisions (2026-11-26)

- Direction approved with modifications. No separately maintained compliance matrix; work orders and
  wall-clock sizing stay out of the governed path.
- R-items are a first-class Charter category.
- Exactly one accountable verification owner per obligation, with one or more mandatory checks.
  VERIFIED needs current passing evidence from every mandatory check. Contributions never establish
  compliance.
- Milestones aggregate existing product-journey, integration, qualification and evaluation evidence.
  No parallel milestone workflow.
- The whole-Charter hash and its integrity guarantees stay. Per-clause meaning digests are added for
  targeted invalidation only.
- Semantic reviewers stay advisory. Legacy or unassessed obligations are reported apart from
  verified ones.
- Scenario checks use scenario-tagged tests and reuse `test_evidence.rs`.
- No additional governance artifacts, review stages or workflow layers.

## Change (DBA-38 candidate)

| Component | Change |
|---|---|
| Doctrine v11 | Outcomes, Requirements, System Constraints and Milestones are Charter obligations; atomicity; one owner; ALLOCATED, SPECIFIED and VERIFIED reported apart; UNASSESSED is never verified |
| Feature Workflow v16 | Clause IDs (`R-8.3`) and meaning digests; `[S-k]` scenario IDs with `covers:` and `contributes:`; test tag `fnnnnsk`; F9 blocked while an owned obligation is not VERIFIED |
| Reviewer Tool Contract v24 | Stages 2 and 3 show the exact clause beside its covering scenarios; Stage 5 shows each scenario's test tag; advisory, no new required input |
| Engine | `obligations.rs` and `codeos-workflow obligations`; v16 records keep `details.obligation_meaning` as a recorded value, not a dependency |
| Guidance | Requirements and Milestones tables in the Charter template, scenario IDs in the Contract template, prompt guidance gated on v16, five glossary terms |
| Candidate | `maintenance/candidates/dba-38.yaml` |

Design choices to keep in view:

- A clause row `R-8.1` makes `R-8` a grouping row whose state is its weakest clause.
- Constraint clauses `C-n.k` sit in a separate table, because project qualification reports only
  `C-n`; its existing check stays intact.
- SPECIFIED means the human-approved Contract; the reviewer's judgment never sets a state.
- Under v16, a malformed `covers:` line blocks recording verification results until it is fixed.

## Verification

- 20 new tests (19 engine, 1 reviewer): an untagged passing test, a stale tagged test, and a failed,
  flaky or only skipped tagged test cannot verify; passing feature scenarios with a failed
  integrated journey cannot verify; a reworded clause under the same ID needs reassessment; legacy
  evidence never counts; an unrelated Charter edit stales the whole-Charter binding but keeps
  unaffected clause results current, while every other dependency still applies; contributions
  alone never verify; two owners, unknown IDs and invalid milestone aggregation are findings.
- `dba/04-tools/tests/run.sh` PASS; both engines clippy-clean.
- EvidenceAtlas replay on a scratch copy (the live project untouched): with R-8, C-20 and C-27
  atomized, R-8.4, R-8.6, R-8.7 and C-27.2 have no owner, M-1 cannot pass ALLOCATED, and nothing
  reaches VERIFIED. The replay's `covers:` lines were written from the review, not by EvidenceAtlas.

## DBA-39 candidate (2026-11-28)

DBA-38 was issued as the new-project default on 2026-11-26 (7da482e). Review then found that
Feature Workflow v16 lets a duplicate `covers:` remove an obligation's owner, so no feature's F9 is
blocked by it, and that a future draft could break an earlier feature's F9 check.

Human decisions 2026-11-28: issued v16 stays as issued, and the correction is Feature Workflow v17,
DBA-39 candidate (`maintenance/candidates/dba-39.yaml`). Only approved Contracts decide ownership
and F9 blocking. A draft duplicate is a finding reported to the draft by preflight, never blocking
the approved owner. Approved duplicates block every covering feature. Historical records stay
immutable.

Repairs that apply to v16 as issued: obligation evidence is read only for approved Contracts and only
for the feature being checked, and a missing record no longer computes bindings. Preflight checks the
Observation Mode line under workflow governance v3 or later, as candidate and revalidation already
did.

Known risk for projects on DBA-38 (v16 as issued): a second Contract that `covers:` an obligation,
even a draft, leaves it without an owner, and no feature is blocked at F9 by it. A feature can then
be accepted without that obligation VERIFIED. The issued behavior is kept and pinned by
`duplicate_obligation_coverage_follows_the_selected_feature_workflow`. A DBA-38 project should keep
each obligation covered by one Contract until it moves to DBA-39. Audit 2026-11-28: EvidenceAtlas,
the only local DBA-38 project, has no obligation covered by more than one Contract.

End-to-end evidence: that replay test runs the CLI (`obligations`, `preflight`) and the F9
requirement's own query (`unverified_owned`) under the resolved configuration. Local runs use DBA-38.
`qualify-candidate.sh` runs it under the materialized candidate, which is the only supported way to
exercise v17 on a project before issuance. It does not drive a feature through F1–F9.

Intermittent failure, 2026-11-28: one `run.sh` run failed
`checker::journey_tests::integrated_baseline_uses_declared_project_native_command_without_docker`
with `Text file busy (os error 26)` when it executed a script it had just written. It passed in three
isolated reruns and the next full run. This is unrelated to OBLIGATIONS, but it is not shown
reliable. Investigate if it recurs.

## Open

1. Done 2026-11-28: `qualify-candidate.sh dba-39` passed (full suite, downstream compatibility,
   qualification replay under DBA-39 including the v17 case). `qualified_candidate_sha256:
   777651fcd59731c2334d28e32b4e951ecaa1fb9d93f0d1cc60609c55041255f4`. The first attempt failed
   because the new replay case rejected the DBA-28 guard run; fixed in c080445. Qualified release
   `codeos-a6aa4c73a7cd97e0`, and both binaries verify. JamFree regression: the pinned snapshot
   replays match their goldens. Live JamFree (DBA-36) `status` with the new release exits 0, all
   four active features are VALID and COMPLETE, and its tree is unchanged. Its STALE platform
   assurance and project-quality domains come from JamFree-side `codeos_yaml` and execution-identity
   changes, not from this release.
2. Done 2026-11-28: the human accepted the protected invariant, on the understanding that tests are
   evidence, not proof. An exhaustive check (`v17_no_covered_obligation_silently_satisfies_f9`,
   4096 cases) found no covered obligation that satisfies F9 unless its covering feature owns it
   VERIFIED.
3. DBA-39 issued 2026-11-28 (9bc2d7d). DBA-38 stays the new-project default until one real feature
   acceptance under DBA-39 validates v17 end to end (F1–F9 is not driven by any test). Then the
   default can be promoted.
5. Push the local commits after the human reviews the outgoing range.
4. EvidenceAtlas adoption: atomize its Charter and declare `covers:` in its Contracts.

Whether the DBA-38 JamFree regression and invariant acceptance happened before its issuance is not
recorded here.
