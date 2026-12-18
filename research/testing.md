---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-10-19
sources: [matklad]
---

# Testing: the snapshot crate

`resolve-research` promoted most of this topic into [opinions/testing.md](../opinions/testing.md) on 2026-12-05: the runner, the test layout, property tests with `proptest`, doctests, and the two test lints. [templates/.config/nextest.toml](../templates/.config/nextest.toml) is new, and [templates/Cargo.toml](../templates/Cargo.toml) gained the lints.

A second run on 2026-12-18 discarded two of the three blocked parts:

- **`doctest = false` on an internal crate:** It waited for a measurement on edition 2024. On Rust 1.100, `cargo test --doc --workspace` over 20 warm crates with no doc examples took about 220 ms, with or without `doctest = false` on each (editor's probe). The narrow case it proposed saves nothing, and turning off doctests that exist loses coverage that edition 2024 already makes cheap.
- **The rest of the CI profile:** It waited for a roster source or for [ci.md](ci.md). `ci.md` leaves nextest to `opinions/testing.md`, so it won't add these settings. JUnit output matters only with retries, which the opinion leaves off, and nextest already marks a test `SLOW` after 60 seconds by default.

The part below is still blocked. The findings are from the 2026-10-19 scan, and weren't checked again except where a date says so.

## Which snapshot crate

**Waiting for:** a roster source that chooses a snapshot crate. Armin Ronacher ([Armin Ronacher's Thoughts and Writings](https://lucumr.pocoo.org/)), the author of `insta`, is a `vet-source` candidate, and still isn't on the roster on 2026-12-18. He'd have a conflict on adopting `insta`, like `sunshowers` on nextest, so a second source would still have to support the adoption.

`matklad` recommends inline snapshots that the tool rewrites in the source, and lists "insta, k9, expect-test" without choosing one ([Alex Kladov: How to Test](https://matklad.github.io/2021/05/31/how-to-test.html), 2021-05-31). The opinion says that much. Both crates in the table update inline snapshots in place, so his preference doesn't separate them. No roster source compares them, so the crate facts are references only:

| Crate         | Version, crates.io 2026-12-18 | Inline snapshots | Update                                  | On CI                                                                                                                          |
| ------------- | ----------------------------- | ---------------- | --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `insta`       | 1.49.0, 2026-10-03            | `@"…"` literal   | `cargo insta review`, or `INSTA_UPDATE` | `INSTA_UPDATE=auto` acts as `no`: "does not update snapshot files at all" ([insta: Advanced](https://insta.rs/docs/advanced/)) |
| `expect-test` | 1.5.1, updated 2026-11-10     | `expect![[…]]`   | `UPDATE_EXPECT=1`                       | Fails on a mismatch                                                                                                            |

`insta` also stores snapshots in files and supports redactions for timestamps and IDs. `expect-test` is smaller, and it's the crate `matklad`'s examples resemble most: `expect![[…]]` and a single update variable. The editor leans to `insta` for its file snapshots and redactions, but that rests on references and the editor's reading.

## Not searched

Three of the scan's four workers hit a rate limit, so no testing posts were sought from `burntsushi`, `fasterthanlime`, `ferrous-systems`, `nnethercote`, `tokio-blog`, or `tweede-golf`. A `harvest-sources` run could find a source that chooses a snapshot crate.
