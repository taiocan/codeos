# BLAZE — blaze as an Optional Local Rust Accelerator (pilot)

**CLOSED 2026-11-29: NO.** No current blaze release works on this machine (Linux x86-64, ext4),
so WO-01 ended before installation, and WO-02..WO-04 did not run. Nothing was installed. Planned
2026-11-28; the human approved the plan with corrections, which are included here.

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

## Verdict (2026-11-29)

| Release | Linux x86-64 build | On this machine |
|---|---|---|
| `0.20261127.0` (stable) and `0.20261127.1` (canary) | none: v2 is ARM-first ("self-hosted AArch64 backend") | cannot install |
| `0.20261122.0` (last stable with x86-64) | yes | fresh install never writes the toolchain, so every build fails ([#2465](https://github.com/indexable-inc/blaze/issues/2465), open) |
| `0.20261105.x` | yes | builds nothing on ext4: needs `FICLONE`, with no copy fallback ([#1781](https://github.com/indexable-inc/blaze/issues/1781), open) |
| `0.20261030.1` (prerelease, before the v2 rewrite) | yes | the users' workaround; results from it would not describe the blaze that would be adopted |

Criteria 1 and 4 fail before any measurement, so the verdict is NO.

Re-look trigger: a stable release that ships Linux x86-64, installs fresh, and builds on ext4.
At that point, rerun WO-01 from its notes.

## Work orders

| WO | Goal | Status |
|---|---|---|
| [WO-01](WO-01-setup-and-supply-chain.md) | Install a pinned, verified blaze in isolation; confirm network behavior | Stopped: no working release (verdict above) |
| [WO-02](WO-02-behavioral-equivalence.md) | Tests and CLI behavior match cargo exactly | Not run |
| [WO-03](WO-03-speed-and-resources.md) | Measured speed and resource cost on real recompilation | Not run |
| [WO-04](WO-04-daily-use-and-decision.md) | One week of real use; net time saved; verdict | Not run |

The work orders run in order: WO-01, WO-02, WO-03, WO-04. If WO-02 fails, the initiative closes as
NO.
