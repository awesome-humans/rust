---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-10-19
sources: [matklad]
---

# Testing: the snapshot crate and the rest of the CI profile

`resolve-research` promoted most of this topic into [opinions/testing.md](../opinions/testing.md) on 2026-12-05: the runner, the test layout, property tests with `proptest`, doctests, and the two test lints. [templates/.config/nextest.toml](../templates/.config/nextest.toml) is new, and [templates/Cargo.toml](../templates/Cargo.toml) gained the lints.

A second run on 2026-12-18 discarded one blocked part:

- **`doctest = false` on an internal crate:** It waited for a measurement on edition 2024. On Rust 1.100, `cargo test --doc --workspace` over 20 warm crates with no doc examples took about 220 ms, with or without `doctest = false` on each (editor's probe). The narrow case it proposed saves nothing, and turning off doctests that exist loses coverage that edition 2024 already makes cheap.

The two parts below are still blocked. The findings are from the 2026-10-19 scan, and weren't checked again except where a date says so.

## Which snapshot crate

**Waiting for:** a roster source that chooses a snapshot crate. Armin Ronacher ([Armin Ronacher's Thoughts and Writings](https://lucumr.pocoo.org/)), the author of `insta`, is a `vet-source` candidate, and still isn't on the roster on 2026-12-18. He'd have a conflict on adopting `insta`, like `sunshowers` on nextest, so a second source would still have to support the adoption.

`matklad` recommends inline snapshots that the tool rewrites in the source, and lists "insta, k9, expect-test" without choosing one ([Alex Kladov: How to Test](https://matklad.github.io/2021/05/31/how-to-test.html), 2021-05-31). The opinion says that much. Both crates in the table update inline snapshots in place, so his preference doesn't separate them. No roster source compares them, so the crate facts are references only:

| Crate         | Version, crates.io 2026-12-18 | Inline snapshots | Update                                  | On CI                                                                                                                          |
| ------------- | ----------------------------- | ---------------- | --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `insta`       | 1.49.0, 2026-10-03            | `@"…"` literal   | `cargo insta review`, or `INSTA_UPDATE` | `INSTA_UPDATE=auto` acts as `no`: "does not update snapshot files at all" ([insta: Advanced](https://insta.rs/docs/advanced/)) |
| `expect-test` | 1.5.1, updated 2026-11-10     | `expect![[…]]`   | `UPDATE_EXPECT=1`                       | Fails on a mismatch                                                                                                            |

`insta` also stores snapshots in files and supports redactions for timestamps and IDs. `expect-test` is smaller, and it's the crate `matklad`'s examples resemble most: `expect![[…]]` and a single update variable. The editor leans to `insta` for its file snapshots and redactions, but that rests on references and the editor's reading.

## The rest of the CI profile

**Waiting for:** a roster source for either setting. `ci.md` leaves nextest to `opinions/testing.md`, sets no job timeout, and doesn't publish test results, so resolving it won't unblock this.

The promoted template sets only `fail-fast = false`. The scan proposed two more settings. Both are documented keys, and `nextest.toml` accepted both on cargo-nextest 0.9.151 and wrote `target/nextest/ci/junit.xml` (editor's probe, 2026-12-05). Turning them on is a choice that only nextest's documentation supports:

```toml
[profile.ci]
slow-timeout = { period = "60s", terminate-after = 5 }

[profile.ci.junit]
path = "junit.xml"
```

- **`slow-timeout`:** With nextest's default, a test is marked `SLOW` after 60 seconds but never terminated, so a hung test runs until the CI job's own timeout. `terminate-after = 5` kills a test that runs for five periods, five minutes here.
- **`[profile.ci.junit]`:** writes JUnit XML under `target/nextest/ci/`, which feeds per-test reports on CI, such as test-result annotations and summaries. It also records a test that passed on a retry as `<flakyFailure>`, which matters only with retries, and the opinion leaves them off.

## Not searched

Three of the scan's four workers hit a rate limit, so no testing posts were sought from `burntsushi`, `fasterthanlime`, `ferrous-systems`, `nnethercote`, `tokio-blog`, or `tweede-golf`. A `harvest-sources` run could find a source that chooses a snapshot crate, sets a test timeout, or asks for JUnit output.
