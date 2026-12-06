# STATUS-REVALIDATED-QUALIFICATION — Project quality reports STALE after a valid revalidation

Status: Recorded 2026-12-06 from IMPACT WO-01 acceptance. Low priority; not started.

## Problem

After EvidenceAtlas revalidated F-0001 under DBA-39 (585b40c), status shows F-0001
`COMPLETE · VALID` but `Project quality STALE — F-0001 F9 project_qualification record is stale:
'charter' changed`. Health (`health.rs`, project qualification) evaluates only the latest F9
`project_qualification` record against current bindings. It cannot tell a historical acceptance
record superseded by a passed revalidation from current qualification that is genuinely stale.

## Constraint

Historical F9 evidence is not altered (human decision 2026-12-06). Any fix changes reporting only.
