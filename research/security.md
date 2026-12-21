---
targets: [rust-1.100, edition-2024]
last-reviewed: 2026-11-29
sources: [anssi-rust, corrode]
---

# Security: the secure-coding scan

`resolve-research` promoted most of this topic into [opinions/security.md](../opinions/security.md) on 2026-12-21: the lockfile and `--locked`, a seven-day dependency cooldown in [templates/.cargo/config.toml](../templates/.cargo/config.toml), fewer dependencies and `cargo-vet`, trusted publishing, the toolchain, the restriction lints for crates that parse untrusted input, and secrets. The advisory check, `deny.toml`, and the workspace `unsafe_code` level left this topic on 2026-12-21 as house opinions for `simon-mckenna`, the maintainer's decision in awesome-humans/rust#188, and the opinions keep what the roster sources say on them. One part is blocked, and it says what it's waiting for. The findings below are from the 2026-11-29 scan, and weren't checked again except where a date says so.

## The secure-coding scan

**Waiting for:** a roster scan, with `research-topic` or `stage-research`. A worker covering the secure-coding sources stopped on a rate limit, and the editor read only ANSSI and `corrode`'s hardening post in full. Not scanned across the roster:

- Fuzzing, with `cargo-fuzz`. ANSSI's fuzzing chapter is a commented-out TODO.
- TLS and cryptography crate choice.
- Deserialization limits.
- An erasure crate. ANSSI's LANG-DROP-SEC names neither `zeroize` (1.9.1, 2026-10-06) nor `secrecy` (0.10.3, 2024-10-09), and the scan found no roster source that recommends either.

## Dropped at promotion

Recorded so a later topic doesn't stage them again:

- **`cargo-outdated`,** which ANSSI's LIBS-OUTDATED makes a MUST. Renovate, which [opinions/ci.md](../opinions/ci.md#lockfile-and-dependency-updates) chooses, opens the update instead of reporting it.
- **`cargo-geiger`.** It gates nothing, and [research/unsafe.md](unsafe.md#dropped-at-promotion) leaves it out too.
- **ANSSI's warning that rustup "does not yet validate signatures of downloads"** wasn't checked against current rustup.
- **`panic = "abort"`.** [opinions/error-handling.md](../opinions/error-handling.md) owns the panic strategy.
- **Splitting `cargo-vet` by project.** The opinion gives it one line, for a project that must track its dependency review. A default for every project rested on the editor's judgement.
- **Watch-list `ms-rust-guidelines`** agreed with ANSSI and `corrode` on `cargo-audit` and on avoiding `unsafe`. Watch-list `effective-rust` wasn't checked. StepSecurity, Wiz, and The Hacker News covered `arrayref`, disagree on whose account was compromised, and aren't `vet-source` candidates, because they're vendor incident write-ups.
