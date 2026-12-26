---
targets: [rust-1.101, edition-2024]
last-reviewed: 2026-12-26
sources: [corrode, matklad, nnethercote, rust-blog, rust-docs, tweede-golf]
---

# Runtime performance

Measure first, then tune only what the measurements show is slow:

- **Set `codegen-units = 1` and `lto = "fat"` in `[profile.release]`** of a workspace that ships a binary, and leave `panic` at `"unwind"`. [templates/Cargo.toml](../templates/Cargo.toml) sets both keys.
- **Profile a release build, with `debug = "line-tables-only"` in `[profile.release]` while you profile.** Find allocation hot spots with DHAT, or with dhat-rs where Valgrind doesn't run.
- **Cut allocations first in a hot path:** pre-size collections, reuse buffers, buffer and lock I/O, and keep Clippy's warn-by-default `perf` group on.
- **Change the hasher or the global allocator only when a benchmark shows a gain.** Use a faster hasher only for keys an attacker can't choose, and set a global allocator only in a binary.
- **Treat `#[inline]`, `-C target-cpu=native`, and profile-guided optimisation as last steps,** each with a measured reason.

Compile times and linkers are in [project-structure.md](project-structure.md#workspace-layout).

## Opinions

### Measure first

**Benchmark every change on its own, and optimise only hot code.** `nnethercote`: "Benchmark all changes, one at a time, to ensure they have the expected effects", and "it is only worth optimizing hot code" ([The Rust Performance Book: General Tips](https://nnethercote.github.io/perf-book/general-tips.html)). A better algorithm or data structure usually gains more than any build setting.

- **Repeat a wall-time measurement before you trust a difference.** Memory layout alone can cause "significant but ephemeral" swings ([The Rust Performance Book: Benchmarking](https://nnethercote.github.io/perf-book/benchmarking.html)).
- **Size a benchmark's input so one run takes about 300 milliseconds.** Under about 10 milliseconds, fixed costs distort the result ([Alex Kladov: Benchmark In Milliseconds](https://matklad.github.io/2026/10/05/benchmark-milliseconds.html)).
- **Read a benchmark's input at run time, and print or hash its result,** so the compiler can't constant-fold or delete the work ([Alex Kladov: Do Not Optimize Away](https://matklad.github.io/2025/12/09/do-not-optimize-away.html)).

The built-in `#[bench]` is nightly-only, so a micro-benchmark on stable needs a harness crate. Timing a whole program doesn't need a harness crate: time the release binary from the command line. `nnethercote` lists Criterion and Divan for micro-benchmarks, Gungraun for instruction counts, and hyperfine for whole programs, without ranking them ([The Rust Performance Book: Benchmarking](https://nnethercote.github.io/perf-book/benchmarking.html)). No roster source chooses between Criterion and Divan, so this opinion doesn't either.

### Release profile

**In a workspace that ships a binary, set these two keys in the root manifest:**

```toml
[profile.release]
codegen-units = 1
lto = "fat"
```

Cargo's `release` profile defaults to `codegen-units = 16` and `lto = false`, which is thin LTO within each crate only ([The Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html#release)). Cargo reads profiles only from the workspace root, as [project-structure.md](project-structure.md#workspace-layout) says. In a library-only workspace, leave both keys out: they slow the release build, and there's no binary to benefit.

| Setting                     | Gain                                                                  | Cost                                                                   |
| --------------------------- | --------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `codegen-units = 1`         | Better code, and a smaller binary                                     | A slower build: 4.5 s to 9.7 s on `image` 0.24.1                       |
| `lto = "fat"`               | "can improve runtime speed by 10-20% or more", and shrinks the binary | Compile time                                                           |
| `-C target-cpu=native`      | Uses every instruction the build machine's CPU supports               | The binary might not run on another CPU                                |
| Profile-guided optimisation | "can improve runtime speed by 10% or more"                            | A training run on every build, which a user's `cargo install` can't do |

The rows are from `nnethercote` ([The Rust Performance Book: Build Configuration](https://nnethercote.github.io/perf-book/build-configuration.html)), and the `codegen-units` timing is from [Nicholas Nethercote: Back-end parallelism in the Rust compiler](https://nnethercote.github.io/2023/07/11/back-end-parallelism-in-the-rust-compiler.html). On 1.101.0, Cargo passes `-C codegen-units=1 -C lto=fat -C opt-level=3 -C strip=debuginfo` for this profile (editor's probe, 2026-12-26).

- **Leave `panic` at `"unwind"`.** The book's maximum-speed list includes `panic = "abort"`, but says it "might … increase runtime speed slightly", and aborting changes how a program fails. [error-handling.md: Panics](error-handling.md#panics) gives the rule.
- **Don't set `strip`.** Since 1.77, Cargo has stripped debug info from any profile that doesn't turn it on ([Rust Blog: Announcing Rust 1.77.0](https://blog.rust-lang.org/2024/03/21/Rust-1.77.0/)).
- **To keep local release builds fast, set the two keys only in CI,** with `CARGO_PROFILE_RELEASE_LTO` and `CARGO_PROFILE_RELEASE_CODEGEN_UNITS` ([Matthias Endler: Tips for Faster Rust CI Builds](https://corrode.dev/blog/tips-for-faster-ci-builds/)). The binary you ship is then the only one built with them.
- **For a binary that runs on other machines, detect CPU features at run time instead of setting `target-cpu`.** Put the body in a generic `#[inline(always)]` function, wrap it in a function with `#[target_feature(enable = "avx2")]`, and choose the wrapper with `is_x86_feature_detected!`, outside any hot loop. A plain loop over `chunks_exact_mut` often compiles to SIMD instructions with no intrinsics ([Tweede golf: SIMD in zlib-rs, part 1](https://tweedegolf.nl/en/blog/153/simd-in-zlib-rs-part-1-autovectorization-and-target-features/)).
- **For profile-guided optimisation, train on the workloads you ship for.** Build with `-Cprofile-generate`, run representative workloads, merge the profiles with `llvm-profdata` from the `llvm-tools-preview` component, and rebuild with `-Cprofile-use` and the same flags ([The rustc book: Profile-guided optimization](https://doc.rust-lang.org/rustc/profile-guided-optimization.html)). The training set decides the result: adding rustdoc's benchmarks to rustc's training cut rustdoc's mean wall time by 2.85% ([Nicholas Nethercote: How to speed up the Rust compiler in July 2026](https://nnethercote.github.io/2026/07/31/how-to-speed-up-the-rust-compiler-in-july-2026.html)).

### Profiling

**Profile a release build with line tables, never a `dev` build.** A release build runs 10 to 100 times faster ([The Rust Performance Book: Build Configuration](https://nnethercote.github.io/perf-book/build-configuration.html)). While you profile, add `debug = "line-tables-only"` to `[profile.release]` ([The Rust Performance Book: Profiling](https://nnethercote.github.io/perf-book/profiling.html)), and take it out afterwards: a profile with debug info on isn't stripped, so the line tables stay in the binary.

Use more than one profiler. `nnethercote` lists these, among others ([The Rust Performance Book: Profiling](https://nnethercote.github.io/perf-book/profiling.html)):

| Tool                     | Use it for                                                             | Platforms             |
| ------------------------ | ---------------------------------------------------------------------- | --------------------- |
| samply                   | Sampling CPU profiles, viewed in the Firefox Profiler                  | Linux, macOS, Windows |
| perf                     | Sampling with hardware counters                                        | Linux                 |
| Cachegrind and Callgrind | Instruction counts per function and line, for low-variance comparisons | Linux, some Unixes    |
| DHAT                     | Allocation hot spots, peak memory, and hot `memcpy` calls              | Linux, some Unixes    |
| dhat-rs                  | DHAT-style heap profiles, and tests that fail on heap growth           | All                   |
| heaptrack, bytehound     | Heap profiles                                                          | Linux                 |

- **Count allocations per instruction, not in total.** From rustc's experience, removing 10 allocations per million instructions can give about a 1% speed-up ([The Rust Performance Book: Heap Allocations](https://nnethercote.github.io/perf-book/heap-allocations.html)).
- **For frame-pointer unwinding, build with `RUSTFLAGS="-C force-frame-pointers=yes"`.** The prebuilt `std` has had frame pointers since 1.79 ([rust-lang/rust#122646](https://github.com/rust-lang/rust/pull/122646)).
- **Don't set `-C symbol-mangling-version=v0`.** v0 mangling has been the default since 1.97, and keeps generic arguments in the symbol ([Rust Blog: Announcing Rust 1.97.0](https://blog.rust-lang.org/2026/07/09/Rust-1.97.0/)). A profiler needs v0 support to show readable names, and `rustfilt` demangles v0 names for one that lacks it.
- **Expect no file and line in `std` frames.** The prebuilt `std` ships without debug info ([The Rust Performance Book: Profiling](https://nnethercote.github.io/perf-book/profiling.html)).

### Allocation and copying

**In a hot path, allocate less before you change anything else.** An allocation "typically involves acquiring a global lock", some bookkeeping, and possibly a system call, and a small one isn't necessarily cheaper than a large one ([The Rust Performance Book: Heap Allocations](https://nnethercote.github.io/perf-book/heap-allocations.html)).

- **Pre-size:** Call `Vec::with_capacity` or `reserve` when you know the length. Pushing 20 elements into an empty `Vec` allocates four times on Rust 1.101 ([The Rust Performance Book: Heap Allocations](https://nnethercote.github.io/perf-book/heap-allocations.html); editor's probe, 2026-12-26), though `std` guarantees no growth strategy ([`Vec`: Guarantees](https://doc.rust-lang.org/std/vec/struct.Vec.html#guarantees)).
- **Reuse:** Keep a working `Vec` or `String` outside the loop and `clear()` it. Use `clone_from` to reuse the destination's allocation ([The Rust Performance Book: Heap Allocations](https://nnethercote.github.io/perf-book/heap-allocations.html)).
- **Read lines into one buffer:** `BufRead::lines()` allocates a `String` per line. Call `read_line` and clear the buffer instead ([The Rust Performance Book: I/O](https://nnethercote.github.io/perf-book/io.html)).
- **Buffer and lock I/O:** `println!` locks stdout on every call, and a `File` is unbuffered. Wrap a locked handle in `BufWriter`, and call `flush()` yourself, because dropping a `BufWriter` ignores the error ([The Rust Performance Book: I/O](https://nnethercote.github.io/perf-book/io.html), [`BufWriter`](https://doc.rust-lang.org/std/io/struct.BufWriter.html)).
- **Box an immutable sequence:** A `Box<[T]>` is two words, and a `Vec<T>` three. `Vec::into_boxed_slice` drops excess capacity, which might reallocate ([The Rust Performance Book: Type Sizes](https://nnethercote.github.io/perf-book/type-sizes.html)).
- **Pass a large value to an `async fn` by reference:** A future stores its arguments, so it holds a moved value whole. On Rust 1.94, an `async fn` taking `[u8; 1024]` by value made a 2,080-byte future, and one taking `&mut [u8; 1024]` made a 40-byte future ([Tweede golf: Debloat your async Rust](https://tweedegolf.nl/en/blog/235/debloat-your-async-rust/)). The pedantic [`large_futures`](https://rust-lang.github.io/rust-clippy/stable/index.html#large_futures) lint reports a future over 16384 bytes.
- **Guard the size of a hot type:** A value over 128 bytes is copied with `memcpy`. Box an outsized enum variant, use smaller integer indices, and fail the build when a hot type grows ([The Rust Performance Book: Type Sizes](https://nnethercote.github.io/perf-book/type-sizes.html)).

Before, one `String` and one stdout lock per line:

```rust
use std::io;

fn main() -> io::Result<()> {
    for line in io::stdin().lines() {
        println!("{}", line?.len());
    }
    Ok(())
}
```

After, one buffer, one lock, and buffered output:

```rust
use std::io::{self, BufRead, BufWriter, Write};

fn main() -> io::Result<()> {
    let mut input = io::stdin().lock();
    let mut out = BufWriter::new(io::stdout().lock());
    let mut line = String::new();
    while input.read_line(&mut line)? != 0 {
        // Strip what `lines()` strips: one `\n` or `\r\n`.
        let text = line
            .strip_suffix('\n')
            .map_or(line.as_str(), |l| l.strip_suffix('\r').unwrap_or(l));
        writeln!(out, "{}", text.len())?;
        line.clear();
    }
    out.flush()
}
```

Guard a size with a `const` assertion. It needs no extra crate, because `size_of` is in the prelude. The example is a fragment: compiled alone, it warns that `Token` is never used ([`dead_code`](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#dead-code)).

```rust
#[derive(Clone, Copy)]
struct Token {
    start: u32,
    len: u32,
    kind: u8,
}

// Fails the build if a change grows the type.
const _: () = assert!(size_of::<Token>() <= 12);
```

Both programs pass `CARGO_BUILD_WARNINGS=deny cargo check` and `CARGO_BUILD_WARNINGS=deny cargo clippy` on 1.101.0 with `clippy::pedantic` on, as does the fragment inside a `main` that reads its fields (editor's probe, 2026-12-26).

**Clippy's `perf` group catches the known patterns.** It's warn-by-default, with 39 lints on 1.101, among them [`large_enum_variant`](https://rust-lang.github.io/rust-clippy/stable/index.html#large_enum_variant), [`box_collection`](https://rust-lang.github.io/rust-clippy/stable/index.html#box_collection), [`redundant_allocation`](https://rust-lang.github.io/rust-clippy/stable/index.html#redundant_allocation), [`slow_vector_initialization`](https://rust-lang.github.io/rust-clippy/stable/index.html#slow_vector_initialization), [`unnecessary_to_owned`](https://rust-lang.github.io/rust-clippy/stable/index.html#unnecessary_to_owned), [`unnecessary_box_pin`](https://rust-lang.github.io/rust-clippy/stable/index.html#unnecessary_box_pin), [`unbuffered_bytes`](https://rust-lang.github.io/rust-clippy/stable/index.html#unbuffered_bytes), and [`regex_creation_in_loops`](https://rust-lang.github.io/rust-clippy/stable/index.html#regex_creation_in_loops) ([Clippy Lints](https://rust-lang.github.io/rust-clippy/stable/index.html); counted with `cargo clippy -- -W help` on 1.101.0, 2026-12-26). Don't turn it off. A workspace that warns on `clippy::pedantic` also gets [`large_types_passed_by_value`](https://rust-lang.github.io/rust-clippy/stable/index.html#large_types_passed_by_value), [`trivially_copy_pass_by_ref`](https://rust-lang.github.io/rust-clippy/stable/index.html#trivially_copy_pass_by_ref), [`needless_pass_by_value`](https://rust-lang.github.io/rust-clippy/stable/index.html#needless_pass_by_value), [`inefficient_to_string`](https://rust-lang.github.io/rust-clippy/stable/index.html#inefficient_to_string), `large_futures`, and [`large_stack_arrays`](https://rust-lang.github.io/rust-clippy/stable/index.html#large_stack_arrays).

### Hashing and the global allocator

**Replace `HashMap`'s hasher only in a hot map whose keys an attacker can't choose, and use `rustc-hash`'s `FxHashMap` there.** `HashMap` uses SipHash 1-3 to resist HashDoS, and other algorithms are faster for small keys such as integers, without that protection ([`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html)). `nnethercote` recommends `FxHashMap`. In rustc, moving back from it to the default hasher cost 4% to 84% ([The Rust Performance Book: Hashing](https://nnethercote.github.io/perf-book/hashing.html)). List `std::collections::HashMap` and `HashSet` in `clippy.toml`'s `disallowed-types` only if every map in the workspace uses the faster hasher ([The Rust Performance Book: Linting](https://nnethercote.github.io/perf-book/linting.html)).

**Set a global allocator only in a binary, and only when a benchmark on your target platform shows a gain.** Alternative allocators have given "large improvements in runtime speed and large reductions in memory usage", varying by platform, at some cost in binary size and compile time. The book shows `mimalloc`, for many platforms, and `tikv-jemallocator`, for Linux and macOS ([The Rust Performance Book: Build Configuration](https://nnethercote.github.io/perf-book/build-configuration.html)). A program has one `#[global_allocator]`, so a library never sets it ([`std::alloc`](https://doc.rust-lang.org/std/alloc/index.html#the-global_allocator-attribute)).

| Crate               | Latest, 2026-12-18 | Advisories, [RustSec](https://rustsec.org/) 2026-12-18                                                      |
| ------------------- | ------------------ | ----------------------------------------------------------------------------------------------------------- |
| `rustc-hash`        | 2.1.5              | None                                                                                                        |
| `mimalloc`          | 0.1.52             | None open. [RUSTSEC-2022-0094](https://rustsec.org/advisories/RUSTSEC-2022-0094.html) was patched in 0.1.39 |
| `tikv-jemallocator` | 0.8.0              | None                                                                                                        |
| `dhat`, dhat-rs     | 0.3.3              | None                                                                                                        |

### Inlining and hints

**Add `#[inline]` only with a measurement, and measure again after.** The best candidates are very small functions or ones with a single call site, and the compiler will often inline those itself. The effect of an inline attribute is "unpredictable" ([The Rust Performance Book: Inlining](https://nnethercote.github.io/perf-book/inlining.html)). Since 1.75, rustc has also made small functions available for inlining across crates on its own ([rust-lang/rust#116505](https://github.com/rust-lang/rust/pull/116505)). `matklad` told library authors to "proactively add `#[inline]` to small non-generic functions" ([Alex Kladov: Inline In Rust](https://matklad.github.io/2021/07/09/inline-in-rust.html)), but because the effect is unpredictable, this opinion follows `nnethercote` and asks for a measurement each time.

**Mark the cold path, not the hot one.** Move rarely run code into a `#[cold]` function ([The Rust Performance Book: Inlining](https://nnethercote.github.io/perf-book/inlining.html)), or call `std::hint::cold_path()` in the branch.

**Add `#[optimize(size)]` or `#[optimize(speed)]` to a function only with a measurement, as for `#[inline]`.** Stable since 1.101, `size` is for a rarely called function in a program built for speed, and `speed` for a frequently called one in a program built for size. Both are hints whose "specific results are not guaranteed by the language", and neither has an effect at `opt-level = 0` ([Rust Blog: Announcing Rust 1.101.0](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/#per-function-configurable-optimizations)).

These stable items replace an older trick. For `format_into`, which replaces the `itoa` crate for integers, see [rust.md](rust.md#features-that-replace-an-older-idiom).

| Use                                                   | Release | Instead of                                                   | Source                                                                                  |
| ----------------------------------------------------- | ------- | ------------------------------------------------------------ | --------------------------------------------------------------------------------------- |
| `std::hint::assert_unchecked`                         | 1.81    | `if !cond { unreachable_unchecked() }`                       | [Rust Blog: Announcing Rust 1.81.0](https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/) |
| `std::hint::select_unpredictable`                     | 1.88    | An `if` that picks one of two values on unpredictable data   | [Rust Blog: Announcing Rust 1.88.0](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/) |
| `std::hint::cold_path`                                | 1.95    | A `#[cold]` helper called only to mark a branch              | [Rust Blog: Announcing Rust 1.95.0](https://blog.rust-lang.org/2026/04/16/Rust-1.95.0/) |
| `f32::algebraic_add`, and the other algebraic methods | 1.98    | A strict left-to-right float sum, which blocks vectorisation | [Rust Blog: Announcing Rust 1.98.0](https://blog.rust-lang.org/2026/08/20/Rust-1.98.0/) |

`select_unpredictable` takes both values as arguments, so it evaluates both regardless of the condition ([`std::hint::select_unpredictable`](https://doc.rust-lang.org/std/hint/fn.select_unpredictable.html)). Use it only where both values are safe and cheap to compute, never in place of `if x == 0 { 0 } else { 10 / x }`, which would then divide by zero. The algebraic methods are non-deterministic, because the compiler might optimise each call differently.

## Coming next

These aren't on stable 1.101 as of 2026-12-26, so don't use them yet:

- `std::hint::likely` and `unlikely` ([rust-lang/rust#151619](https://github.com/rust-lang/rust/issues/151619)).
- Portable SIMD, `std::simd` ([rust-lang/rust#86656](https://github.com/rust-lang/rust/issues/86656)). Until it lands, write a loop the compiler turns into SIMD instructions, or use runtime feature detection, as [Release profile](#release-profile) describes.
- `-Zbuild-std`, to build `std` with your own profile. Finishing its RFCs is a 2026 project goal ([Rust Project Goals: build-std](https://goals.rust-lang.org/2026/build-std.html)).
- `-Zprint-type-sizes`, which the book uses to find large types ([The Rust Performance Book: Type Sizes](https://nnethercote.github.io/perf-book/type-sizes.html)).

## Sources

- **`nnethercote`:** The Rust Performance Book on measuring, build configuration, profiling, heap allocations, I/O, type sizes, hashing, linting, and inlining, and the blog on codegen units and rustc's PGO training.
- **`matklad`:** benchmark duration and inputs, and proactive `#[inline]`.
- **`rust-docs`:** the Cargo Book on profiles, the rustc book on PGO, the standard library on `Vec`, `HashMap`, and the global allocator, and Clippy's lint list.
- **`rust-blog`:** the release announcements for 1.77, 1.81, 1.88, 1.95, 1.97, 1.98, and 1.101.
- **`tweede-golf`:** runtime CPU feature detection and automatic vectorisation in zlib-rs, and future size.
- **`corrode`:** the release profile set only in CI.
