# REVIEW-REVALIDATION-PACKET — Oversized Stage 8 packets for post-acceptance revalidation

Status: Recorded 2026-12-06 from IMPACT WO-01. Not started; no decision taken.

## Problem

The IMPACT WO-01 EvidenceAtlas replay (C-7 + DBA-39) assessed the revalidation candidate for
F-0001. The change was confined to the Charter and `codeos.yaml`, yet the Stage 8 packet carried
the whole feature: 476 KB, about 10x the 48 KB default budget EvidenceAtlas runs under. The reviewer
refused it. Stage 8 rejects `--base` (`SNAPSHOT_NOT_RECONSTRUCTIBLE`), so the review ran only under
the documented `CODEOS_PACKET_BUDGET_MODE=warn` override, as earlier EvidenceAtlas F-0001 reviews
did. A routine revalidation therefore needs a budget override every time.

## Related, not duplicated

- [REVIEW-BUDGET](REVIEW-shared-evidence-budget.md): shared production evidence inflating JamFree
  packets.
- [REVIEW-SCALE WO-03](261116-REVIEW-SCALE/WO-03-budget-guard.md): the budget as a fixed guard.

This item is the revalidation case: what a revalidation packet must contain to judge an identified
change against unchanged approved meaning.

## Next step

Measure the packet composition of the next real revalidation (EvidenceAtlas adoption) before
proposing any change.
