---
targets: [rust-1.100, edition-2024]
last-reviewed: 2026-12-21
sources:
  [
    anssi-rust,
    corrode,
    house:simon-mckenna,
    rust-blog,
    rust-docs,
    tweede-golf,
    william-woodruff,
  ]
---

# Security

Commit `Cargo.lock` and build with `--locked`, hold back every new release for seven days with Cargo's `global-min-publish-age`, check the lockfile with `cargo audit` and `cargo deny check` in CI, keep the dependency graph small, forbid `unsafe` in every crate that doesn't need it, and publish with trusted publishing. In a crate that parses untrusted input or runs privileged, turn on the restriction lints that make overflow, indexing, and panics explicit, and in every crate keep secrets out of `Debug`, logs, and panic messages.

**This opinion doesn't settle `deny.toml`'s values beyond the defaults yet.** No roster source gives them, as [Dependency advisories](#dependency-advisories) says.

/// house | simon-mckenna

**House:** Configure `cargo deny check` from [templates/deny.toml](../templates/deny.toml), as [Dependency advisories](#dependency-advisories) says.

///

An unchecked graph isn't safe either. Since 2026-02-13, the RustSec database has been the one channel that reports every crate that crates.io removes for malware: "We will always publish a RustSec advisory when a crate is removed for containing malware", and a blog post follows only when the crate saw real use ([Rust Blog: An update to the malicious crate notification policy](https://blog.rust-lang.org/2026/02/13/crates.io-malicious-crate-update)). **Review by 2027-06-21.**

## Opinions

### Lockfile and `--locked`

**Commit `Cargo.lock`, pass `--locked` in CI, and install tools with `cargo install --locked`.** `anssi-rust` makes the lockfile a rule: "`Cargo.lock` files MUST be tracked by a version control system", because it records a checksum for each registry dependency and the build fails if one changes ([ANSSI: Secure Rust Guidelines: DENV-CARGO-LOCK](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-LOCK)). `corrode` builds with `--locked` for the same reason ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)). The lockfile doesn't reach `cargo install`, which "will select the latest dependencies unless `--locked` is passed in" ([The Cargo Book: FAQ](https://doc.rust-lang.org/cargo/faq.html#why-have-cargolock-in-version-control)).

