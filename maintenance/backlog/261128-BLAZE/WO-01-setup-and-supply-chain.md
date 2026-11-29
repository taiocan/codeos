# WO-BLZ-01 — Setup and Supply Chain

- **Class:** NORMAL. Nothing in the repository, `~/.cargo` or the rustup defaults changes.
- **Goal:** install a pinned and verified blaze in isolation, and establish its network behavior.

## Scope

- Pin the exact blaze version and its nightly toolchain identifier.
- Read the installer script before running it.
- Verify the installer and the downloaded toolchain against published checksums or signatures.
- Install to a user-local prefix only.
- Use a separate git worktree of `main`, so that blaze and cargo never share a `target/` directory.
- Network:
  - Keep the remote cache and `store publish` off.
  - Trace one build (`strace -f -e trace=connect`).
  - Also run `check`, `test` and `build` fully offline after warm-up. A trace alone cannot prove
    that there is no telemetry.

## Acceptance

- The following are recorded here: the blaze version, the nightly identifier, the checksum results,
  the outbound connections observed, and the offline result.
- Nothing outside the user-local prefix and the pilot worktree changed.

## Findings (2026-11-29)

- **Installer** (`https://ix.dev/blaze`, 389 lines, sha256
  `1c350bf14ec305c4f39b6f24debb59ee1dc341208090324be1a7f34427f66cbc`): read in full, nothing
  hidden. Where it writes:
  - `${CARGO_HOME:-~/.cargo}/bin` and `${BLAZE_HOME:-~/.blaze}`;
  - the toolchain shelf `~/.blaze/v2/toolchain/`, under the user's home; rustup is never read.

  An isolated install therefore sets `CARGO_HOME` and `HOME` to a pilot prefix for every blaze
  command. Its comments describe a daemon and an explorer page served by that daemon, so WO-03
  must measure both.
- **Integrity:** the archive is checked against `SHA256SUMS` from the same R2 bucket. The release
  has no signature. For `v0.20261127.0`, the R2 and GitHub copies of `SHA256SUMS` are
  byte-identical, which gives two independent channels.
- **Release:** no current release works on this platform and file system; see the README verdict.
  Stopped before installation.
