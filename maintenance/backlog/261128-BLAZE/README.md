# BLAZE — blaze as an Optional Local Rust Accelerator (pilot)

**OPEN.** Planned 2026-11-28. The human reviewed the pilot plan and approved it with corrections,
which are included here.

This file is planning context only. Git is authoritative. The class is NORMAL, because the pilot
changes no release process, CI, toolchain lock or governance rule. Boundary: cargo with Rust 1.93.0
remains the only gate for commits, CI, qualification and `build-qualified-release.sh`. If adopted,
blaze becomes an optional inner-loop accelerator. It never replaces cargo.

## Origin

The human is considering [blaze](https://github.com/indexable-inc/blaze) to speed up Rust builds,
and asked for a pilot to decide whether it is mature enough to use by default.

## Evidence (2026-11-28)

- blaze replaces `cargo` for `build/check/run/test` with its own pipeline:
  - the rust-analyzer parser;
  - Cranelift;
  - wasmtime for proc macros and build scripts;
  - its own linker.
- It runs on its own pinned nightly, which is not stable Rust, whatever its release channel is
  called. It ignores `rust-toolchain.toml`.
- Its own guidance: "Keep `cargo check` or your CI as the final word."
- Its published benchmarks show substantially higher memory use in some workloads.
- Codeos pins Rust 1.93.0 (`rust-toolchain.toml`, `maintenance/release-lock.json`), and
  `build-qualified-release.sh` builds with `cargo build --release --locked`. A blaze build can
  therefore never be a release, qualification or CI artifact.
- In scope: two engines, `dba/04-tools/workflow/engine` (about 23k lines, `build.rs`, 21 test
  files) and `dba/04-tools/reviewer/engine`.

## Decision criteria

Adopt blaze as an optional local accelerator only if all of these hold:

1. All Codeos tests and the representative CLI behaviors and side effects match cargo (WO-02).
2. Real incremental scenarios show a median speedup of at least 2× (WO-03).
3. No unexplained correctness differences occur during the pilot (WO-02, WO-04).
4. Memory, disk, background CPU and network behavior are acceptable, and blaze works offline
   (WO-01, WO-03).
5. The net developer time saved stays meaningful after the mandatory cargo checks (WO-04).

Criterion 5 decides: real development time saved, without making Codeos verification any less
reliable. If any criterion fails, the verdict is NO. Look again only when a new blaze release
addresses the recorded findings.

## Work orders

| WO | Goal | Status |
|---|---|---|
| [WO-01](WO-01-setup-and-supply-chain.md) | Install a pinned, verified blaze in isolation; confirm network behavior | Open |
| [WO-02](WO-02-behavioral-equivalence.md) | Tests and CLI behavior match cargo exactly | Open |
| [WO-03](WO-03-speed-and-resources.md) | Measured speed and resource cost on real recompilation | Open |
| [WO-04](WO-04-daily-use-and-decision.md) | One week of real use; net time saved; verdict | Open |

The work orders run in order: WO-01, WO-02, WO-03, WO-04. If WO-02 fails, the initiative closes as
NO.
