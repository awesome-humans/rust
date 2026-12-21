---
targets: [rust-1.100, edition-2024]
last-reviewed: 2026-12-21
sources:
  [
    burntsushi,
    corrode,
    house:simon-mckenna,
    matklad,
    nnethercote,
    rust-blog,
    rust-docs,
  ]
---

# Project structure

Structure every multi-crate repository as one Cargo workspace whose root is a virtual manifest, and declare every shared setting once at the root. The files in `templates/` implement these opinions. Start a new file from its template, instead of writing your own: copy it, remove its header, and trim it.

## Opinions

### Workspace layout

**Make the root a virtual manifest, and keep every crate one level deep under `crates/`,** as [templates/Cargo.toml](../templates/Cargo.toml) does. The Cargo Book says to "keep all member packages in a flat directory (commonly `crates/`) and use a glob pattern for the `members` field", which "minimizes churn in maintaining the `members` list". A package at the root "pollutes the root with `src/`" ([The Cargo Book: Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-members-and-exclude-fields), [Alex Kladov: Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html)).

- **List the members with `members = ["crates/*"]`.** Cargo can't load the workspace while a glob in `members` matches nothing: it fails with "failed to load manifest for workspace member". So list a glob only once its directory holds a crate, and leave `"crates/*"` out of a workspace whose crates all sit under `libs/`. Create the first crate with `cargo new crates/<name>`, which works in an empty workspace.
  <!-- Verified: `cargo metadata` fails and `cargo new --lib crates/foo` succeeds in a workspace with no crates/ directory, and `cargo metadata` fails with `members = ["crates/*", "libs/*"]` and a crate under libs/ only, on Cargo 1.100.0 (2026-12-05) -->
- **Name each directory after its crate,** and keep a common prefix in the name: `crates/acme-parser` holds the crate `acme-parser`.
- **Keep the layout flat.** Cargo's crate namespace is flat, so a hierarchy of folders adds a second structure to keep in step with it. Moving or splitting a crate needs no new folder.
- **Keep `src/lib.rs` in a single-file crate.** The crate "might get expanded later".
- **Put crates you publish under a separate top-level `libs/`,** and add `"libs/*"` to `members`. The directory shows which crates make a SemVer promise. Never make a `libs/` crate depend on a `crates/` one. Without the glob entry, Cargo refuses to build a `libs/` crate: "current package believes it's in a workspace when it's not".
  <!-- Verified: the error, for a package under libs/ that `members` doesn't list, on Cargo 1.100.0 (2026-12-05) -->
- **Tests:** keep unit tests in the source file they test, put a crate's integration tests in `crates/<crate>/tests/it/`, and give a test-support crate its own directory under `crates/`, with `publish = false`. Each file directly under `tests/` links as its own binary, so one `tests/it/main.rs` with a module per area builds faster ([The Rust Programming Language: Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html), [Alex Kladov: Delete Cargo Integration Tests](https://matklad.github.io/2021/02/27/delete-cargo-integration-tests.html)). For the rest, see [testing.md: Test layout](testing.md#test-layout).
- **Use a single package below about 10 thousand lines.** The flat layout suits projects "in between ten thousand and one million lines of code".

([Alex Kladov: Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html))

A virtual manifest has no package, so three kinds of setting live only at the root:

