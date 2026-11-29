# EvidenceAtlas — DBA-39 Adoption Plan (OBLIGATIONS Open item 4)

Prepared 2026-11-28, and the human approved preparing it. **Not executed: EvidenceAtlas is
unchanged.** The plan runs when EvidenceAtlas work resumes. EvidenceAtlas's own development
decides when F9 is reached. It is never forced in order to validate DBA-39.

## Evidence (simulated, 2026-11-28)

The simulation used a disposable clone of EvidenceAtlas `22306f6` with `dba_configuration: DBA-39`,
committed, and release `codeos-5af1c7b1d6dbc832`. It excluded the uncommitted F-0002 edits in the
live tree.

- `status`: the only differences from DBA-38 are the authority name (`workflow-feature/v17.md`) and
  the support line. All checkpoint states are unchanged:
  - F-0001 has F1–F3 PASS, F4 WAITING_HUMAN (no `early_preview` decision), and F5–F9 BLOCKED.
  - F-0002..F-0006 are BLOCKED at F1.
- F-0001's F3 records (smoke and product_journey, 2026-11-27) stay current after the configuration
  commit.
- `obligations`: identical under DBA-38 and DBA-39. There are 27 SPECIFIED, 3 ALLOCATED and
  155 UNASSESSED obligations, and 124 findings, every one "no accountable verification owner".
  There are no duplicate-coverage findings.
- `preflight` `obligation-coverage` passes for F-0001..F-0006. Only F-0001 (APPROVED) declares
  `covers:`, for C-20.1, C-20.2, C-20.4 and C-27.2. F-0002..F-0006 are DRAFT with no `covers:` or
  `contributes:` lines.

## Plan

1. **Configuration.** Make one EvidenceAtlas commit that changes `codeos.yaml`
   `dba_configuration: DBA-38` to `DBA-39`. Commit or set aside the in-progress F-0002 edits first,
   so that the adoption commit holds only the configuration line.
2. **Impact check.** Run `codeos-workflow status` and `preflight` for each feature. Compare them with
   the evidence above. Any checkpoint or validity change other than the authority name stops the
   adoption for diagnosis.
3. **Revalidation and human decisions.** No approval or record is expected to be invalidated.
   F-0001 still needs its F4 `early_preview` decision, which is an existing human decision unrelated
   to DBA-39. No qualification exists yet, so none goes stale.
4. **Obligation coverage.** This is not part of the adoption commit. It is ordinary EvidenceAtlas
   specification work.
   - **F-0001:** keep only the obligations its approved Contract actually verifies (C-20.1, C-20.2,
     C-20.4, C-27.2). F-0001 already `contributes:` to C-20.3, C-27.1, O-7.1, O-9.1, R-7.2, R-19.1
     and R-21.2. Each of these needs a human decision on its intended owner. A contribution never
     makes F-0001 the owner, and F-0001 must not be given an obligation just to complete the report.
   - **Future features (F-0002..F-0006 and features not yet written):** each declares `covers:` for
     its own intended obligations as its Contract is drafted. `preflight` reports any duplicate on
     the draft before approval.
   - **Unallocated `O-n` and `R-n` rows:** they stay UNASSESSED, and they are reported, not hidden,
     until a feature or Milestone owns them.
5. **Acceptance criteria for the pilot.** The pilot succeeds when F-0001 reaches F9 through its
   normal course under DBA-39, with every obligation it owns VERIFIED and no `obligation-coverage`
   or duplicate finding. That acceptance is the evidence for promoting DBA-39 to the new-project
   default.
6. **Rollback.** Revert the single adoption commit, which restores DBA-38. No record format changed
   between v16 and v17, so records made under DBA-39 stay readable under DBA-38. Rolling back
   restores the v16 duplicate-coverage loophole, so keep each obligation covered by one Contract.
