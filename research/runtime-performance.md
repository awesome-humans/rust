---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-11-29
sources: [matklad, nnethercote, rust-docs]
---

# Runtime performance: `black_box`, a profiling profile, the benchmark harness, and `#[inline]`

`resolve-research` promoted most of this topic into [opinions/runtime-performance.md](../opinions/runtime-performance.md) on 2026-12-18: measuring, the release profile, profiling, allocation and copying, hashing and the global allocator, inlining and hints, and Coming next. [templates/Cargo.toml](../templates/Cargo.toml) gained `[profile.release]` with `codegen-units = 1` and `lto = "fat"`. The opinion also has the topic's future-size finding from `tweede-golf`, under Allocation and copying, and [opinions/async.md](../opinions/async.md) links it where it covers future size. Four parts are blocked, because only the editor's reading, a reference, or a post outside Rust supports them. Each one says what it's waiting for. The findings below are from the 2026-11-29 scan, and weren't checked again except where a date says so.

## Don't rely on `std::hint::black_box` alone

**Waiting for:** a Rust post from a roster source.

`matklad` says to make benchmark inputs overridable at run time and to print or hash the result, rather than rely on a hint to keep the work ([Alex Kladov: Do Not Optimize Away](https://matklad.github.io/2025/12/09/do-not-optimize-away.html), 2025-12-09). The opinion takes the general rule. The post's examples are in Zig and it mentions Rust once in passing, and `matklad`'s roster note asks for a Rust post before an opinion takes a Rust detail from him. The Performance Book's benchmarking chapter doesn't mention `black_box` (checked 2026-12-18). `black_box` has been stable since 1.66, and its documentation calls it a hint, not a guarantee ([`std::hint::black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html)).

## A separate `[profile.profiling]`

**Waiting for:** a roster source that recommends a separate profile.

`nnethercote` puts `debug = "line-tables-only"` in `[profile.release]` itself ([The Rust Performance Book: Profiling](https://nnethercote.github.io/perf-book/profiling.html)), and the opinion says to add it while you profile and take it out after. The editor's reading is that a custom profile is better, because a profile with `debug` on isn't stripped, so the book's form leaves line tables in the release binary:

```toml
[profile.profiling]
inherits = "release"
debug = "line-tables-only"
```

The Cargo Book documents `inherits` ([The Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html#custom-profiles)). samply's README, a reference, suggests the same profile with `debug = true` ([samply: README](https://github.com/mstange/samply), crate documentation). The editor's probe on 1.99.1, on 2026-11-12, shows the profile gets `-C debuginfo=line-tables-only` and no `strip`.

## Which benchmark harness

**Waiting for:** a roster source that chooses between Criterion and Divan.

`nnethercote` lists Criterion, Divan, Gungraun, Bencher, and hyperfine without ranking them ([The Rust Performance Book: Benchmarking](https://nnethercote.github.io/perf-book/benchmarking.html)), and the opinion says so. Divan's README shows `#[divan::bench]` attributes, and `cargo test --benches` running each benchmark once as a test ([divan: README](https://github.com/nvzqz/divan), crate documentation). Gungraun was Iai-Callgrind until its 0.17.0 release on 2025-09-21 ([gungraun: CHANGELOG](https://github.com/gungraun/gungraun/blob/main/CHANGELOG.md), a reference, read 2026-11-29). The choice could also land in `opinions/testing.md`.

## Whether 1.75 supersedes `matklad`'s `#[inline]` advice

**Waiting for:** a roster source, or a measurement on the current compiler.

`matklad` told library authors to "proactively add `#[inline]` to small non-generic functions" ([Alex Kladov: Inline In Rust](https://matklad.github.io/2021/07/09/inline-in-rust.html), 2021-07-09). Since 1.75, rustc makes small functions available for inlining across crates on its own ([rust-lang/rust#116505](https://github.com/rust-lang/rust/pull/116505), a reference). The editor's reading is that this covers the trivial leaf functions the post meant, and that the advice still holds for a non-generic public function that wraps a call the compiler won't treat as small. The opinion follows `nnethercote`'s rule to measure each attribute, and doesn't say the post is superseded.

## A source admitted from this research

`vet-source` admitted Jakub Beránek's blog as `kobzol` on 2026-12-20, and [his notes in AWESOME-HUMANS.md](../AWESOME-HUMANS.md#kobzol-citable) give what a citation can rest on. Nothing here cites him yet. [Jakub Beránek: Optimizing Rust programs with PGO and BOLT using cargo-pgo](https://kobzol.github.io/rust/cargo/2023/07/28/rust-cargo-pgo.html) (2023-07-28) walks through `cargo pgo build`, a representative run of at least a minute, and `cargo pgo optimize`, and warns that the gain isn't guaranteed. `cargo-wizard` offers a `fast-runtime` template. His notes record a conflict on `cargo-pgo` and `cargo-wizard`, so the post can support how PGO works, and adopting `cargo-pgo` in the opinion's PGO step still waits for a second roster source.
