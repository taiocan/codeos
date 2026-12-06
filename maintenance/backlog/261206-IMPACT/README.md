# IMPACT — One Change-Impact Assessment

Planning context only. Git remains authoritative. Opened 2026-12-06 from the VALIDITY correction
"revalidation after a Charter or DBA change".

## Origin

An approved EvidenceAtlas C-7 + DBA-39 change made F-0001 `STALE / REVALIDATION_REQUIRED`, but
revalidation was refused and `next` named a route that could not run. Current validity, the
revalidation trigger, evidence reuse and `next` each judged change impact separately. Two Doctrine
v11 gaps sit underneath: a changed owned-obligation meaning never stales validity, and
qualification evidence is not bound to the configuration it consumed.

## Human decisions (2026-12-06)

- One authoritative change-impact assessment across all consumers.
- Changed approved meaning takes precedence over evidence deficiencies.
- Uncertain semantic impact prevents validity restoration.
- Candidates and reviews bind the complete relevant input state.
- Configuration currency means the configuration the check actually consumed.
- Migration and semantic decisions use existing governance mechanisms.
- Conservative invalidation over sophisticated impact analysis; no efficiency work beyond
  correctness; no new subsystems, artifacts or governance mechanisms.
- Review reuse is deferred.
- B4 human confirmation, F7 authority, historical records and implementation-change behavior are
  preserved.
- Declared dependency additions are already covered by the governed revalidation term
  (conformance, WO-01). Undeclared governing inputs extend its meaning (new semantics, WO-02,
  version-gated, separate approval).

## Work orders

| WO | Class | Title | Status |
|---|---|---|---|
| [WO-01](WO-01-common-assessment.md) | PROTECTED (conformance) | Common assessment and conformance repairs | Implemented and pushed 2026-12-06 (e230acc, c606329, e6f4933; release codeos-1d06a8105b7b357b); OPEN until the EvidenceAtlas adoption succeeds and the human accepts |
| [WO-02](WO-02-complete-input-binding.md) | PROTECTED (new semantics) | Complete input binding, Feature Workflow v18 / DBA-40 | Awaiting semantic approval |

This table is the only place WO status is kept.
