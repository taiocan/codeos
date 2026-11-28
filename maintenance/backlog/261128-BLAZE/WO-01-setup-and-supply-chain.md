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
