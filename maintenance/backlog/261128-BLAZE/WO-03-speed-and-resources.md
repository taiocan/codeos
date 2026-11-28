# WO-BLZ-03 — Speed and Resources

- **Class:** NORMAL.
- **Goal:** measure, rather than infer, blaze's speed and resource cost against cargo.

## Scope

Frozen edit set, applied to the workflow engine:

1. clean build;
2. no-op rebuild;
3. one-line body change in a leaf function;
4. signature change in a widely used type;
5. test edit followed by the test run.

Method:

- Every timed edit must force real recompilation. Use a unique edit for each iteration, such as a
  changed literal. Confirm the rebuild happened from cargo `-v` "Compiling" lines and from blaze
  `explain`/`why`. A cached or daemon-served result must not count as a speedup.
- Apply identical edits to both tools.
- Alternate which tool runs first on each iteration.
- Use at least 5 runs per scenario.
- Report the median and the spread for each tool and scenario, with no pooling.
- Measure resources for each scenario:
  - peak RSS (`/usr/bin/time -v`);
  - disk use (`du` of the blaze store and the cargo `target/`);
  - background or daemon CPU after the build;
  - startup overhead (`blaze version` and a no-op build).

## Acceptance

- The speed and resource table is recorded here, with the blaze version and the machine used.
- Scenarios 3–5 decide criterion 2 (a median speedup of at least 2×). Clean-build cost is recorded
  but does not decide adoption on its own.