[project-structure.md: `Cargo.lock`](project-structure.md#cargolock) already commits the lockfile, and [ci.md: Lockfile and dependency updates](ci.md#lockfile-and-dependency-updates) already requires `--locked` and Renovate's update pull requests. This section adds the security reason, and doesn't repeat them.

A git dependency is pinned to a commit instead of a checksum, and a path dependency isn't pinned at all.

The lockfile protected most users in the one compromise of a popular crate so far. On 2026-08-20, a stolen maintainer account published `arrayref` 0.3.10, `internment` 0.8.7, and `append-only-vec` 0.1.9, each with a new dependency on `proc-macro1`, whose build script downloaded a payload ([Rust Blog: Supply chain attack on arrayref](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref)). `arrayref` 0.3.10 was downloaded 2,285 times, "less than 10% of arrayref download traffic across all versions, as most users had older versions of arrayref in their lockfiles" ([RUSTSEC-2026-0260](https://rustsec.org/advisories/RUSTSEC-2026-0260)).

### Dependency cooldown

**Set `global-min-publish-age = "7 days"` under `[registry]` in `.cargo/config.toml`,** as [templates/.cargo/config.toml](../templates/.cargo/config.toml) does:

```toml
[registry]
global-min-publish-age = "7 days"
```

Cargo then "skips any version published more recently than that" when it selects versions, and `cargo update` lists each version it held back. Rust 1.100.0 stabilised the setting, because "Malicious versions of packages are often caught within hours or days after being published" ([Rust Blog: Announcing Rust 1.100.0](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/#cargo-min-publish-age-a-k-a-dependency-cooldowns)). On Cargo 1.100.0, the setting locked "to highest Rust 1.100.0 compatible versions as of 7 days ago" (editor's probe, 2026-12-21).

`william-woodruff` calls cooldowns "a free, easy, and incredibly effective way to mitigate the large majority of open source supply chain attacks", and gives the length. Of ten recent attacks, "8/10 attacks had windows of opportunity of less than a week. Setting a cooldown of 7 days would have prevented the vast majority of these attacks from reaching end users" ([William Woodruff: We should all be using dependency cooldowns](https://blog.yossarian.net/2025/11/21/We-should-all-be-using-dependency-cooldowns)). The `arrayref` versions were online for 86 to 107 minutes ([Rust Blog: Supply chain attack on arrayref](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref)). A cooldown of 14 days would add only xz-utils to the attacks it stops, and doubles the wait for every fix.

**Take a security fix inside the window with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update <crate>@<old-version> --precise <new-version>`, then check the `Cargo.lock` diff for anything else the update pulled in.** The override lifts the cooldown for the whole resolve, not just the named crate. A dependency that the fixed version newly adds is resolved at its newest release, even one inside the window. With `cc = "1"` added beside a `--precise` update of another crate, the override locked `cc` 1.15.0, published three days before, where the same update without it locked 1.14.0. Cargo marks each such version in its output with "minimum age 7 days" (editor's probe on Cargo 1.100.0, 2026-12-21). The Rust Blog shows the override, "When a new version is needed right away", and Cargo keeps the newer version in `Cargo.lock` from then on ([Rust Blog: Announcing Rust 1.100.0](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/#cargo-min-publish-age-a-k-a-dependency-cooldowns)). `william-woodruff` agrees that a fix shouldn't wait: "Cooldowns are a policy, and all policies have escape hatches". He also argues that "bypasses should probably be minimal by default", because an attacker can publish a malicious release right after a real fix ([William Woodruff: Dependency cooldowns, redux](https://blog.yossarian.net/2025/12/13/cooldowns-redux)). So name the one version that fixes the advisory, and treat any other young version in the diff as unreviewed.

**Pin each other young version back to an older release,** without the override, with `cargo update <dep>@<young-version> --precise <older-version>`. In the probe above, `cargo update cc@1.15.0 --precise 1.14.0` downgraded `cc` to 1.14.0, and `cargo check --locked` then passed (Cargo 1.100.0, 2026-12-21). Pick the newest release older than the window.

**When no older release meets the requirement, review the young version before anything builds it, or hold the fix until the version leaves the window.** That happens when the fixed version needs a crate that's only days old, as `proc-macro1` was, or a requirement such as `cc = "1.15"` that only a young release meets. Then the pin-back fails: with `cc = "1.15"`, `cargo update cc@1.15.0 --precise 1.14.0` stopped with "failed to select a version for the requirement `cc = \"^1.15\"`" (editor's probe on Cargo 1.100.0, 2026-12-21). `cargo update` only resolves, but its build script and proc macros run at the first `cargo build`, `cargo check`, or `cargo test`, and in CI as soon as you push the branch. An editor running rust-analyzer runs them as soon as it opens the workspace, because [`cargo.buildScripts.enable`](https://rust-analyzer.github.io/book/configuration.html#cargo.buildScripts.enable) and [`procMacro.enable`](https://rust-analyzer.github.io/book/configuration.html#procMacro.enable) both default to `true` ([rust-analyzer: Configuration](https://rust-analyzer.github.io/book/configuration.html)). So read its source, starting with those, before you open the project in an editor, build the change locally, or push it. `william-woodruff` says such cases show why cooldowns and their bypasses "struggle to be universal without human oversight" ([William Woodruff: Dependency cooldowns, redux](https://blog.yossarian.net/2025/12/13/cooldowns-redux)), and the Rust Blog says to "keep reviewing dependency updates as you otherwise would". If no one can review it, take the fix once the young version is older than the window.

In both commands, write `<crate>@<version>`, not a bare `<crate>`, which is ambiguous when the graph holds the crate at two versions (editor's probe on Cargo 1.100.1, 2026-12-18).

The window has three gaps, which the [Rust 1.100.0 announcement](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/#cargo-min-publish-age-a-k-a-dependency-cooldowns) lists:

- **`cargo install` ignores it,** "for both the installed crate and its dependencies". Pin the version, as in `cargo install --locked foo@1.2.3`.
- **A version whose index entry has no `pubtime` field is never held back.**
- **It doesn't replace review:** cooldowns "are not a complete defense on their own", so review each update pull request as before.

### Dependency advisories

**Run `cargo audit` and `cargo deny check` in CI, so every pull request checks `Cargo.lock` against the RustSec Advisory Database.** `anssi-rust` names the first: "The `cargo-audit` tool MUST be used to check for known vulnerabilities in dependencies" ([ANSSI: Secure Rust Guidelines: LIBS-AUDIT](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-AUDIT)). `corrode` names both, "cargo-audit and cargo-deny", and says "It's recommended to run those as part of CI" ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)). `tweede-golf` recommends `cargo audit`, and adds that `cargo deny` "implements some of the checks we recommend as well" ([Tweede golf: Dealing with Dependencies in Rust](https://tweedegolf.nl/en/blog/104/dealing-with-dependencies-in-rust/)).

The two overlap on advisories. `cargo-audit` checks dependencies "for crates with security vulnerabilities reported to the RustSec Advisory Database" ([cargo-audit: README](https://docs.rs/crate/cargo-audit/0.22.2/source/README.md)), and `cargo-deny`'s advisories check fetches the same database by default ([cargo-deny: advisories configuration](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html)). `cargo deny check` also runs its bans, licences, and sources checks ([cargo-deny: README](https://github.com/EmbarkStudios/cargo-deny)), so it needs a `deny.toml`. Its `[licenses] allow` list is empty by default, so `cargo deny check licenses` fails until you choose the licences you accept. No roster source gives `deny.toml` values.

**Let a new advisory fail every pull request until the fix merges, and update the affected crate first.** That's what running the tools in CI does, because `cargo deny check` reports a vulnerability advisory as an error ([cargo-deny: advisories configuration](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html)). Take a fix younger than the cooldown with Cargo's override, as [Dependency cooldown](#dependency-cooldown) says. For an advisory with no fix, such as an unmaintained crate with no replacement, record its ID and a reason in both tools: `[advisories] ignore` in `deny.toml` ([cargo-deny: advisories configuration](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html)), and `cargo audit --ignore` or its `audit.toml` ([cargo-audit: README](https://docs.rs/crate/cargo-audit/0.22.2/source/README.md)).

/// house | simon-mckenna

**House:** Configure `cargo deny check` from [templates/deny.toml](../templates/deny.toml).

- **Make `deny.toml` stricter than the defaults on the supply chain.** Set `unsound` and `unmaintained` to `all`, so an advisory on a transitive crate counts, and `yanked`, `wildcards`, `unknown-registry`, and `unknown-git` to `deny`. Leave `multiple-versions` at `warn`, because denying duplicates blocks too many routine updates. The defaults fail an `unsound` or `unmaintained` advisory only on a direct dependency, and only warn on the rest ([cargo-deny: advisories](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html), [bans](https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html), [sources](https://embarkstudios.github.io/cargo-deny/checks/sources/cfg.html) configuration). The cost is an `allow-git` or `allow-registry` entry for each git dependency or other registry, and a fix or an `ignore` entry with a reason for each new advisory on a transitive crate.
- **Allow the licences that Cargo's own `deny.toml` allows, and skip unpublished workspace crates.** Set `[licenses] allow` to `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `CC0-1.0`, `ISC`, `MIT`, `MIT-0`, `MPL-2.0`, `Unicode-3.0`, and `Zlib`, the list in [rust-lang/cargo: deny.toml](https://github.com/rust-lang/cargo/blob/master/deny.toml). Set `[licenses.private] ignore = true`, which skips workspace crates that aren't published ([cargo-deny: licenses configuration](https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html)), so the templates' crates, with `publish = false` and no `license`, pass. A licence not in the list fails the check, so the cost is an `allow` entry, or a per-crate `exceptions` entry, for each dependency that brings another.

///

### Fewer dependencies

**Before you add a dependency, assess its transitive graph, not just the crate, and treat each build script and proc macro in it as code that runs on every developer machine and CI runner.** `tweede-golf` cut `sudo-rs` from about 135 transitive dependencies to three, because "each additional dependency is another team to trust and another codebase to validate", and replaced `clap` with its own argument parsing ([Tweede golf: Sudo-rs dependencies: when less is better](https://tweedegolf.nl/en/blog/119/sudo-rs-depencencies-when-less-is-better)). That's a `setuid` program, the extreme case. Everywhere, prefer `std` where a release made a crate unnecessary, as [rust.md: Features that replace an older idiom](rust.md#features-that-replace-an-older-idiom) lists. The `arrayref` payload ran from a build script, at build time, with the developer's privileges.

**Where a project must track the review of each direct dependency, record it with `cargo-vet`.** `anssi-rust` requires it for the software it covers: "Each direct third-party dependency MUST be properly validated, and each validation MUST be tracked", and recommends the same for transitive ones ([ANSSI: Secure Rust Guidelines: LIBS-VETTING-DIRECT](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-VETTING-DIRECT), [LIBS-VETTING-TRANSITIVE](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-VETTING-TRANSITIVE)). It names no tool. `cargo-vet` records the audits, imports other organisations' audits, and starts a project with an exemptions list "ratcheted down over time" ([cargo-vet book](https://mozilla.github.io/cargo-vet/)). `tweede-golf` recommends it for a sense of "how many eyeballs have looked at" a dependency ([Tweede golf: Dealing with Dependencies in Rust](https://tweedegolf.nl/en/blog/104/dealing-with-dependencies-in-rust/)). The latest release is 0.10.5, from 2026-12-11, and the RustSec Advisory Database has no advisory against the `cargo-vet` crate (checked 2026-12-20).

### Publishing

**Publish a crate from GitHub Actions or GitLab.com CI with crates.io's trusted publishing, and once the workflow publishes, turn on the crate setting that requires it.** Trusted publishing "eliminates the need for GitHub Actions secrets when publishing crates": the workflow, with `id-token: write`, exchanges an OIDC token for a short-lived publish token through `rust-lang/crates-io-auth-action`. How to reference that action, by tag or by commit, waits with the rest of workflow security in [research/ci.md: Workflow hardening](../research/ci.md#workflow-hardening), as [ci.md](ci.md) says. The first release still needs a manual publish ([Rust Blog: crates.io development update](https://blog.rust-lang.org/2025/07/11/crates-io-development-update-2025-07), 2025-07-11). GitLab CI/CD followed, "currently only" on GitLab.com, with a crate setting: "When enabled in the crate settings, traditional API token-based publishing is disabled", which "reduces the risk of unauthorized publishes from leaked API tokens" ([Rust Blog: crates.io development update](https://blog.rust-lang.org/2026/01/21/crates-io-development-update/), 2026-01-21).

A long-lived token lets an attacker work on their own schedule. `william-woodruff`, who co-wrote the crates.io design, calls trusted publishing "such a useful (but not wholly sufficient) technique" for shortening that window ([William Woodruff: We should all be using dependency cooldowns](https://blog.yossarian.net/2025/11/21/We-should-all-be-using-dependency-cooldowns)). The `arrayref` post doesn't say whether the attacker used a token or the author's machine, so the incident can't show what trusted publishing would have prevented.

### Toolchain and build environment

**Stay on the latest stable toolchain, as [project-structure.md: Toolchain and `rust-version`](project-structure.md#toolchain-and-rust-version) says, and take each Cargo security release.** Cargo had three advisories in 2026: CVE-2026-33056, fixed in 1.94.1, and CVE-2026-5222 and CVE-2026-5223, both fixed in 1.96.0 ([Rust Blog: Security advisory for Cargo](https://blog.rust-lang.org/2026/03/21/cve-2026-33056), [Security Advisory for Cargo (CVE-2026-5222)](https://blog.rust-lang.org/2026/05/25/cve-2026-5222/), [Security Advisory for Cargo (CVE-2026-5223)](https://blog.rust-lang.org/2026/05/25/cve-2026-5223/)).

- **Leave `debug-assertions` and `overflow-checks` at their defaults in `[profile.dev]` and `[profile.test]`,** as `anssi-rust` requires ([ANSSI: Secure Rust Guidelines: DENV-CARGO-OPTS](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-OPTS)).
- **Never override `RUSTC`, `RUSTC_WRAPPER`, or `RUSTFLAGS`.** [ci.md: Warnings](ci.md#warnings) quotes `anssi-rust`'s rule, and denies warnings through `CARGO_BUILD_WARNINGS` instead.

### `unsafe` code

**Set [`unsafe_code`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-code) to `forbid` in `[workspace.lints.rust]`, and allow `unsafe` only in a crate that needs it for FFI, memory-mapped hardware, or a measured performance limit.** `anssi-rust` says `unsafe` blocks "SHOULD be avoided", gives those three cases, and outside them says that "`#![forbid(unsafe_code)]` must appear in the crate root" ([ANSSI: Secure Rust Guidelines: LANG-UNSAFE](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE)). [project-structure.md: `[workspace.lints]`](project-structure.md#workspacelints) sets every lint level in the workspace, which gives each member that inherits it the same level. A `forbid` "can not be overridden to be anything lower than an error" ([The rustc book: Lint Levels](https://doc.rust-lang.org/rustc/lints/levels.html)), as [templates/Cargo.toml](../templates/Cargo.toml) sets it.

**In the crate that needs `unsafe`, replace `[lints] workspace = true` with a copy of every `[workspace.lints.*]` table, change `unsafe_code` to `deny` in the copy, and put `#[expect(unsafe_code, reason = "…")]` on the module that holds the `unsafe`, with its justification as the reason.** Nothing lifts the inherited `forbid`. Under it, a module's `#[expect(unsafe_code, …)]` is error [E0453](https://doc.rust-lang.org/error_codes/E0453.html), and Cargo rejects a `[lints.rust]` table beside `[lints] workspace = true`. Under `deny`, `unsafe` anywhere else in the crate is still an error, and the `expect` reports itself once the module stops needing `unsafe`, as [rust.md: Lints](rust.md#lints) says of every suppression. The copy can fall behind the workspace's tables, so change both in the same commit.

```toml
# crates/<name>/Cargo.toml: the workspace's lint tables, copied, with this one key changed.
[lints.rust]
unsafe_code = "deny"
```

<!-- Verified: on Cargo 1.100.1 (2026-12-21), with a workspace `forbid`, the crate's `deny` and a module's `expect` pass `CARGO_BUILD_WARNINGS=deny cargo clippy --all-targets`. The same `expect` under the inherited `forbid` is E0453, an `unsafe` block outside the module fails, the `expect` warns once the module has no `unsafe`, and the crate's `[lints]` table keeps `missing_lints_inheritance` quiet -->

For how to write the `unsafe` module itself, see [unsafe.md](unsafe.md).

### Untrusted input

**In a crate that parses untrusted input or runs privileged, warn on the restriction lints below with an attribute in the crate root, and set the four test exemptions in the workspace root's `clippy.toml`.** `corrode` turns on [`indexing_slicing`](https://rust-lang.github.io/rust-clippy/stable/index.html#indexing_slicing) and [`arithmetic_side_effects`](https://rust-lang.github.io/rust-clippy/stable/index.html#arithmetic_side_effects) "to catch common panic sources". They "can be noisy in applications", and suit code where "panic freedom matters more than convenience" ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)). So they go in the crates that meet that bar, not in `[workspace.lints]`.

```rust
//! A crate that parses untrusted input.
#![warn(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::mem_forget,
    clippy::panic,
    clippy::unwrap_used
)]

/// Splits a big-endian length prefix from the rest of the input.
#[must_use]
pub fn split_len(input: &[u8]) -> Option<(u16, &[u8])> {
    let (head, rest) = input.split_first_chunk::<2>()?;
    Some((u16::from_be_bytes(*head), rest))
}
```

```toml
# clippy.toml
allow-expect-in-tests = true
allow-indexing-slicing-in-tests = true
allow-panic-in-tests = true
allow-unwrap-in-tests = true
```

Each lint enforces a rule that `anssi-rust` or `rust.md` already makes:

| Lint                                                                                                                                                                           | Group       | Enforces                                 | Rule                                                                                                                                                                           |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------- | ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `arithmetic_side_effects`                                                                                                                                                      | restriction | No plain `+`, `-`, `*` that can overflow | [LANG-ARITH](https://anssi-fr.github.io/rust-guide/integer.html#LANG-ARITH)                                                                                                    |
| `indexing_slicing`                                                                                                                                                             | restriction | `get` over `[]`                          | [LANG-ARRINDEXING](https://anssi-fr.github.io/rust-guide/errors.html#LANG-ARRINDEXING)                                                                                         |
| [`unwrap_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#unwrap_used), [`expect_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#expect_used) | restriction | No `unwrap` or `expect`                  | [LANG-LIMIT-PANIC-SRC](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC-SRC)                                                                                 |
| [`panic`](https://rust-lang.github.io/rust-clippy/stable/index.html#panic)                                                                                                     | restriction | No `panic!`                              | [LANG-LIMIT-PANIC](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC)                                                                                         |
| [`cast_possible_truncation`](https://rust-lang.github.io/rust-clippy/stable/index.html#cast_possible_truncation)                                                               | pedantic    | `TryFrom` over a narrowing `as`          | [rust.md: Panics](rust.md#panics)                                                                                                                                              |
| [`mem_forget`](https://rust-lang.github.io/rust-clippy/stable/index.html#mem_forget)                                                                                           | restriction | No `mem::forget`                         | [MEM-FORGET](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET), [MEM-FORGET-LINT](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET-LINT) |

The release profile turns overflow checks off, and integer operators panic on overflow only "when compiled in debug mode" ([The Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html#overflow-checks), [The Rust Reference: Overflow](https://doc.rust-lang.org/reference/expressions/operator-expr.html#overflow)). So `anssi-rust` says "the usual operators MUST NOT be used directly" where an operation can overflow. Use the `checked_`, `overflowing_`, `wrapping_`, or `saturating_` methods instead.

- **The crate-root attribute is the exception that [project-structure.md: `[workspace.lints]`](project-structure.md#workspacelints) makes for these crates.** Cargo rejects a `[lints.clippy]` table beside `[lints] workspace = true`, and the attribute keeps the crate on the workspace's other lints. `anssi-rust` sets `mem_forget` the same way, with `#![deny(clippy::mem_forget)]`.
- **Silence one use with `#[expect(clippy::unwrap_used, reason = "…")]`** where the panic marks a caller's broken usage condition, as [rust.md: Lints](rust.md#lints) says for any suppression.
- **In these crates, use `assert!` only for a usage condition the caller broke,** as LANG-LIMIT-PANIC-SRC restricts it, and return an error for an internal invariant. No lint catches `assert!`. Elsewhere, [rust.md: Panics](rust.md#panics) keeps `assert!` for any invariant that guards production behaviour.
- **In these crates, don't leak with `Box::leak` either.** `anssi-rust` says "the code MUST NOT leak memory or resource in particular via `Box::leak`", because a leak can keep sensitive data in memory ([ANSSI: Secure Rust Guidelines: MEM-LEAK](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-LEAK)). Elsewhere, `std` documents it for "memory that is meant to leak", data that lives as long as the program ([`Box::leak`](https://doc.rust-lang.org/std/boxed/struct.Box.html#method.leak)). No Clippy lint reports `Box::leak`, so review for it.
- **Bound everything that input controls.** `corrode` says to "Set explicit limits on everything", and to bound recursion depth or rewrite it as a loop ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)). For channels and queues, see [async.md: Shared state and channels](async.md#shared-state-and-channels).

`arithmetic_side_effects` needs no test exemption. On Clippy 1.100.0, the example and a test with an `unwrap` and an index passed `CARGO_BUILD_WARNINGS=deny cargo clippy --all-targets`, beside `[lints] workspace = true`, and a `v[0] + a` in library code reported both lints (editor's probe, 2026-12-21). The `clippy.toml` keys are from [Clippy Documentation: Lint Configuration](https://doc.rust-lang.org/clippy/lint_configuration.html). [templates/clippy.toml](../templates/clippy.toml) sets all four.

The lints check only the crate's own code, not the bounds checks in its dependencies or `std`. `tweede-golf`'s Call Graph Analyzer finds those from MIR, and needs a pinned nightly, so it can't be the opinion ([Tweede golf: Finding panics in Rust code with Call Graph Analyzer](https://tweedegolf.nl/en/blog/242/finding-panics-with-call-graph-analyzer/)).

### Secrets

**Keep a secret out of `Debug`, logs, and panic messages, and don't rely on `Drop` alone to erase it:**

- **Write `Debug` by hand for a type that holds a secret,** as [rust.md: Panics](rust.md#panics) says.
- **Put no secret or raw user data in a panic message.** `corrode` says to "avoid putting secrets or raw user data into panic messages in the first place", and to sanitise in a panic hook ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)).
- **Erase it explicitly, not only in `Drop`.** `anssi-rust`: "Ensuring security operations at the end of some treatment (such as key erasure at the end of a cryptographic encryption) MUST NOT rely only on the `Drop` trait implementation", because a reference cycle, `mem::forget`, or an abort skips it ([ANSSI: Secure Rust Guidelines: LANG-DROP-SEC](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP-SEC)). No roster source recommends a crate for erasure yet.

For `panic = "abort"`, which skips `Drop` too, see [error-handling.md](error-handling.md).

## Sources

- **`anssi-rust`:** the lockfile, `cargo-audit`, dependency review, `forbid(unsafe_code)`, the build environment, overflow, panics, leaks, and erasure.
- **`rust-blog`:** the cooldown and its override, the `arrayref` attack, the malicious-crate policy, the Cargo advisories, and trusted publishing.
- **`william-woodruff`:** the cooldown's length, and a minimal override. Not cited alone on trusted publishing, which he helped design.
- **`corrode`:** `--locked`, the advisory tools in CI, the indexing and arithmetic lints and their scope, limits on input, and panic messages.
- **`tweede-golf`:** fewer dependencies, `cargo audit`, `cargo-vet`, and the limit of crate-local lints.
- **`rust-docs`:** the Cargo Book's FAQ and profiles, the rustc book on `forbid`, the Reference on overflow, `Box::leak`, and Clippy's lint configuration.
