---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-11-12
sources: [matklad, predrag, rust-blog, rust-docs]
---

# API design: held claims

**Partly promoted on 2026-12-18.** [opinions/api-design.md](../opinions/api-design.md) now holds the SemVer rules, Cargo features, `#[non_exhaustive]`, sealed traits, signatures, and documentation lints. The N-2 MSRV policy this topic proposed was dropped, because [project-structure.md](../opinions/project-structure.md#toolchain-and-rust-version) already sets a 12-month library policy. What's left here waits on a source:

- **Checking SemVer with `cargo-semver-checks` before `cargo publish`** waits for a second citable source, or an official Rust document, that recommends the tool.
- **Builder lite for a library's options struct** waits for a citable source that applies it to a library.
- **Implementing the common traits eagerly on public types** waits for a citable source. Only watch-list `api-guidelines` says it.

## Checking SemVer before publishing

**`cargo semver-checks` is the candidate check, pending a second citable source.** It compares the rustdoc JSON of the new version against the last published one, and fails on any violation it has a lint for. The latest release is 0.51.0, from 2026-10-03, with `rust-version` 1.93 (crates.io, checked 2026-11-12). The RustSec Advisory Database lists no advisory for the crate (checked 2026-11-12). That lookup covers the crate itself, not its dependencies.

The evidence that maintainers need a tool, not more care:

- **Violations are common.** Of 14,389 minor and patch releases of the 1,000 most-downloaded crates, 464 (3.22%) broke SemVer, and 172 crates (17.2%) did so at least once. That's a lower bound, from default features and the lints of 2023 ([Predrag Gruevski: Semver violations are common, better tooling is the answer](https://predr.ag/blog/semver-violations-are-common-better-tooling-is-the-answer/), 2023-09-07).
- **The Rust standard library broke this way.** Rust 1.94.1 removed new methods from `std::os::windows::fs::OpenOptionsExt`, because "the trait itself is not sealed and so cannot be extended with non-default methods" ([Rust Blog: Announcing Rust 1.94.1](https://blog.rust-lang.org/2026/03/26/1.94.1-release/), 2026-03-26). The opinion cites this for sealing, not for the tool.
- **The standard library now runs `cargo-semver-checks`** in its CI, with unstable items treated as non-public, "exactly as if they were `#[doc(hidden)]`" ([Predrag Gruevski: Protecting the Rust standard library from accidental breakage](https://predr.ag/blog/protecting-the-rust-stdlib-from-breakage/), 2026-08-15).

**Its limits:** It has 242 lints as of the end of 2025, but it doesn't type-check, so changing `x: i64` to `x: String` goes unreported. It also can't yet analyse items re-exported from another crate reliably, which is its largest source of false positives ([Predrag Gruevski: Exponential growth continued: cargo-semver-checks 2025 Year in Review](https://predr.ag/blog/cargo-semver-checks-2025-year-in-review/), 2026-01-11). A clean run is necessary, not sufficient, so the rules in the opinion still apply in review.

**The case for adopting it rests on `predrag` alone, which blocks the recommendation.** Predrag Gruevski wrote the tool, and the roster forbids citing him alone on adopting it. The Cargo Book's SemVer chapter names no tool. The 1.94.1 post shows the failure, but doesn't name a remedy. The only other endorsement is unvetted, below. A `vet-source` pass doesn't help, because the gap is a citable source that names the tool, not a new author. `harvest-sources` should watch for one, and for a Cargo Book or Rust Blog mention once the project goal is complete. Once it's recommended, `ci.md` owns the `cargo semver-checks` step.

## Builder lite for a library's options struct

A public options struct can't take both `#[non_exhaustive]` and `..Default::default()`, as the opinion says. The candidate answer is builder lite: `Options::default().with_retry(true)`, with `with_` methods on the `#[non_exhaustive]` struct itself. `matklad` calls it "an incremental, zero-cost evolution from the `new` method" ([Alex Kladov: Builder Lite](https://matklad.github.io/2022/05/29/builder-lite.html), 2022-05-29). His examples are application code, so applying it to a library is the editor's reading, and unsupported until a citable source says it. The call compiles across crates and passes Clippy (editor's probe on 1.99.1, 2026-11-12).

Mutating a default, `let mut options = Options::default(); options.retry = true;`, also compiles across crates when the fields are public (same probe). The owner ruled it out on 2026-11-12: no roster source recommends it, and it needs a statement for each field.

## Coming next, unvetted

`cargo-semver-checks` in `cargo publish` is an accepted 2026 Rust project goal, with no date. It waits on type-checking lints and cross-crate analysis. That rests on the unvetted Rust Project Goals page alone, below, so the opinion's "Coming next" leaves it out.

## Watch-list and unvetted material

None of it supported a claim.

- **Watch-list `api-guidelines`:** the checklist's C-COMMON-TRAITS item, to implement `Clone`, `PartialEq`, `Hash`, `Default`, and the rest eagerly on public types, has no citable source here ([Rust API Guidelines: Checklist](https://rust-lang.github.io/api-guidelines/checklist.html)).
- **Watch-list `ms-rust-guidelines`, `effective-rust`, and `jon-gjengset`:** not scanned. The worker assigned to them hit a usage limit before it reported, so this topic has no cross-check from them.
- **Unvetted, Rust Project Goals:** the page calls the tool "broadly adopted by the Rust community" and plans to merge it into `cargo publish` ([Rust Project Goals: Continue resolving cargo-semver-checks blockers for merging into cargo](https://goals.rust-lang.org/2026/cargo-semver-checks.html), accepted for 2026). goals.rust-lang.org isn't on the roster or among its named references, so it supports nothing here. `cargo-semver-checks`' own documentation is a reference, not an unvetted source.

## What this means for the repository

- **Resolve this file again** when a citable source recommends `cargo-semver-checks`, or applies builder lite to a library: add the claim to [opinions/api-design.md](../opinions/api-design.md), and delete the section here. Delete the file once no section is left.
- **Discard a section** that no source has backed by the time `audit-freshness` reports this file past tolerance.
