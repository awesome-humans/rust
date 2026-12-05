---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-10-19
sources: [matklad, rust-docs]
---

# Testing: the snapshot crate, `doctest = false`, and the rest of the CI profile

`resolve-research` promoted most of this topic into [opinions/testing.md](../opinions/testing.md) on 2026-12-05: the runner, the test layout, property tests with `proptest`, doctests, and the two test lints. [templates/.config/nextest.toml](../templates/.config/nextest.toml) is new, and [templates/Cargo.toml](../templates/Cargo.toml) gained the lints. Three parts are blocked, because each is a choice that only a reference or the editor's reading supports. Each one says what it's waiting for. The findings below are from the 2026-10-19 scan, and weren't checked again except where a date says so.

## Which snapshot crate

**Waiting for:** a roster source that chooses a snapshot crate. Armin Ronacher ([Armin Ronacher's Thoughts and Writings](https://lucumr.pocoo.org/)), the author of `insta`, is a `vet-source` candidate. He'd have a conflict on adopting `insta`, like `sunshowers` on nextest, so a second source would still have to support the adoption.

`matklad` recommends inline snapshots that the tool rewrites in the source, and lists "insta, k9, expect-test" without choosing one ([Alex Kladov: How to Test](https://matklad.github.io/2021/05/31/how-to-test.html), 2021-05-31). The opinion says that much. Both crates in the table update inline snapshots in place, so his preference doesn't separate them. No roster source compares them, so the crate facts are references only:

| Crate         | Version, crates.io 2026-12-05 | Inline snapshots | Update                                  | On CI                                                                                                                          |
| ------------- | ----------------------------- | ---------------- | --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `insta`       | 1.49.0, 2026-10-03            | `@"…"` literal   | `cargo insta review`, or `INSTA_UPDATE` | `INSTA_UPDATE=auto` acts as `no`: "does not update snapshot files at all" ([insta: Advanced](https://insta.rs/docs/advanced/)) |
| `expect-test` | 1.5.1, updated 2026-11-10     | `expect![[…]]`   | `UPDATE_EXPECT=1`                       | Fails on a mismatch                                                                                                            |

`insta` also stores snapshots in files and supports redactions for timestamps and IDs. `expect-test` is smaller, and it's the crate `matklad`'s examples resemble most: `expect![[…]]` and a single update variable. The editor leans to `insta` for its file snapshots and redactions, but that rests on references and the editor's reading.

## `doctest = false` on an internal crate

**Waiting for:** a measurement on edition 2024, or a second roster source.

`matklad` says to "avoid doc tests in internal libraries for big projects", with `[lib] doctest = false`, because each doctest was linked as its own binary ([Alex Kladov: Delete Cargo Integration Tests](https://matklad.github.io/2021/02/27/delete-cargo-integration-tests.html), 2021-02-27). Edition 2024 merges compatible doctests into one binary, so his reason now applies only to the doctests that can't be merged ([The rustdoc book: Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)). The opinion says only to keep doctests on for a published library.

The editor's reading: on edition 2024, set `doctest = false` only on an unpublished crate whose doc comments have no examples, where it saves the doctest build step and loses nothing.

## The rest of the CI profile

**Waiting for:** a roster source for either setting, or the resolution of [ci.md](ci.md), which owns what CI does with the test results.

The promoted template sets only `fail-fast = false`, the profile nextest's own documentation recommends for CI. The scan proposed two more settings. Both are documented keys, but turning them on is a choice, and only nextest's documentation supports it:

```toml
[profile.ci]
slow-timeout = { period = "60s", terminate-after = 5 }

[profile.ci.junit]
path = "junit.xml"
```

- **`slow-timeout`:** nextest marks a test `SLOW` after 60 seconds by default, and `terminate-after = 5` kills one that runs for five periods.
- **`[profile.ci.junit]`:** writes JUnit XML under `target/nextest/ci/`. It records a test that passed on a retry as `<flakyFailure>`, which matters only to a project that turns retries on.

`nextest.toml` accepted both on cargo-nextest 0.9.151 and wrote `target/nextest/ci/junit.xml` (editor's probe, 2026-12-05).

## Not searched

Three of the scan's four workers hit a rate limit, so no testing posts were sought from `burntsushi`, `fasterthanlime`, `ferrous-systems`, `nnethercote`, `tokio-blog`, or `tweede-golf`. No promoted claim depends on them. A `harvest-sources` run could add to the opinion.
