---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-10-19
sources: [anssi-rust, rust-docs]
---

# CI: workflow hardening, the job layout, the documentation check, updates that need a newer Rust, and advisories

`resolve-research` promoted most of this topic into [opinions/ci.md](../opinions/ci.md) on 2026-12-18: the pinned toolchain, `CARGO_BUILD_WARNINGS=deny`, `--locked` and dependency updates, the four checks, MSRV, caching, and the merge queue. Five parts are blocked, and each one says what it's waiting for. A workflow template waits on the first two: it has to pin its actions and lay out its jobs. The findings below are from the 2026-10-19 scan, and weren't checked again except where a date says so.

## Workflow hardening

**Waiting for:** a roster source that recommends SHA-pinned actions, a read-only `GITHUB_TOKEN`, and `persist-credentials: false`, or a house opinion. Two ways to unblock it:

1. **Cite a security source on GitHub Actions.** `vet-source` admitted William Woodruff, who leads `zizmor` and writes on Actions security, as `william-woodruff` on 2026-12-20, and [his notes in AWESOME-HUMANS.md](../AWESOME-HUMANS.md#william-woodruff-citable) give what a citation can rest on. Find a post of his that recommends these. GitHub's own documentation stays a reference for how the platform works, because it's a vendor's view of itself.
2. **Record it as a house opinion** for `house:simon-mckenna` with `weave-house-opinion`, since the repository already follows it. [HOUSE-OPINIONS.md](../HOUSE-OPINIONS.md) says to register the profile for `rust` on the site first.

The scan found these only in GitHub's documentation, in tools, and in other projects' CI, none of which can support a claim:

- **GitHub:** "Pin references to actions to a commit SHA in your workflow files", because an attacker "would need to generate a SHA-1 collision" to change what runs. Set the `GITHUB_TOKEN` to "read access only for repository contents", and avoid `pull_request_target` ([GitHub Docs: Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use), read 2026-10-19). Organisation and repository admins can require SHA pins since 2025-08-15 ([GitHub Changelog: Actions policy now supports blocking and SHA pinning actions](https://github.blog/changelog/2025-08-15-github-actions-policy-now-supports-blocking-and-sha-pinning-actions/)).
- **The incident:** `tj-actions/changed-files` had its tags repointed to a commit that printed CI secrets to logs around 2025-03-14 (CVE-2025-30066), and CISA links it to the `reviewdog/action-setup` compromise on 2025-03-11 (CVE-2025-30154) ([CISA: Supply Chain Compromise of Third-Party GitHub Action](https://www.cisa.gov/news-events/alerts/2025/03/18/supply-chain-compromise-third-party-github-action-cve-2025-30066)). A SHA pin wasn't affected.
- **Tools:** `zizmor` audits workflows for `unpinned-uses`, `excessive-permissions`, `artipacked` (credentials that `actions/checkout` persists), and `template-injection` ([zizmor: Audit Rules](https://docs.zizmor.sh/audits/), v1.31.1, 2026-10-15). Renovate's `helpers:pinGitHubActionDigests` preset pins and updates digests ([Renovate: Helper presets](https://docs.renovatebot.com/presets-helpers/)).
- **Practice:** `rust-lang/cargo` and `jonhoo/rust-ci-conf` pin every action by SHA with a version comment, and both set `permissions: contents: read`. The Cargo Book's own examples and `ripgrep` use tags. This repository's own workflows pin by SHA, as `PLAN.md` decided.
- **Watch-list `effective-rust`:** Item 32 says to "pin external scripts to versions or hashes" in public projects ([David Drysdale: Effective Rust, Item 32](https://www.lurklurk.org/effective-rust/ci.html)).

The CISA alert is a reference for what happened, and GitHub's documentation is a reference for how the platform works. Neither decides that a Rust project should pin.

### Coming next

GitHub put workflow dependency lockfiles in public preview on 2026-10-14, on the Free, Team, and Enterprise Cloud plans ([GitHub Changelog: GitHub Actions workflow lockfiles in public preview](https://github.blog/changelog/2026-10-14-github-actions-workflow-lockfiles-in-public-preview/)). The `gh actions-lock` extension writes `.github/workflows/actions.lock`, which pins every action, transitive ones included, and GitHub says that once a repository adopts it, "SHA pinning within workflow files is no longer necessary" ([GitHub Docs: Workflow dependency lockfiles](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles)). It's a preview and "subject to change", so it can't replace SHA pins yet. Recheck it when it reaches general availability. **Review by 2027-04-14.**

## The job layout

**Waiting for:** a roster source, or a house opinion, on whether the format check is a job of its own or a step, and what it runs before.

`rust-docs` gives each check a job of its own, without saying why: the Cargo Book has `build_and_test`, `msrv`, and `warnings` jobs, and the Clippy book a `clippy_check` job ([The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html), [Clippy Documentation: GitHub Actions](https://doc.rust-lang.org/clippy/continuous_integration/github_actions.html), both read 2026-11-18). Neither runs `cargo fmt`, and the rustfmt README shows only the command ([rustfmt: README](https://github.com/rust-lang/rustfmt#checking-style-on-a-ci-server)). The .NET repository settled the same question for `dotnet format` with a job of its own, beside the build job ([awesome-humans/dotnet: CI](https://github.com/awesome-humans/dotnet/blob/main/opinions/ci.md#pipeline-shape)). Its costs don't carry over unchecked: `dotnet format` restores and compiles, and whether `cargo fmt --check` needs anything beyond the toolchain is untested here.

This repository runs the format check in two places, and both need checking against the answer: `xtask.yml` runs it as the first check step of a single job, and `xtask/src/build_templates.rs` runs it last, after build, test, and Clippy.

## The documentation check

**Waiting for:** a roster source that says to build documentation in CI. `api-design.md` or `testing.md` might find one.

`CARGO_BUILD_WARNINGS=deny cargo doc --no-deps` fails on a broken intra-doc link with exit code 101, as the probe in [opinions/ci.md: Warnings](../opinions/ci.md#warnings) shows (Rust 1.100.0, 2026-12-18). Only watch-list sources say to run it:

- **Watch-list `effective-rust`:** Item 32 lists build, test, Clippy, `cargo doc`, `cargo-deny`, `cargo fmt --check`, an MSRV build, and a build without `Cargo.lock` for libraries ([David Drysdale: Effective Rust, Item 32](https://www.lurklurk.org/effective-rust/ci.html)).
- **Watch-list `ms-rust-guidelines`:** M-STATIC-VERIFICATION names Clippy, rustfmt, `cargo-audit`, `cargo-hack`, `cargo-udeps`, and Miri "as part of check-in gates" ([Microsoft: Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)). It doesn't say how to wire them into CI.
- **Unvetted `jonhoo/rust-ci-conf`** (Jon Gjengset, watch-list for his book, last commit 2026-08-02): five workflows, with Clippy on stable and beta, `cargo hack --feature-powerset check`, an MSRV job, `-Zminimal-versions` on nightly, a daily `cargo update` job on beta, and sanitizers, Miri, and `loom` in a nightly safety workflow. Its feature-powerset check has no citable source here, and belongs with `api-design.md`.

## A Renovate update that needs a newer Rust

**Waiting for:** a roster source that says what to do with a dependency update that the MSRV check fails.

[opinions/ci.md: Lockfile and dependency updates](../opinions/ci.md#lockfile-and-dependency-updates) shows that such an update can't merge until `rust-version` rises. The `ci` promotion drafted the rule below, and a review found that only references support it:

- **Close the pull request, and take the version when you next raise `rust-version`.** A closed pull request tells Renovate you don't want that version, and it opens a new one only for a later release ([Renovate: Pull Requests](https://docs.renovatebot.com/key-concepts/pull-requests/), checked 2026-12-18). That's a reference fact about Renovate, not a reason to close rather than leave the pull request open.
- **The Cargo Book doesn't decide it.** Its Rust version page says that when the support policy no longer needs a Rust version, "you can update `rust-version` immediately or when needed", and says nothing about deferring an update ([The Cargo Book: Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html#update-timeline), rust-lang/cargo `27b02cc`, read 2026-12-19).

## Dependency advisories

**Waiting for:** a roster source on the tool and on whether a new advisory fails a pull request, and a test of Renovate under the cooldown. [opinions/security.md: Dependency advisories](../opinions/security.md#dependency-advisories) gives what the roster sources say, and settles both as house opinions for `simon-mckenna` (awesome-humans/rust#188): `cargo deny check` alone, and a failure on a pull request only when it adds the affected crate. The sourced text still needs a roster source before `ci.md` names the job.

**Check dependencies against the RustSec advisory database on every pull request, without blocking on new advisories.** "The cargo-audit tool MUST be used to check for known vulnerabilities in dependencies" ([ANSSI: Secure Rust Guidelines: LIBS-AUDIT](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-AUDIT), checked 2026-12-18). The `cargo-deny-action` README runs advisories in their own matrix entry with `continue-on-error: ${{ matrix.checks == 'advisories' }}`, to "Prevent sudden announcement of a new advisory from failing ci" ([EmbarkStudios/cargo-deny-action: README](https://github.com/EmbarkStudios/cargo-deny-action), v2.1.5, checked 2026-12-18). An advisory published overnight then can't fail an unrelated pull request, but still shows. Not blocking is a choice that only the README supports, so it needs a roster source too.

### Lead: Renovate and the cooldown

How Renovate's update pull requests behave under Cargo's `global-min-publish-age` is untested. The promotion probed only `cargo update` (Cargo 1.100.0, 2026-12-21). Renovate's vulnerability alerts may propose a fix younger than the window, which Cargo would hold back without the override. Test it before this section settles the advisory job. Moved here from research/security.md on 2026-12-21.

### Lead: an advisory fix that needs a newer Rust

[A Renovate update that needs a newer Rust](#a-renovate-update-that-needs-a-newer-rust) drafts closing a Renovate pull request whose new version needs a newer Rust than `rust-version`, and leaves out an update that fixes a RustSec advisory. A review of the `ci` promotion drafted the rule below, and it waits with the rest of this section. [opinions/security.md](../opinions/security.md#dependency-cooldown) adds one step before it: a fix younger than the cooldown needs Cargo's override. Nothing here supports it beyond the citations it names.

- **Merge the update when the new version fixes an advisory that affects the old one, and a binary that you ship from the workspace depends on the crate.** Raise `rust-version` to the release the new version needs in the same pull request, and publish any library whose `rust-version` rises as a minor release. That shortens the support window that [opinions/project-structure.md](../opinions/project-structure.md#toolchain-and-rust-version) sets, but closing the pull request keeps the vulnerable version in the lockfile that the binary builds from. `anssi-rust` requires checking dependencies for known vulnerabilities ([ANSSI: Secure Rust Guidelines: LIBS-AUDIT](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-AUDIT)), and the Cargo Book treats raising `rust-version` as "a minor incompatibility" ([The Cargo Book: Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html#support-expectations), read 2026-12-18).
- **Keep closing it when no shipped binary depends on the crate,** as in a workspace that only publishes libraries. The lockfile "does not affect the consumers of your package", so merging changes only what your own tests build, and a consumer still resolves the vulnerable version through the requirement in `Cargo.toml` ([The Cargo Book: FAQ](https://doc.rust-lang.org/cargo/faq.html#why-have-cargolock-in-version-control)). An `xtask` binary, which [opinions/project-structure.md](../opinions/project-structure.md#xtask) puts in every workspace, and the tests don't count as shipped.
- **The shipped-binary test is open.** The draft said to run `cargo tree --invert <crate> --edges normal` and look for a shipped binary among the packages it lists. On Rust 1.100.0 on 2026-12-18, that lists the packages that depend on the crate. But `cargo tree` resolves for the host target and the default features unless told otherwise, so it misses a dependency that only another target or a non-default feature pulls in. `--target all` and `--all-features` might close the gap, and they're untested here.
