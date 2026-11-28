# WO-BLZ-04 — Daily Use and Decision

- **Class:** NORMAL.
- **Goal:** determine the net developer time saved in real work, and decide.

## Scope

- Use `blaze check/test` for the inner loop of real Codeos work for one working week. Do not create
  work only to feed the pilot.
- Run `cargo test --locked` before every commit, as always.
- Record for each session:
  - time spent waiting on blaze;
  - time spent on the cargo gate that was still required;
  - any disagreement with cargo;
  - crashes and unsupported cases.

## Acceptance

- The tally and the verdict against the five README criteria are written into the README, which then
  changes the initiative status.
- On YES: a separate NORMAL change adds one line to the developer docs presenting `blaze` as an
  optional accelerator. Release, CI, the toolchain lock and governance stay unchanged.
- On NO: the README records the findings that a later blaze release would have to address.
