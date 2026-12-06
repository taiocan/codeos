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