- **`resolver = "3"`,** which [rust.md: Edition 2024](rust.md#edition-2024) covers.
- **`[profile.*]`, `[patch]`, and `[replace]`.** Cargo ignores them in a member's manifest ([The Cargo Book: Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [The Rust Performance Book: Build Configuration](https://nnethercote.github.io/perf-book/build-configuration.html)).
- **One `Cargo.lock` and one `target/`,** which every member shares.

**Keep the crate graph wide, not a chain:** a shared vocabulary crate, independent feature crates, and one leaf that ties them together. Cargo then compiles the feature crates in parallel ([Alex Kladov: Fast Rust Builds](https://matklad.github.io/2021/09/04/fast-rust-builds.html)).

- **Split a crate that `cargo build --timings` shows holding up the build** ([The Rust Performance Book: Compile Times](https://nnethercote.github.io/perf-book/compile-times.html)). Only the crates that changed recompile ([Matthias Endler: Tips For Faster Rust Compile Times](https://corrode.dev/blog/tips-for-faster-rust-compile-times/)).
- **Keep `serde` derives and other heavy procedural macros in leaf crates,** or behind an optional feature in a shared crate. Both posts above give this rule.
- **Leave the linker at its default on `x86_64-unknown-linux-gnu`.** The default has been `lld` since 1.90, which links faster than the BFD linker, "particularly for large binaries, binaries with a lot of debug information, and for incremental rebuilds" ([Rust Blog: Announcing Rust 1.90.0](https://blog.rust-lang.org/2025/09/18/Rust-1.90.0/)).

**Add an `ARCHITECTURE.md` beside the README once a project passes about 10 thousand lines.** Give a bird's-eye view, then a code map that answers "where's the thing that does X?", then the invariants and boundaries ([Alex Kladov: ARCHITECTURE.md](https://matklad.github.io/2021/02/06/ARCHITECTURE.md.html)).

### Shared manifest tables

**Declare every setting that two members share once at the root, and inherit it.** Workspace inheritance is stable since Rust 1.64, and `[workspace.lints]` since 1.74 ([Rust Blog: Announcing Rust 1.64.0](https://blog.rust-lang.org/2022/09/22/Rust-1.64.0/), [Announcing Rust 1.74.0](https://blog.rust-lang.org/2023/11/16/Rust-1.74.0/)).

**Create each member with `cargo new` inside the workspace.** It adds the crate to `members` unless a glob already matches it, writes `<key>.workspace = true` for each key in `[workspace.package]`, and writes `[lints] workspace = true` ([The Cargo Book: Changelog, Cargo 1.75](https://doc.rust-lang.org/cargo/CHANGELOG.html#cargo-175-2023-12-28)). A member written by hand, or copied from another repository, gets none of the three.

<!-- Verified: `cargo new --lib crates/foo` wrote `edition.workspace`, `rust-version.workspace`, `publish.workspace`, and `[lints] workspace = true`, and `cargo new --bin xtask` appended "xtask" to `members`, on Cargo 1.100.0 (2026-12-05) -->

#### `[workspace.package]`

**Put `edition`, `rust-version`, `license`, `repository`, and `publish` in `[workspace.package]`, and inherit each with `<key>.workspace = true`** ([The Cargo Book: Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-package-table)).

- **Leave `name`, `description`, and `version` to the member,** because they differ for each crate.
- **Set `publish = false` at the root, and in a crate under `libs/` only, replace `publish.workspace = true` with `publish = true`.** Cargo then refuses to publish every other crate: "`package.publish` must be set to `true` or a non-empty list" ([The Cargo Book: The manifest format](https://doc.rust-lang.org/cargo/reference/manifest.html#the-publish-field)).
- **Give a crate you don't publish `version = "0.0.0"`,** so its manifest says so too ([Alex Kladov: Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html)).

#### `[workspace.dependencies]`

**Declare each external dependency's version once, in `[workspace.dependencies]`, and inherit it in each member with `workspace = true`.** A member can add only `optional`, `features`, and `default-features` beside it, and its `features` add to the workspace entry's ([The Cargo Book: Inheriting a dependency from a workspace](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#inheriting-a-dependency-from-a-workspace)).

- **Declare only the version, with no features,** and let each member ask for the features it uses. Feature unification builds the union of every member's features into one copy, so a feature in the workspace entry turns on everywhere ([The Cargo Book: Feature unification](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification)).
- **Turn default features off in the member that needs them off.** In an edition 2024 member, since Cargo 1.99, `default-features = false` overrides the workspace entry. In an earlier edition, Cargo ignores it unless the workspace entry sets it too. Cargo 1.85 to 1.98 can't load a workspace that holds the override: "`default-features = false` cannot override workspace's `default-features`". So where a crate under `libs/` sets a `rust-version` below 1.99, set `default-features = false` in the workspace entry instead, and add `default-features = true` in each member that wants the defaults. Either way, the setting holds only for a member built alone. `cargo build --workspace` unifies features, so one member that keeps the defaults turns them on for every member. Build a member that can't take them, such as a `no_std` crate, with `cargo build -p <name>` ([Rust Edition Guide: Cargo: Override inherited default-features](https://doc.rust-lang.org/edition-guide/rust-2024/cargo-inherited-default-features.html)). That build still unifies the dependency's features across every crate the member depends on. So turn the dependency's defaults off in each of those crates that names it under `[dependencies]`. Leave a crate that the member uses only under `[build-dependencies]` as it is: resolver 2 and later build its copy with separate features ([The Cargo Book: Feature resolver version 2](https://doc.rust-lang.org/cargo/reference/features.html#feature-resolver-version-2)).
  <!-- Verified: a member with `foo = { workspace = true, default-features = false }` built `foo` without its default feature on edition 2024, and with it on edition 2021, on Cargo 1.100.0. The same edition 2024 workspace failed to load with the quoted error on Cargo 1.93.1 and 1.98.1. With `default-features = false` in the workspace entry and `default-features = true` in a second member, the workspace loaded on Cargo 1.93.1, 1.98.1, and 1.100.0, `cargo build -p` built `foo` without defaults for the first member and with them for the second, and `cargo build --workspace` built it with them (2026-12-05). When the first member also depended on the second, `cargo build -p` built `foo` with its defaults for the first member. When it reached the second only as a build dependency, Cargo built `foo` twice under resolver 3, without defaults for the first member, and once with them under resolver 1. All on Cargo 1.93.1 and 1.100.0 (2026-12-06) -->
- **Put path dependencies between members in `[workspace.dependencies]` too.** Members then name each other the way they name an external crate. Give a crate under `libs/` a `version` beside its `path`, as in `foo = { path = "libs/foo", version = "0.3" }`. Cargo refuses to publish a crate that depends on it otherwise: "all dependencies must have a version requirement specified when publishing" ([The Cargo Book: Specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#multiple-locations)).
  <!-- Verified: the error, from `cargo publish --dry-run` for a libs/ crate with a path-only dependency on another, on Cargo 1.99.1 (2026-12-05) -->

```toml
# Root Cargo.toml
[workspace.dependencies]
foo = { path = "crates/foo" }
serde = "1"

# crates/bar/Cargo.toml
[dependencies]
foo.workspace = true
serde = { workspace = true, features = ["derive"] }
```

This is a fragment: the root needs its `[workspace]` table, and the member its `[package]`.

#### `[workspace.lints]`

**Set every lint level in `[workspace.lints]`, and put `[lints] workspace = true` in every member.** Inheritance is opt-in, and "many people mistakenly think that `workspace.lints` is implicitly inherited when it is not". Cargo's [`missing_lints_inheritance`](https://doc.rust-lang.org/cargo/reference/lints.html#missing_lints_inheritance) lint reports a member that forgets, and [rust.md: Lints](rust.md#lints) covers it with the rest of Cargo's own lints ([The Cargo Book: Lints](https://doc.rust-lang.org/cargo/reference/lints.html#missing_lints_inheritance)).

- **Silence one lint where it fires, not in the member's manifest.** A member can't override an inherited lint. Cargo rejects `[lints] workspace = true` beside a `[lints.clippy]` table: "cannot override `workspace.lints` in `lints`". Use `#[expect(…, reason = "…")]`, as [rust.md: Lints](rust.md#lints) says.
  <!-- Verified: the error, on Cargo 1.100.0 (2026-12-05) -->
- **Warn on `missing_docs` and `unreachable_pub` in a published library's `lib.rs`, not here.** Both fire on every binary crate, as [api-design.md: Documentation and lints](api-design.md#documentation-and-lints) says.
- **Warn on the restriction lints in the root of a crate that parses untrusted input or runs privileged, not here.** They're noisy in other crates, as [security.md: Untrusted input](security.md#untrusted-input) says.
- **Give a lint group `priority = -1` when you turn on the group and then change one of its lints,** as in `pedantic = { level = "warn", priority = -1 }`. Cargo applies a lower priority first, so the single lint's level wins ([The Cargo Book: The `[lints]` section](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section)).
- **Write `[workspace.lints]`, never `[lints]`, in the virtual manifest.** `[lints]` there is an error since Cargo 1.76 ([The Cargo Book: Changelog, Cargo 1.76](https://doc.rust-lang.org/cargo/CHANGELOG.html#cargo-176-2024-02-08)).

/// house | simon-mckenna

**House:** Make one exception, for the crate that needs `unsafe`. The workspace forbids `unsafe_code`, and nothing can lift a `forbid`, so that crate replaces `[lints] workspace = true` with a copy of every `[workspace.lints.*]` table, with `unsafe_code = "deny"`, as [unsafe.md: The module is the soundness boundary](unsafe.md#the-module-is-the-soundness-boundary) says. Change the copy in the same commit as the workspace's tables, so it doesn't fall behind.

///

For which lints to set, see [rust.md: Lints](rust.md#lints). This file covers only where they're declared.

### Toolchain and `rust-version`

**Commit a `rust-toolchain.toml` that pins the targeted minor release, with Clippy and rustfmt.** Copy [templates/rust-toolchain.toml](../templates/rust-toolchain.toml):

```toml
[toolchain]
channel = "1.100"
components = ["clippy", "rustfmt"]
profile = "minimal"
```

Only `cargo +<toolchain>`, `RUSTUP_TOOLCHAIN`, and a directory override outrank the file ([The rustup book: Overrides](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file)).

- **Pin a release, not `channel = "stable"`.** A new stable release adds warn-by-default lints, and CI denies warnings. `mismatched_lifetime_syntaxes` arrived in 1.89 and `dangling_pointers_from_locals` in 1.91 ([Rust Blog: Announcing Rust 1.89.0](https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/), [Announcing Rust 1.91.0](https://blog.rust-lang.org/2025/10/30/Rust-1.91.0/)). On a floating `stable`, a commit that passed yesterday fails on release day. `corrode` pins the compiler version in its build images too ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)).
- **Pin the minor release, `1.100`, not a patch such as `1.100.0`.** rustup resolves it to the newest point release, and a point release holds fixes only, as 1.99.1 did ([Rust Blog: Announcing Rust 1.99.1](https://blog.rust-lang.org/2026/10/15/Rust-1.99.1/)).
- **Move the pin on every stable release,** in the change that fixes what the new lints report. The pin controls when a release arrives. It isn't a reason to fall behind: `corrode` says to "stick to the stable release of Rust if at all possible" and to update regularly ([Matthias Endler: Long-term Rust Project Maintenance](https://corrode.dev/blog/long-term-rust-maintenance/)).

**Set `rust-version` in `[workspace.package]`, and inherit it in every member except a crate under `libs/`, which sets its own from the library policy below.** Cargo refuses to build a package on an older toolchain, `cargo add` picks the newest dependency version that supports it, and resolver 3 prefers dependency versions that do. Clippy reads it as its `msrv`, so it never suggests a newer API ([The Cargo Book: Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html), [Resolver: Rust version](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version), [Clippy Documentation: Lint configuration](https://doc.rust-lang.org/clippy/lint_configuration.html#msrv)).

The value depends on what the workspace ships:

| Workspace ships           | `rust-version`                                      | Why                                                                            |
| ------------------------- | --------------------------------------------------- | ------------------------------------------------------------------------------ |
| An application or service | The pinned toolchain's minor release, as `"1.100"`  | Nobody else compiles it, so the toolchain file and `rust-version` say the same |
| A published library       | The oldest release the written support policy keeps | Users compile it on their own toolchain, so the value is a promise to them     |

**For a published library, support every stable release from the last 12 months, raise `rust-version` only in a minor release, and say so in the README.** The Cargo Book says to "choose a policy for what Rust versions to support and when that is changed", treats raising `rust-version` as "a minor incompatibility", and gives a calendar window as one example policy. Jiff writes that policy down: it "will never use a Rust version that requires a Rust compiler released in the previous 1 year" ([The Cargo Book: Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html#support-expectations), [Jiff: README](https://github.com/BurntSushi/jiff#minimum-rust-version-policy)).

A library's `rust-version` below this repository's `targets:` isn't a downgrade. `targets:` names the toolchain the opinions are written for, and the library develops on it while it keeps the promise to its users.

### `xtask`

**Write the project's automation in Rust, as a binary crate named `xtask` in the workspace, and alias it in `.cargo/config.toml`.** Copy [templates/.cargo/config.toml](../templates/.cargo/config.toml):

```toml
[alias]
xtask = "run --package xtask --"
```

`cargo xtask <task>` then works from any directory in the workspace and needs only Cargo and rustc, so it runs the same on every platform. "To avoid both the bloat and proliferation of ad-hoc workflows, write all automation in Rust in a dedicated crate" ([matklad/cargo-xtask: README](https://github.com/matklad/cargo-xtask), [Alex Kladov: Large Rust Workspaces](https://matklad.github.io/2021/08/22/large-rust-workspaces.html)).

- **Put the crate at the root, in `xtask/`, and add `"xtask"` to `members`.** It's the one crate outside `crates/`, because it builds the product and isn't part of it. `cargo new --bin xtask` does both. As a member, it shares the lockfile and the workspace's dependencies.
- **Keep its compile time low.** Every task waits for it to build.
- **Run Cargo through the `CARGO` environment variable,** so a nested build uses the same toolchain.
- **Keep one documented command for each of build and test,** with any glue code in Rust, not in shell or Python ([Alex Kladov: Basic Things](https://matklad.github.io/2024/03/22/basic-things.html)).

A task runner in front of `cargo xtask`, such as `just` or `cargo-make`, adds a second tool to install and a second language to maintain.

### `Cargo.lock`

**Commit `Cargo.lock` in every workspace, libraries included.** `cargo new` no longer ignores the lockfile for a library, because a lockfile makes `git bisect` and CI deterministic ([Rust Blog: Change in Guidance on Committing Lockfiles](https://blog.rust-lang.org/2023/08/29/committing-lockfiles/)). The lockfile "does not affect the consumers of your package", so a library also tests against its latest dependencies ([The Cargo Book: FAQ](https://doc.rust-lang.org/cargo/faq.html#why-have-cargolock-in-version-control)). For how CI tests them, see [ci.md: Lockfile and dependency updates](ci.md#lockfile-and-dependency-updates).

## Coming next

These are unstable on nightly as of 2026-12-18, so don't use them yet:

- Per-package feature unification (`-Zfeature-unification`, [rust-lang/cargo#14774](https://github.com/rust-lang/cargo/issues/14774)), which would replace a workspace-hack crate.
- Public and private dependencies (`-Zpublic-dependency`, [rust-lang/rust#44663](https://github.com/rust-lang/rust/issues/44663)).
- Path bases (`-Zpath-bases`, [rust-lang/cargo#14355](https://github.com/rust-lang/cargo/issues/14355)).
- Single-file packages (`-Zscript`, [rust-lang/cargo#12207](https://github.com/rust-lang/cargo/issues/12207)), which could replace a small `xtask` subcommand.
- The parallel compiler frontend, which has been on by default on nightly since nightly-2026-11-14, with two threads. It doesn't replace a wide crate graph. With eight threads it made `cargo check` of some single crates almost three times faster, but the whole `cargo` crate graph only about 15% faster. Across a crate graph, "the CPU cores are already saturated with parallel crate compilation and LLVM" ([Rust Blog: Enabling the parallel frontend on nightly](https://blog.rust-lang.org/2026/11/16/enabling-parallel-frontend-on-nightly/)).

## Sources

- **`rust-docs`:** the Cargo Book on workspaces, inheritance, lints, `rust-version`, and the lockfile, the Book on unit tests, and Clippy's `msrv`.
- **`rust-blog`:** the release announcements for 1.64, 1.74, 1.89, 1.90, 1.91, and 1.99.1, the lockfile guidance, and the parallel frontend on nightly.
- **`matklad`:** the flat `crates/` layout, `libs/`, the crate graph, `ARCHITECTURE.md`, one integration-test binary, and `xtask`.
- **`corrode`:** pinning the compiler, staying current, and compile-time structure.
- **`nnethercote`:** root-only profiles and `cargo build --timings`.
- **`burntsushi`:** Jiff's written `rust-version` policy.
