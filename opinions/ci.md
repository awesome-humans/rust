---
targets: [rust-1.100, edition-2024]
last-reviewed: 2026-12-21
sources:
  [
    anssi-rust,
    corrode,
    house:simon-mckenna,
    matklad,
    rust-blog,
    rust-docs,
  ]
---

# CI

Run CI on the toolchain that `rust-toolchain.toml` pins, deny warnings with `CARGO_BUILD_WARNINGS=deny`, pass `--locked` to every Cargo command that resolves dependencies, cache dependencies with `Swatinem/rust-cache`, and merge only through a merge queue.

**This opinion doesn't cover workflow security yet:** how to reference a third-party action such as `Swatinem/rust-cache` or `taiki-e/install-action`, what permissions the `GITHUB_TOKEN` gets, and whether `actions/checkout` keeps its credentials. No roster source covers them, so the missing rules don't mean any reference or permission is safe. Each action you add runs with your workflow's secrets. When `tj-actions/changed-files` was compromised (CVE-2025-30066), CISA told projects to audit every workflow that ran any version of it from 2025-03-12 to 2025-03-15, and to rotate the secrets it exposed ([CISA: Supply Chain Compromise of Third-Party GitHub Action](https://www.cisa.gov/news-events/alerts/2025/03/18/supply-chain-compromise-third-party-github-action-cve-2025-30066)). The [research/ci.md: Workflow hardening](../research/ci.md#workflow-hardening) lead covers these until a roster source or a house opinion settles them. **Review by 2027-06-19.**

## Opinions

### Toolchain

