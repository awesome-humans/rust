---
targets: [rust-1.101, edition-2024]
last-reviewed: 2026-12-26
sources: [corrode, matklad, rust-blog, rust-docs, sunshowers]
---

# Testing

Run tests with `cargo nextest run` and doctests with `cargo test --doc`, keep each crate's integration tests in one binary, and let Clippy enforce the test hygiene. The files in `templates/` implement these opinions.

## Opinions

### Test runner

**Run tests with `cargo nextest run`, and doctests with `cargo test --doc` beside it.** `corrode` says to "Use Cargo Nextest Instead of `cargo test`", because it "can be much faster than `cargo test` thanks to its parallel execution model" ([Matthias Endler: Tips For Faster Rust Compile Times](https://corrode.dev/blog/tips-for-faster-rust-compile-times/)). nextest runs each test in its own process, so "One test segfaulting does not take down a bunch of other tests" ([Rain: Why nextest is process-per-test](https://sunshowers.io/posts/nextest-process-per-test/)). Rain writes nextest, so that post explains the design, and `corrode` is the source for adopting it.

- **Run `cargo test --doc --workspace` in the same job.** nextest can't run doctests: "Doctests are currently not supported because of limitations in stable Rust" ([nextest: Running tests](https://nexte.st/docs/running/)). With `--workspace`, Cargo skips a member that has no library target. For a single binary-only package, leave the command out, because it fails there with "no library targets found".
  <!-- Verified: `cargo test --doc --workspace` passed in a workspace of one library and one binary-only member, and `cargo test --doc` failed with the quoted error in a binary-only package, on Cargo 1.100.0 (2026-12-05) -->
- **Add a `ci` profile that sets `fail-fast = false`, and run `cargo nextest run --profile ci` in CI.** Copy [templates/.config/nextest.toml](../templates/.config/nextest.toml). "By default, nextest stops running tests after the first failure." The profile nextest's documentation recommends for CI turns that off, so one run reports every failure ([nextest: Running tests](https://nexte.st/docs/running/), [Repository configuration](https://nexte.st/docs/configuration/)).

  ```toml
  [profile.ci]
  fail-fast = false
  ```

- **Expect a run that selects no tests to fail.** Since cargo-nextest 0.9.85, a filter that matches nothing ends the run with "no tests to run" and a failing exit code. Where that's expected, such as a job for each feature combination, pass `--no-tests=pass` ([nextest: Running tests](https://nexte.st/docs/running/)).
- **Leave retries off.** nextest retries a test only when you configure it, and then "By default, flaky tests are treated as ultimately successful" ([nextest: Retries and flaky tests](https://nexte.st/docs/features/retries/)). `matklad` warns that "the temptation to just re-run the test suite is enormous". He says to keep a list of the failures on `main` instead, where behind a merge queue "every failure on main is a flake, by definition" ([Alex Kladov: Catch Flakes On Main](https://matklad.github.io/2026/05/14/catch-flakes-on-main.html)). His post doesn't mention nextest. Applying it to nextest's retries is this repository's reading of the two.
- **Stay on `cargo test` where a process for each test costs more than it saves.** Creating a process is "quite slow on Windows", and "can be slow on macOS if anti-malware protections are interfering" ([Rain: Why nextest is process-per-test](https://sunshowers.io/posts/nextest-process-per-test/)). Tests that share one in-process resource, such as a cache or an in-memory server, don't share it under nextest ([nextest: Why process-per-test?](https://nexte.st/docs/design/why-process-per-test/)).

This opinion is checked against cargo-nextest 0.9.151. The latest release on crates.io is 0.9.152, with no advisory in the OSV database (both read 2026-12-05).

### Test layout

**Put unit tests in a `#[cfg(test)] mod tests` at the end of the file they test, and a crate's integration tests in one binary, `tests/it/main.rs`, with a module for each area.** For where a workspace keeps test-support crates, see [project-structure.md: Workspace layout](project-structure.md#workspace-layout).

```text
tests/
└── it/
    ├── main.rs      // mod common; mod parse; mod serve;
    ├── common.rs
    ├── parse.rs
    └── serve.rs
```

- **Unit tests:** the Book's convention is "to create a module named `tests` in each file to contain the test functions and to annotate the module with `cfg(test)`" ([The Rust Programming Language: Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)). Clippy's [`items_after_test_module`](https://rust-lang.github.io/rust-clippy/stable/index.html#items_after_test_module) warns by default when an item follows that module.
- **One integration-test binary:** each file directly under `tests/` is its own crate, and "`rustc` needs to repeatedly re-link the library crate with each of the integration tests". `matklad` recommends "only one integration test crate with several modules". When Cargo's own test suite made the change, its compile time "decreased 3x" and its on-disk artefacts "5x" ([Alex Kladov: Delete Cargo Integration Tests](https://matklad.github.io/2021/02/27/delete-cargo-integration-tests.html)). `corrode` gives the same rule, and its cost: "changing one test module means recompiling the combined test crate" ([Matthias Endler: Tips For Faster Rust Compile Times](https://corrode.dev/blog/tips-for-faster-rust-compile-times/)).
- **Shared helpers:** make them a plain module, `tests/it/common.rs`. The Book's `tests/common/mod.rs` exists to stop Cargo building the helpers as a test binary, which a module of the one binary never is.
- **Keep `main.rs` thin over `lib.rs`.** A crate with only `src/main.rs` can't be imported from `tests/`. Keep a "straightforward _src/main.rs_ file that calls logic that lives in the _src/lib.rs_ file" ([The Rust Programming Language: Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)).
- **Test through the public API, with one `check` helper for each feature.** `matklad` says to "test features, not code". When the API changes, you edit the helper, not every test ([Alex Kladov: How to Test](https://matklad.github.io/2021/05/31/how-to-test.html)).
- **Keep IO and timing out of a test where you can, and don't mock your own code to make a test smaller.** `matklad` sorts tests by purity and extent instead of unit and integration: "Ruthlessly optimize purity", and let a test keep its "natural extent" ([Alex Kladov: Unit and Integration Tests](https://matklad.github.io/2022/07/04/unit-and-integration-tests.html)).

`matklad` goes one step further for a large project: set `[lib] test = false` and test everything from the one binary, so the library isn't compiled twice. That makes every API you unit test public, so keep the Book's layout.

### Property and snapshot tests

**Write a property test, with `proptest`, when you can state what makes an output correct, and a snapshot test when you can't.** `matklad`: "If I need to test something, I write a property/fuzz/randomized test. If I can't fuzz, I write a snapshot test" ([Alex Kladov: Underusing Snapshot Testing](https://matklad.github.io/2025/04/15/underusing-snapshot-testing.html)).

- **Use `proptest` 1.12.0 for property tests.** It shrinks a failing input for you: "most modern property-based testing frameworks, like **proptest** in Rust, try and take care of shrinking for you". QuickCheck's approach "has you write two functions: a generator and a shrinker" ([Rain: Demystifying monads in Rust through property-based testing](https://sunshowers.io/posts/monads-through-pbt/)).
- **Build a strategy with `prop_map`, and use `prop_flat_map` only where one generated value decides the strategy for the next.** After `prop_flat_map`, "shrinking has to be started again, from scratch, each time", which makes a failing case slow to shrink (the same post).
- **Keep a snapshot's expected value inline in the test, and let the tool rewrite it.** With an inline snapshot, "a mismatch between expected and actual causes the gold value to be updated in-place". `matklad` lists "insta, k9, expect-test" without choosing between them ([Alex Kladov: How to Test](https://matklad.github.io/2021/05/31/how-to-test.html)). No roster source chooses either, so this opinion names no snapshot crate yet.

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn round_trips(port in any::<u16>()) {
        prop_assert_eq!(parse_port(&port.to_string()), Ok(port));
    }
}
```

This is a fragment: it needs `parse_port` from [Assertions and lints](#assertions-and-lints), and `proptest = "1.12.0"` under `[dev-dependencies]`. proptest 1.12.0 is the latest release on crates.io, with no advisory in the OSV database (both read 2026-12-05).

### Doctests

**Keep doctests on for a published library, and make every example compile.** On edition 2024, "compatible doctests are merged as one before being run", because "the slowest part of doctests is to compile them" ([The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)).

- **Hide setup lines with `#`,** and end an example that uses `?` with `# Ok::<(), E>(())`, where `E` is the error type.
- **Use `no_run` for an example that needs a network or other environment,** `compile_fail` for code the compiler must reject, and `should_panic` for code that must panic. Don't use `ignore`, which "is almost never what you want".
- **Mark an example that rustdoc can't merge safely as `standalone_crate`.** For which examples need it, see the Combined doctests row in [rust.md: Edition 2024](rust.md#edition-2024).
- **Expect doctests to run when you cross-compile.** Since Rust 1.89, `cargo test --doc --target <other>` runs them, where earlier releases skipped them. Annotate an example that can't run on a target with `ignore-<target>` ([Rust Blog: Announcing Rust 1.89.0](https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/)).

([The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html))

### Assertions and lints

**Warn on two pedantic test lints in `[workspace.lints.clippy]`,** as [templates/Cargo.toml](../templates/Cargo.toml) does. A workspace that already warns on `clippy::pedantic` has both, and needs neither key.

```toml
[workspace.lints.clippy]
ignore_without_reason = "warn"
should_panic_without_expect = "warn"
```

- **[`ignore_without_reason`](https://rust-lang.github.io/rust-clippy/stable/index.html#ignore_without_reason)** reports `#[ignore]` with no reason. Write `#[ignore = "reason"]`.
- **[`should_panic_without_expect`](https://rust-lang.github.io/rust-clippy/stable/index.html#should_panic_without_expect)** reports `#[should_panic]` with no expected message. Write `#[should_panic(expected = "…")]`, so an unrelated panic doesn't pass the test.
- **Leave [`tests_outside_test_module`](https://rust-lang.github.io/rust-clippy/stable/index.html#tests_outside_test_module) off.** It's a restriction lint that matches the unit-test layout, but it also reports every `#[test]` under `tests/it/`.
  <!-- Verified: `cargo clippy --all-targets -- -W clippy::tests_outside_test_module` reported a `#[test]` in tests/it/parse.rs, on Clippy 0.1.100 (2026-12-05) -->
- **Use `assert_matches!` to assert on a pattern.** It prints the value on failure, as [rust.md: Features that replace an older idiom](rust.md#features-that-replace-an-older-idiom) says. It isn't in the prelude, so import it with `use std::assert_matches;`.
- **Use `unwrap()` and `expect()` in tests,** as [rust.md: Panics](rust.md#panics) allows. A workspace that turns on [`unwrap_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#unwrap_used) or [`expect_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#expect_used) also sets `allow-unwrap-in-tests = true` and `allow-expect-in-tests = true` in `clippy.toml`, because both default to `false` ([Clippy Documentation: Lint Configuration](https://doc.rust-lang.org/clippy/lint_configuration.html#allow-unwrap-in-tests)). [templates/clippy.toml](../templates/clippy.toml) sets both.

([Clippy Lints](https://rust-lang.github.io/rust-clippy/stable/index.html))

```rust
/// Parses a TCP port.
///
/// # Errors
///
/// Returns an error if `s` isn't a number that fits in a `u16`.
pub fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    s.trim().parse()
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::parse_port;

    #[test]
    fn trims_whitespace() {
        assert_eq!(parse_port(" 8080\n"), Ok(8080));
    }

    #[test]
    fn rejects_out_of_range() {
        assert_matches!(parse_port("65536"), Err(_));
    }

    #[test]
    #[should_panic(expected = "attempt to divide by zero")]
    fn divides_by_zero() {
        let zero = std::hint::black_box(0);
        let _ = 1 / zero;
    }

    #[test]
    #[ignore = "binds a real socket; run with --run-ignored all"]
    fn binds() {}
}
```

## Coming next

These aren't stable as of 2026-12-26, so don't depend on them yet:

- libtest's JSON output, which is unstable on nightly. "Finish the libtest json output experiment" is a 2026 project goal ([Rust Project Goals: Goals](https://goals.rust-lang.org/2026/goals.html)). It would give `cargo test` the structured results that nextest gives today, so review the runner opinion if it lands.
- nextest's setup scripts, which are experimental and enabled with `experimental = ["setup-scripts"]` in `.config/nextest.toml` ([nextest: Setup scripts](https://nexte.st/docs/configuration/setup-scripts/)).
- Doctests in nextest, which wait on stable Rust and have no date.

## Sources

- **`corrode`:** adopting cargo-nextest, and one integration-test binary.
- **`sunshowers`:** how nextest's process for each test works and what it costs, and `proptest` with its shrinking.
- **`matklad`:** one integration-test binary, testing through the public API, purity, property tests before snapshot tests, inline snapshots, and flaky tests.
- **`rust-docs`:** the Book on test organisation, the rustdoc book on doctests, and Clippy's lint list and configuration.
- **`rust-blog`:** cross-compiled doctests in the 1.89 announcement.
