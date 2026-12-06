# WO-01 — Common assessment and conformance repairs

Applies to issued DBA-38/39 under existing authority: Governance v4 (revalidation when
Specification Package meaning and architecture are unchanged), Feature Workflow v14 dependency
sets, Doctrine v11 obligation meaning and verification.

## Change

The existing `AcceptanceAssessment` (`revalidation.rs`) becomes the only impact judgment.
Status, `plan`, `check --revalidation`, `prepare-candidate --revalidation` and `next` read it.

1. It records changed inputs with their files, affected evidence and changed approved meaning.
2. Reasons in precedence order: `SEMANTIC_CHANGE_REQUIRED` (Specification meaning or an owned
   `covers:` obligation's meaning changed or vanished), `ARCHITECTURE_CHANGE_REQUIRED`, restoration
   blocked on uncertainty (unapproved or malformed input, missing acceptance-time meanings) with a
   concrete `next`, `REVALIDATION_REQUIRED`. When in doubt, the earlier reason wins.
3. The revalidation trigger is the latest commit touching any changed input's file, including
   declared dependency additions.
4. Acceptance-time obligation meanings come from the bundle-bound F5 `behavior` record.
5. A qualification check counts for an obligation only while its recorded `configuration_sha256`
   equals the current `codeos.yaml`; otherwise qualification is renewed.
6. A revalidation candidate binds the assessed input state; any later change makes it, its review
   and its record unable to restore validity.

## Verification

Engine tests and disposable replays (approvals marked SIMULATED): baseline; C-7 + DBA-39;
DBA-only; implementation-only; Charter plus implementation change; successive revalidations;
unapproved Charter; malformed `covers:`; owned C-20.1 changed; missing acceptance-time meanings;
failed qualification; missing review; configuration mismatch; change after candidate preparation.
`dba/04-tools/tests/run.sh`, clippy, JamFree regression, qualified release. Closes when the real
EvidenceAtlas adoption restores F-0001 through the supported route and the human accepts.

## Results (2026-12-06)

- Engine: e230acc, c606329. Qualified release `codeos-2d851e05ee62e830`.
- `tests/change_impact.rs` (9 tests) covers every listed case. The full engine suite passes (278
  tests: 269 existing, unchanged, plus 9 new), and so do `dba/04-tools/tests/run.sh` and clippy.
- Live JamFree (DBA-36) on the new release: 4 VALID, unchanged. Live EvidenceAtlas (DBA-38):
  F-0001 VALID.
- Disposable EvidenceAtlas replay (C-7 + DBA-39, approvals SIMULATED). Status, plan and next agree
  on the route: stale product journey, then runtime events re-observed, then pre-candidate
  qualification with the accepted includes, then the revalidation candidate. One real Codex Stage 8
  review returned BLOCKED, because S-1's Power BI page check was not inspectable in the packet. That
  is an EvidenceAtlas evidence gap that a passing review on the same artifacts did not raise.
  Validity correctly stayed STALE with next "resolve the assessment".
- The real EvidenceAtlas adoption followed through its own decisions (below).

## Live EvidenceAtlas adoption (2026-12-06)

- Qualified release `codeos-1d06a8105b7b357b`. Paired approved C-7 and DBA-39 change at
  EvidenceAtlas `1c44d8a`. The C-7 qualification check rejects disagreement between the Charter
  and the resolved DBA configuration.
- Owner B4 confirmation and live qualification, 14 runtime events, and revalidation candidate
  `66aac084131cc8b0189808304a985ff777748bed88374e65a3d0b7a37de0853d` are recorded at
  `e1f2800`. Codeos reused the applicable deterministic evidence.
- Live Stage 8 assessment `ASSESS__F-0001__8__CANDIDATE-66aac084131c` returned PASSED with
  full coverage and zero redactions. The packet included the genuine owner S-1 Power BI page
  check in WO-A3. EvidenceAtlas `585b40c` preserves the assessment and packet.
- F-0001 returned to VALID with the original F9 receipt
  `bff366e2a5218bdfd53a218e794b777936691f5455d2b59cfb3b9c441bee5bdf`. The historical F9
  ledger entry, product code, and approved F-0001 Specification Package were checked unchanged.