**Install the pinned toolchain with `rustup toolchain install`, with no arguments, before any Cargo step.** Since rustup 1.28.0, "rustup will no longer automatically install the active toolchain if it is not installed". The no-argument form installs the toolchain that `rust-toolchain.toml` names ([Rust Blog: Announcing Rustup 1.28.0](https://blog.rust-lang.org/2025/03/02/Rustup-1.28.0/)). For the pin itself, and moving it on each release, see [project-structure.md: Toolchain and `rust-version`](project-structure.md#toolchain-and-rust-version).

```yaml
- name: Install the pinned toolchain
  run: rustup toolchain install
```

- **Don't float CI to the latest stable release.** The Cargo Book warns that "CI can fail due to new toolchain versions because there are limited compatibility guarantees around warnings", and says to pin the toolchain and have an automated job open the upgrade pull request ([The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html#checking-for-warnings)). Its example jobs run `rustup update stable` anyway, so follow its advice, not its examples.
- **Keep beta and nightly out of the required jobs.** `anssi-rust` requires that development "MUST be done using a fully stable toolchain" ([ANSSI: Secure Rust Guidelines: DENV-STABLE](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-STABLE)). The Clippy book suggests a nightly Clippy job only to report false positives back to Clippy ([Clippy Documentation: Continuous Integration](https://doc.rust-lang.org/clippy/continuous_integration/index.html)). The Miri and `cargo-careful` jobs are the exception, because both tools need nightly, though the code they test stays on stable. For those jobs, see [unsafe.md: Testing with Miri](unsafe.md#testing-with-miri) and [unsafe.md: FFI](unsafe.md#ffi).
- **Run Clippy from the toolchain that builds the crate.** The Clippy book recommends "Clippy from the same toolchain, that you use for compiling your crate" ([Clippy Documentation: Continuous Integration](https://doc.rust-lang.org/clippy/continuous_integration/index.html)). The pin's `components = ["clippy", "rustfmt"]` gives you both.

`dtolnay/rust-toolchain` chooses the toolchain from the Git ref in its `uses:` line, such as `@stable` or `@1.100.0`, not from `rust-toolchain.toml`, so it duplicates the pin ([dtolnay/rust-toolchain: README](https://github.com/dtolnay/rust-toolchain)).

### Warnings

**Set `CARGO_BUILD_WARNINGS: deny` in the workflow's `env`, and never set `RUSTFLAGS` to deny warnings.** `build.warnings = "deny"` "can be used to fail a CI job if warnings are present", and the Cargo Book pairs it with being "lax for local development" ([The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html#checking-for-warnings)). So keep `build.warnings` out of `.cargo/config.toml`. For the lints it enforces, see [rust.md: Lints](rust.md#lints).

```yaml
env:
  CARGO_BUILD_WARNINGS: deny
```

`build.warnings` has been stable since Rust 1.97.0 ([Rust Blog: Announcing Rust 1.97.0](https://blog.rust-lang.org/2026/07/09/Rust-1.97.0/#cargo-support-for-denying-warnings)). It denies only lint warnings in the packages you build. To see the warnings in every crate, instead of stopping at the first crate that has any, pass `--keep-going` ([The Cargo Book: Configuration](https://doc.rust-lang.org/cargo/reference/config.html#buildwarnings)).

Probed on Rust 1.100.0 on 2026-12-18:

| Command                                                      | Result                                                         |
| ------------------------------------------------------------ | -------------------------------------------------------------- |
| `CARGO_BUILD_WARNINGS=deny cargo check` with an unused item  | Fails: "warnings are denied by `build.warnings` configuration" |
| `CARGO_BUILD_WARNINGS=deny cargo clippy` with `ptr_arg`      | Fails                                                          |
| `CARGO_BUILD_WARNINGS=deny cargo doc` with a broken doc link | Fails with exit code 101                                       |
| Switching `CARGO_BUILD_WARNINGS` between `warn` and `deny`   | Every crate stays `Fresh`                                      |
| Adding `RUSTFLAGS=-Dwarnings` to a built crate               | Recompiles the crate                                           |

So the one variable replaces both `RUSTFLAGS=-Dwarnings` and `RUSTDOCFLAGS=-Dwarnings`, and keeps the cache. `anssi-rust` forbids the `RUSTFLAGS` route outright: "The environment variables RUSTC, RUSTC_WRAPPER and RUSTFLAGS MUST NOT be overridden when using Cargo to build the project" ([ANSSI: Secure Rust Guidelines: DENV-CARGO-ENVVARS](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-ENVVARS)). The Clippy book and `matklad`'s 2021 post still say to set `RUSTFLAGS="-Dwarnings"`, and both predate `build.warnings` ([Clippy Documentation: Continuous Integration](https://doc.rust-lang.org/clippy/continuous_integration/index.html), [Alex Kladov: Fast Rust Builds](https://matklad.github.io/2021/09/04/fast-rust-builds.html)).

### Lockfile and dependency updates

**Pass `--locked` to every Cargo command that resolves dependencies.** It stops Cargo from rewriting `Cargo.lock`, which `corrode` calls "particularly useful for CI operations since you save the time to update dependencies" ([Matthias Endler: Tips For Faster Rust CI Builds](https://corrode.dev/blog/tips-for-faster-ci-builds/)). A lockfile that's out of date then fails CI, instead of passing on versions nobody reviewed. `anssi-rust` requires the lockfile in version control ([ANSSI: Secure Rust Guidelines: DENV-CARGO-LOCK](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-LOCK)). For committing it, see [project-structure.md: `Cargo.lock`](project-structure.md#cargolock).

**Test the latest dependencies through Renovate's pull requests, with lock file maintenance turned on, not a scheduled job.** The Cargo Book weighs four ways to verify the latest dependencies. A bot "Only uses the resources necessary", and a hosted CI service "may disable scheduled jobs for repositories that haven't been touched in a while" ([The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html#verifying-latest-dependencies)). `corrode` gives Renovate "a bit of an edge over dependabot in terms of configurability and features" ([Matthias Endler: Tips For Faster Rust CI Builds](https://corrode.dev/blog/tips-for-faster-ci-builds/)). Renovate's own pull requests update only direct dependencies. Its lock file maintenance refreshes the whole lockfile, transitive dependencies included, and it's off by default. Turn it on in `renovate.json`, and keep its default schedule, `"before 4am on monday"`, which gives one pull request a week ([Renovate: Configuration Options: `lockFileMaintenance`](https://docs.renovatebot.com/configuration-options/#lockfilemaintenance)):

```json
{
  "lockFileMaintenance": { "enabled": true }
}
```

Each update pull request runs the full CI on the new `Cargo.lock`. Where `rust-version` equals the pinned toolchain, as an application's does, that tests the latest dependencies, and no other job is needed.

**When a package's `rust-version` trails the pinned toolchain, also run the Cargo Book's latest-dependencies job on every pull request.** Resolver 3, the default on edition 2024, sets `incompatible-rust-versions` to `fallback`, so the resolver "will prefer packages with a Rust version that is less than or equal to your own Rust version" ([The Cargo Book: Dependency Resolution: Rust version](https://doc.rust-lang.org/cargo/reference/resolver.html#rust-version)). Then `cargo update` never moves `Cargo.lock` to a version that needs a newer Rust, and the job's environment variable lifts that limit ([The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html#verifying-latest-dependencies)):

| Setting             | Value                                                                      |
| ------------------- | -------------------------------------------------------------------------- |
| `continue-on-error` | `true`, so a new release doesn't fail an unrelated pull request            |
| `env`               | `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS: allow`                         |
| Steps               | `cargo update --verbose`, then the build and the tests, without `--locked` |

Renovate doesn't close this gap. Its `constraintsFiltering` defaults to `none`, so it offers a direct dependency's newest release regardless of its `rust-version`, and installs it with `cargo update --package <name>@<locked> --precise <new>` ([Renovate: Configuration Options](https://docs.renovatebot.com/configuration-options/#constraintsfiltering)). It updates a transitive dependency only through lock file maintenance, which runs a plain `cargo update` ([renovatebot/renovate: `lib/modules/manager/cargo/artifacts.ts`](https://github.com/renovatebot/renovate/blob/main/lib/modules/manager/cargo/artifacts.ts)). Probed on Rust 1.100.0 on 2026-12-18, with `rust-version = "1.80"` and `clap = "4"`:

| Command                                                                   | `clap` in `Cargo.lock`               |
| ------------------------------------------------------------------------- | ------------------------------------ |
| `cargo update`                                                            | 4.5.61, the newest that allows 1.80  |
| `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow cargo update`            | 4.6.10, the newest, which needs 1.85 |
| `cargo update --package clap@4.5.61 --precise 4.6.10`, then `--workspace` | 4.6.10                               |
| `cargo update` after that                                                 | 4.5.61: Cargo moves it back down     |

**A Renovate pull request whose new version needs a newer Rust than `rust-version` fails the MSRV check, so it can't merge until you raise `rust-version`.** Probed with cargo-hack 0.6.48 on 2026-12-18, a path dependency with `rust-version = "1.100"` stopped `cargo hack check --rust-version --locked` on 1.99 with "requires rustc 1.100". The latest-dependencies job keeps testing the newer release in the meantime. For when to raise `rust-version`, see [project-structure.md: Toolchain and `rust-version`](project-structure.md#toolchain-and-rust-version).

No roster source says yet whether to close such a pull request or leave it open until then. A pull request whose new version fixes a RustSec advisory isn't settled either: [security.md](security.md) holds updates back with a cooldown, but which tool checks advisories, and whether one fails a pull request, wait for a roster source, as [security.md: Dependency advisories](security.md#dependency-advisories) says. Until they're settled, see the leads in [research/ci.md: A Renovate update that needs a newer Rust](../research/ci.md#a-renovate-update-that-needs-a-newer-rust) and [Dependency advisories](../research/ci.md#dependency-advisories). **Review by 2027-06-19.**

/// house | simon-mckenna

**House:** Run `cargo deny check` on every pull request, and fail it on an advisory only when the pull request adds the affected crate, as [security.md: Dependency advisories](security.md#dependency-advisories) says. Run `cargo deny check advisories` on the default branch every day as well, and take the fix it reports through a Renovate pull request or by hand.

///

### Checks

**Run these four checks on every pull request:**

| Check  | Command                                                                                | When                                                        |
| ------ | -------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| Format | `cargo fmt --all --check`                                                              | Always                                                      |
| Lint   | `cargo clippy --workspace --all-targets --all-features --locked --keep-going`          | Always                                                      |
| Test   | The two commands in [testing.md: Test runner](testing.md#test-runner), with `--locked` | Always                                                      |
| MSRV   | `cargo hack check --rust-version --workspace --all-targets --ignore-private --locked`  | When a package's `rust-version` trails the pinned toolchain |

- **Format:** `anssi-rust` says rustfmt "SHOULD be used to ensure that the codebase respects style guidelines" ([ANSSI: Secure Rust Guidelines: DENV-FORMAT](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-FORMAT)). `--check` makes rustfmt "exit with an error code if the input is not formatted correctly" ([rustfmt: README](https://github.com/rust-lang/rustfmt#checking-style-on-a-ci-server)).
- **Lint:** The command is the Cargo Book's warnings job, with `--workspace` and `--locked` added ([The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html#checking-for-warnings)). `anssi-rust` says a linter "MUST be used regularly" ([ANSSI: Secure Rust Guidelines: DENV-LINTER](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-LINTER)).
- **Test:** `testing.md` owns the runner and its `ci` profile.

### MSRV

**Add the MSRV check only when a package's `rust-version` is lower than the pinned toolchain,** as a published library's is under [project-structure.md: Toolchain and `rust-version`](project-structure.md#toolchain-and-rust-version). An application whose `rust-version` matches the pin needs none. The command is the Cargo Book's, with `--locked` added, so this check follows the same lockfile rule as the others. One platform and `cargo check` are enough, because "most issues contributors will run into are API availability and not behavior", and `--ignore-private` skips unpublished packages ([The Cargo Book: Continuous Integration](https://doc.rust-lang.org/cargo/guide/continuous-integration.html#verifying-rust-version)).

`cargo hack check --rust-version` runs `cargo check` on the toolchain that `rust-version` names, which it installs through rustup. Probed with cargo-hack 0.6.48 on 2026-12-18, a crate with `rust-version = "1.99"` ran `rustup run 1.99 cargo check --all-targets --locked` and passed. Install cargo-hack with `taiki-e/install-action`, as the Cargo Book's example does. It checks a checksum by default, and its README calls turning that off "strongly discouraged" ([taiki-e/install-action: README](https://github.com/taiki-e/install-action)).

Clippy reports some MSRV breaks before the MSRV check runs. It reads `rust-version` as its `msrv`, and [`clippy::incompatible_msrv`](https://rust-lang.github.io/rust-clippy/stable/index.html#incompatible_msrv) warns on a standard library API that's newer than it. With `rust-version = "1.85"` on Rust 1.100.0, `Vec::pop_if` reports "current MSRV (Minimum Supported Rust Version) is `1.85.0` but this item is stable since `1.86.0`" ([Clippy Documentation: Lint configuration](https://doc.rust-lang.org/clippy/lint_configuration.html#msrv)). It doesn't check a dependency's `rust-version`, so it doesn't replace the MSRV check.

### Caching

**Add `Swatinem/rust-cache` after the toolchain step.** `corrode` calls it "easily my most important recommendation on this list" ([Matthias Endler: Tips For Faster Rust CI Builds](https://corrode.dev/blog/tips-for-faster-ci-builds/)). `matklad`'s rule is to "cache all the dependencies, but don't cache project's own crates", and the action does that ([Alex Kladov: Fast Rust Builds](https://matklad.github.io/2021/09/04/fast-rust-builds.html)). It keys the cache on the current rustc version, so install the toolchain first. The key also hashes every `Cargo.toml`, `Cargo.lock`, and `rust-toolchain` file, so a toolchain bump or a dependency change starts a fresh cache ([Swatinem/rust-cache: README](https://github.com/Swatinem/rust-cache), v2.9.3).

- **Set `CARGO_PROFILE_TEST_DEBUG: 0` in the workflow's `env`.** Debug info "significantly increases the size of the ./target directory, which can harm caching efficiency" ([Matthias Endler: Tips For Faster Rust CI Builds](https://corrode.dev/blog/tips-for-faster-ci-builds/)). `matklad` says the same ([Alex Kladov: Fast Rust Builds](https://matklad.github.io/2021/09/04/fast-rust-builds.html)). Leave `[profile.dev]` alone, so local debugging keeps its debug info.
- **Don't set `CARGO_INCREMENTAL: 0`.** Both posts set it, but since Rust 1.99.0, "In environments with `CI` set, the default if not set is `CARGO_BUILD_INCREMENTAL=false`" ([The Cargo Book: Configuration](https://doc.rust-lang.org/cargo/reference/config.html#buildincremental), [rust-lang/rust: Rust 1.99.0 release notes](https://github.com/rust-lang/rust/blob/main/RELEASES.md)). GitHub Actions sets `CI`, and on Rust 1.100.0, `CI=true cargo build -v` passes no `-C incremental` to rustc.
- **Skip `sccache`.** `corrode` found its benefit "rather negligible" outside shared build servers ([Matthias Endler: Tips For Faster Rust Compile Times](https://corrode.dev/blog/tips-for-faster-rust-compile-times/)).

### Merging

**Require the CI checks in a branch ruleset, and merge through GitHub's merge queue, so every commit on `main` has passed CI.** `matklad` recommends "a merge robot which guarantees that every state of the main branch passes CI", and says it "adds pressure to keep the test suite fast and non-flaky" ([Alex Kladov: Fast Rust Builds](https://matklad.github.io/2021/09/04/fast-rust-builds.html), [How to Test](https://matklad.github.io/2021/05/31/how-to-test.html)). Both posts name bors, which predates GitHub's merge queue. For what to do with a test that fails on `main`, see [testing.md: Test runner](testing.md#test-runner).

- **Add `merge_group` to each required workflow's `on:` triggers.** Without it, "status checks will not be triggered when you add a pull request to a merge queue", and the merge fails ([GitHub Docs: Managing a merge queue](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue)).

## Sources

- **`rust-docs`:** the Cargo Book's CI guide and configuration reference, and the Clippy book's CI chapter and lint configuration.
- **`rust-blog`:** rustup 1.28.0 and Rust 1.97.0.
- **`anssi-rust`:** a stable toolchain, the `RUSTFLAGS` ban, the lockfile, rustfmt, and the linter.
- **`corrode`:** `--locked`, Renovate, the cache action, debug info, and `sccache`.
- **`matklad`:** caching only dependencies, debug info, and the merge robot.
