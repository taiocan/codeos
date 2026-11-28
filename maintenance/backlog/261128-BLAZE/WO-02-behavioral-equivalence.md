# WO-BLZ-02 — Behavioral Equivalence

- **Class:** NORMAL. This work order is the gate for the whole pilot.
- **Goal:** blaze-built code behaves exactly like cargo-built code on both engines.

## Scope

Run on `dba/04-tools/workflow/engine` and `dba/04-tools/reviewer/engine`.

- **Toolchain:** cargo with Rust 1.93.0 remains the compiler that decides acceptance. Record any
  code that blaze's nightly accepts and 1.93.0 rejects, or the reverse, as a finding.
- **Tests:** compare `blaze test` with `cargo test --locked` on:
  - the result of every test (pass, fail or ignored);
  - the overall exit status.

  Matching test names alone is not enough.
- **Binaries:** run the same representative CLI commands with the blaze-built and the cargo-built
  binary, against identical copies of the same fixtures (for example preflight, and a
  candidate/obligations run on a fixture project). Diff:
  - stdout and stderr;
  - exit codes;
  - side effects, meaning the files written or modified in the fixture tree, compared by hash.

## Acceptance

- There are zero unexplained differences, and the comparison is recorded here.
- Any unexplained difference closes the initiative as NO. Report the issue upstream and do not work
  around it.
