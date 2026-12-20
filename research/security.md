---
targets: [rust-1.100, edition-2024]
last-reviewed: 2026-11-29
sources: [anssi-rust, corrode, rust-docs, tweede-golf]
---

# Security: the advisory check, `deny.toml`, the workspace `unsafe_code` level, and the secure-coding scan

`resolve-research` promoted most of this topic into [opinions/security.md](../opinions/security.md) on 2026-12-21: the lockfile and `--locked`, a seven-day dependency cooldown in [templates/.cargo/config.toml](../templates/.cargo/config.toml), fewer dependencies and `cargo-vet`, trusted publishing, the toolchain, the restriction lints for crates that parse untrusted input, and secrets. Three parts are blocked, and each one says what it's waiting for. The findings below are from the 2026-11-29 scan, and weren't checked again except where a date says so.

## The dependency advisory check

**Waiting for:** the maintainer's decision, as a house opinion, or a roster source that prefers `cargo-deny` over `cargo-audit` and gives `deny.toml` values. Three questions, and one design has to serve this topic, [research/ci.md: Dependency advisories](ci.md#dependency-advisories), and a `templates/deny.toml`:

1. **The tool.** Every roster source that covers the subject names `cargo-audit`. `anssi-rust`: "The `cargo-audit` tool MUST be used to check for known vulnerabilities in dependencies" ([ANSSI: LIBS-AUDIT](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-AUDIT)), and it never mentions `cargo-deny`. `corrode` recommends `cargo-audit` and `cargo-deny`, "as part of CI" ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/), 2026-07-23). `tweede-golf` recommended `cargo audit` and `cargo vet`, then added that `cargo deny` "should really have been in the list of recommendations" ([Tweede golf: Dealing with Dependencies in Rust](https://tweedegolf.nl/en/blog/104/dealing-with-dependencies-in-rust/), 2023-10-30, with a later update). That `cargo-deny`'s `advisories` check can replace `cargo-audit` is the editor's reading of the cargo-deny book, a reference.
2. **Whether a new advisory fails a pull request.** `cargo deny check` fails on any vulnerability advisory. [research/ci.md](ci.md#dependency-advisories) runs the advisories check with `continue-on-error`, which only the `cargo-deny-action` README supports. A failing check blocks every pull request until the fix merges, and a fix younger than the cooldown in [opinions/security.md](../opinions/security.md#dependency-cooldown) needs Cargo's override first.
3. **The `deny.toml` values,** in the table below. No roster source gives one.

The options:

- **`cargo audit` alone,** as `anssi-rust` requires. No `deny.toml` is needed, and the bans, sources, and licences checks go unenforced.
- **Both tools,** as `corrode` recommends. `cargo deny check` still needs `deny.toml` values, starting with a licence allow list, which is empty by default.
- **`cargo deny check` alone,** on the editor's reading of the cargo-deny book. It needs a house opinion, and a project that must follow ANSSI's rules exactly still runs `cargo audit`.

Tool state, read from crates.io and GitHub on 2026-11-29, and checked again on 2026-12-20 against crates.io, RustSec, and the action's Dockerfile on GitHub (references):

| Tool              | Version | Released   | Use here                                                                                                                                                                                                            |
| ----------------- | ------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cargo-deny`      | 0.22.3  | 2026-12-03 | `EmbarkStudios/cargo-deny-action` v2.1.5 (2026-11-27) runs `cargo-deny` 0.22.2, the version it bundles ([cargo-deny-action: Dockerfile](https://github.com/EmbarkStudios/cargo-deny-action/blob/v2.1.5/Dockerfile)) |
| `cargo-audit`     | 0.23.0  | 2026-11-10 | `cargo audit bin` also audits a shipped binary                                                                                                                                                                      |
| `cargo-auditable` | 0.7.8   | 2026-11-25 | Embeds the dependency list in a binary, so `cargo audit bin` can check it after release                                                                                                                             |

The RustSec Advisory Database had no advisory against any of the three crates on 2026-12-20 ([RustSec Advisory Database](https://rustsec.org/)).

### `deny.toml` settings

Every setting here is the editor's reading of the cargo-deny book, a reference ([advisories](https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html), [bans](https://embarkstudios.github.io/cargo-deny/checks/bans/cfg.html), [sources](https://embarkstudios.github.io/cargo-deny/checks/sources/cfg.html), read 2026-10-19, the advisories, bans, and licences pages again 2026-11-12, and the advisories and bans pages again 2026-11-29, at 0.22.2). The defaults are lenient on the checks that matter for the supply chain:

| Key                           | Default     | Proposed | Why                                                                                                                              |
| ----------------------------- | ----------- | -------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `[advisories] unsound`        | `workspace` | `all`    | The default checks direct dependencies only, so an unsound advisory on a transitive crate passes                                 |
| `[advisories] unmaintained`   | `workspace` | `all`    | The default checks direct dependencies only since 0.22.0, and an unmaintained transitive crate gets no fix for the next advisory |
| `[advisories] yanked`         | `warn`      | `deny`   | A yanked version in the lockfile is a release its author withdrew                                                                |
| `[bans] wildcards`            | `warn`      | `deny`   | A `*` requirement accepts any future release, including a malicious one                                                          |
| `[bans] allow-wildcard-paths` | unset       | `true`   | With `wildcards = "deny"`, exempts path and git dependencies in private crates, and path and git dev-dependencies in any crate   |
| `[bans] multiple-versions`    | `warn`      | `warn`   | Duplicates cost build time and review effort, but denying them blocks too many routine updates                                   |
| `[sources] unknown-registry`  | `warn`      | `deny`   | Only crates.io, unless a registry is listed in `allow-registry`                                                                  |
| `[sources] unknown-git`       | `warn`      | `deny`   | A git dependency bypasses crates.io's checks. List each in `allow-git`                                                           |
| `[licenses] allow`            | none        | a list   | Licence policy, not security. It's here because `cargo deny check` runs it too, and the list needs a choice of its own           |

- **Set `unmaintained` even on an older `cargo-deny`.** Its default was `all` until 0.22.0 (2026-11-19) changed it "to default to `workspace` scope instead of `all`" ([cargo-deny: CHANGELOG](https://github.com/EmbarkStudios/cargo-deny/blob/main/CHANGELOG.md), a reference, read 2026-11-29).
- **Leave out `version = 2`** under `[advisories]` and `[licenses]`: the book says the field "is (at the time of this writing) no longer used".
- **Put an ignored advisory in `[advisories] ignore`** with its ID and a reason, the same discipline as `#[expect(…, reason = "…")]` in `rust.md`.
- **`[bans.build] allow-build-scripts`** can list the only crates allowed a build script. It would have failed the check on the `arrayref` update, because `proc-macro1` wasn't on it, but only where `cargo deny check` runs before the build, as in CI. The book states the limit: "the compile time crate linting supplied by cargo-deny does **NOT** protect you from actively malicious code." Its cost is a review each time a dependency adds a build script.

### Lead: Renovate and the cooldown

How Renovate's update pull requests behave under Cargo's `global-min-publish-age` is untested. The promotion probed only `cargo update` (Cargo 1.100.0, 2026-12-21). Renovate's vulnerability alerts may propose a fix younger than the window, which Cargo would hold back without the override. Test it before [research/ci.md](ci.md#dependency-advisories) settles the advisory job.

## The workspace `unsafe_code` level

**Waiting for:** the maintainer's decision, or a roster source that weighs the two levels. [research/unsafe.md: The workspace `unsafe_code` level](unsafe.md#the-workspace-unsafe_code-level) proposes the opposite, so one design has to serve `unsafe.md`, `security.md`, `project-structure.md`, and `templates/Cargo.toml`.

`anssi-rust`: "`unsafe` blocks SHOULD be avoided, or MUST be justified" by FFI, memory-mapped hardware, or a measured performance limit, and otherwise "`#![forbid(unsafe_code)]` must appear in the crate root" ([ANSSI: LANG-UNSAFE](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE)). Since Rust 1.74, `[workspace.lints]` can set it for every member that inherits. What Cargo and rustc accept, from the editor's probes on 1.99.1 (2026-10-19 and 2026-11-12):

- A crate with `[lints] workspace = true` can't add a `[lints.rust]` key of its own: "cannot override `workspace.lints` in `lints`".
- Under a workspace `forbid`, a module's `#[expect(unsafe_code, reason = "…")]` is error [E0453](https://doc.rust-lang.org/error_codes/E0453.html). Under `deny`, it compiles, and warns once the module stops needing `unsafe`.
- `#![forbid(unsafe_code)]` in a crate root compiles beside an inherited `deny`.

The options:

- **A workspace `forbid`,** which follows ANSSI's level. A crate that needs `unsafe` drops `workspace = true` and copies the workspace's lints into its own `[lints.rust]` and `[lints.clippy]`, where the copy can fall behind. That breaks [project-structure.md: `[workspace.lints]`](../opinions/project-structure.md#workspacelints), which puts `[lints] workspace = true` in every member, so that opinion changes too.
- **A workspace `deny`,** with `#[expect(unsafe_code, reason = "…")]` on the module that needs `unsafe`. Every member keeps `workspace = true`, as `project-structure.md` requires, but any module can opt out with one attribute and no manifest change. Adding `#![forbid(unsafe_code)]` to every other crate root, as research/unsafe.md proposes, restores ANSSI's level there, as a third crate-root exception in `project-structure.md`.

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
