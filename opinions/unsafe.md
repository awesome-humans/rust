---
targets: [rust-1.100, edition-2024]
last-reviewed: 2026-12-21
sources:
  [
    corrode,
    house:simon-mckenna,
    matklad,
    ralf-jung,
    rust-blog,
    rust-docs,
    tweede-golf,
  ]
---

# Unsafe

Keep each `unsafe` block small, inside one module whose safe API no safe caller can misuse, explain every `unsafe` in a `SAFETY` comment, and run the module's tests under Miri. A crate that has no `unsafe` needs none of this.

## Opinions

### What `unsafe` promises

**Write `unsafe` only where you can show that no safe caller can cause undefined behaviour.** The Reference defines the keyword in two directions. `unsafe fn`, `unsafe trait`, and `unsafe static` create an obligation that callers or implementers must meet. `unsafe {}`, `unsafe impl`, `unsafe extern`, and `#[unsafe(attr)]` assert that an obligation defined elsewhere is met. An unsafe block states "that all relevant proof obligations of functions or operations called inside the block have been discharged" ([The Rust Reference: The `unsafe` keyword](https://doc.rust-lang.org/reference/unsafe-keyword.html)).

`unsafe` doesn't permit undefined behaviour. Code that "can be misused by safe code to exhibit undefined behavior" is unsound, and the Reference's list of undefined behaviour "is not exhaustive" ([The Rust Reference: Behavior considered undefined](https://doc.rust-lang.org/reference/behavior-considered-undefined.html#r-undefined.soundness)). Read [the Rustonomicon](https://doc.rust-lang.org/nomicon/) before you write `unsafe`, as the Reference asks.

`ralf-jung` splits a type's invariants in two ([Ralf Jung: Two Kinds of Invariants: Safety and Validity](https://www.ralfj.de/blog/2018/08/22/two-kinds-of-invariants.html)):

- **The validity invariant** is what the compiler assumes for optimisation, such as a `bool` being 0 or 1. "Unsafe code must always uphold validity invariants."
- **The safety invariant** is what safe code may assume, such as `Vec`'s first `len` elements being initialised. "Unsafe code only has to uphold safety invariants at the boundaries to safe code."

That split is why a `&mut T` to a half-built value can be fine inside a module, and unsound once it escapes.

### The module is the soundness boundary

**Put each `unsafe` block in a module that keeps the invariant it relies on in a private field, and make the module's safe API sound for every safe caller.** The Book says to "keep unsafe blocks small" and to wrap them in a safe abstraction ([The Rust Programming Language: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)). A block's soundness can depend on state that safe code in the same module changes. Setting `Vec`'s `len` in safe code breaks the unsafe code that reads it. So `unsafe` "pollutes a whole module", and privacy at the module boundary contains it ([The Rustonomicon: Working with Unsafe](https://doc.rust-lang.org/nomicon/working-with-unsafe.html)). `matklad` reaches the same rule from code review: "correctness of two `unsafe` blocks in isolation does not guarantee that they together are correct!" He concludes that "the boundary for unsafe code is a module" ([Alex Kladov: Unsafe as a Human-Assisted Type System](https://matklad.github.io/2019/07/25/unsafe-as-a-type-system.html)).

```rust
//! A non-empty vector whose invariant lives in one module.

pub use non_empty::NonEmpty;

mod non_empty {
    /// A vector with at least one element.
    pub struct NonEmpty<T> {
        // Invariant: `items` is never empty. Only this module can touch the field.
        items: Vec<T>,
    }

    impl<T> NonEmpty<T> {
        /// Creates a vector holding `first`.
        pub fn new(first: T) -> Self {
            Self { items: vec![first] }
        }

        /// Appends an element.
        pub fn push(&mut self, item: T) {
            self.items.push(item);
        }

        /// Returns the first element, without an `Option`.
        #[must_use]
        pub fn first(&self) -> &T {
            // SAFETY: `items` is never empty, so index 0 is in bounds.
            unsafe { self.items.get_unchecked(0) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NonEmpty;

    #[test]
    fn first_survives_push() {
        let mut v = NonEmpty::new(String::from("a"));
        v.push(String::from("b"));
        assert_eq!(v.first(), "a");
    }
}
```

<!-- Verified: as `src/lib.rs` of a library crate with the lints in templates/Cargo.toml and `clippy::pedantic`, passes `CARGO_BUILD_WARNINGS=deny cargo check --all-targets` and `cargo clippy --all-targets` on 1.100.0, and `cargo +nightly miri test` on nightly 2026-10-18 (2026-12-18) -->

A `pub` field, or a `pub fn` that removes elements, would make `first` unsound without changing the `unsafe` line. That's why a review of `unsafe` code reads the whole module, not the diff. For a wrapper around a file descriptor, [api-design.md: Signatures and types](api-design.md#signatures-and-types) says which owned and borrowed types it takes.

/// house | simon-mckenna

**House:** Forbid `unsafe` in every crate except the one that holds such a module. Set [`unsafe_code`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-code) to `forbid` in `[workspace.lints.rust]`, as [templates/Cargo.toml](../templates/Cargo.toml) does. In the crate that needs `unsafe`, replace `[lints] workspace = true` with a copy of every `[workspace.lints.*]` table, change `unsafe_code` to `deny` in the copy, and put `#[expect(unsafe_code, reason = "…")]` on the module, with the invariant it relies on as the reason:

```toml
# crates/<name>/Cargo.toml: the workspace's lint tables, copied, with this one key changed.
[lints.rust]
unsafe_code = "deny"
```

Nothing can lift a `forbid`. Under it, a module's `#[expect(unsafe_code, …)]` is error [E0453](https://doc.rust-lang.org/error_codes/E0453.html), and Cargo rejects a `[lints.rust]` table beside `[lints] workspace = true`, so the crate has to keep its own copy of the lints, which can fall behind the workspace's. That's the cost of `forbid` everywhere else, the level ANSSI's [LANG-UNSAFE](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE) puts in every crate root without `unsafe`. Inside the one crate, `unsafe` outside the module is still an error, and the `expect` warns once the module stops needing `unsafe`.

<!-- Verified: on Cargo 1.100.1 (2026-12-21), with a workspace `forbid`, the crate's `deny` and a module's `expect` pass `CARGO_BUILD_WARNINGS=deny cargo clippy --all-targets`. The same `expect` under the inherited `forbid` is E0453, an `unsafe` block outside the module fails, the `expect` warns once the module has no `unsafe`, and the crate's `[lints]` table keeps `missing_lints_inheritance` quiet -->

///

- **Don't trust safe code you don't control.** `BTreeMap` must stay sound when an `Ord` implementation misbehaves, because a safe trait implementation can't be relied on for memory safety ([The Rustonomicon: How Safe and Unsafe Interact](https://doc.rust-lang.org/nomicon/safe-unsafe-meaning.html)). The same applies to `Clone`, `Drop`, `Deref`, and any closure the module calls.

### Documenting `unsafe`

**Write a `// SAFETY:` comment on every `unsafe` block and `unsafe impl`, saying how each obligation is met.** Write a `# Safety` section on every public `unsafe fn` and `unsafe trait`, saying what the caller must do. The Book calls it idiomatic to write a comment "starting with SAFETY" in both places ([The Rust Programming Language: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)). [`clippy::missing_safety_doc`](https://rust-lang.github.io/rust-clippy/stable/index.html#missing_safety_doc), in the `style` group, warns by default about a public `unsafe fn` or `unsafe trait` with no `# Safety` section. [api-design.md: Documentation and lints](api-design.md#documentation-and-lints) lists it with the other lints that check a library's documentation, and the other sections a public function needs.

<!-- Verified: in a library crate on 1.100.0, `missing_safety_doc` warns about both a documented `pub unsafe fn` and a documented `pub unsafe trait` with no `# Safety` section (2026-12-20) -->

**Keep an `unsafe fn` body safe by default.** Put each unsafe operation in an `unsafe fn` inside an explicit `unsafe {}` block, with a `// SAFETY:` comment on the block. One block can hold several operations. On edition 2024, [`unsafe_op_in_unsafe_fn`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-op-in-unsafe-fn) "now warns by default", because an `unsafe fn` keyword that also unlocked its whole body was "too risky without explicit unsafe blocks" ([Rust Edition Guide: `unsafe_op_in_unsafe_fn` warning](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html)). Under `CARGO_BUILD_WARNINGS=deny`, which [rust.md](rust.md) sets in CI, the warning is an error, so an edition 2024 crate needs no configuration for it.

```rust
/// Reads the `u16` at the start of `bytes`, in native byte order.
///
/// # Safety
///
/// `bytes` must hold at least two bytes.
#[must_use]
pub unsafe fn read_u16_unchecked(bytes: &[u8]) -> u16 {
    // SAFETY: the caller guarantees two readable bytes, and `read_unaligned` accepts any
    // alignment.
    unsafe { bytes.as_ptr().cast::<u16>().read_unaligned() }
}
```

<!-- Verified: in a library crate beside the packed-field example below, with the lints in templates/Cargo.toml and `clippy::pedantic`, passes `CARGO_BUILD_WARNINGS=deny cargo check --all-targets` and `cargo clippy --all-targets` on 1.100.0, and its tests pass `cargo +nightly miri test` on nightly 2026-10-18. Without the inner block, 1.100.0 reports E0133 as a warning (2026-12-18) -->

### Raw pointers, provenance, and uninitialized memory

**Use the stable API that replaces each older idiom:**

| Use                                                            | Since | Instead of                                                       |
| -------------------------------------------------------------- | ----- | ---------------------------------------------------------------- |
| `&raw const x` and `&raw mut x`                                | 1.82  | `addr_of!`, or `&x as *const _`, which creates a reference first |
| `unsafe extern "C" { … }`, with `safe fn` items                | 1.82  | A bare `extern` block, an error on edition 2024                  |
| `#[unsafe(no_mangle)]` and `#[unsafe(export_name)]`            | 1.82  | The unmarked attributes, an error on edition 2024                |
| `ptr.with_addr`, `map_addr`, and `addr`                        | 1.84  | `ptr as usize` and back, which loses provenance                  |
| `ptr::without_provenance` and `ptr::dangling`                  | 1.84  | `addr as *const T` for a sentinel or a dangling pointer          |
| `[MaybeUninit<T>]::assume_init_ref` and `write_copy_of_slice`  | 1.93  | Casting a `&[MaybeUninit<T>]` to `&[T]` by hand                  |
| `mem::conjure_zst` for a value of an inhabited zero-sized type | 1.100 | Transmuting `()`, or `MaybeUninit::uninit().assume_init()`       |

([Rust Blog: Announcing Rust 1.82.0](https://blog.rust-lang.org/2024/10/17/Rust-1.82.0/), [Announcing Rust 1.84.0](https://blog.rust-lang.org/2025/01/09/Rust-1.84.0/), [Rust Release Notes: Version 1.93.0](https://doc.rust-lang.org/releases.html#version-1930-2026-01-22), [Rust Blog: Announcing Rust 1.100.0](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/#conjuring-zero-sized-types))

`&raw const` takes a pointer to a field without making a reference, which a `#[repr(packed)]` field needs. `&header.len as *const u32` fails with [E0793](https://doc.rust-lang.org/error_codes/E0793.html), "reference to field of packed struct is unaligned":

```rust
/// A wire header with no padding.
#[repr(C, packed)]
pub struct Header {
    pub tag: u8,
    pub len: u32,
}

/// Returns a pointer to `len`, which may be unaligned.
#[must_use]
pub fn len_ptr(header: &Header) -> *const u32 {
    &raw const header.len
}
```

- **Keep provenance with the strict provenance methods.** The `std::ptr` documentation calls them "a set of APIs designed to make working with provenance more explicit", "intended as substitutes for casting a pointer to an integer and back". It says "most code needs no changes to conform" ([`std::ptr`: Strict Provenance](https://doc.rust-lang.org/std/ptr/index.html#strict-provenance)). Code that must turn an integer into a pointer uses `expose_provenance` and `with_exposed_provenance`. Miri can't fully check that direction: it "will necessarily miss some bugs as those operations are not efficiently and accurately implementable in a sanitizer" ([rust-lang/miri: README](https://github.com/rust-lang/miri)).
- **Use `mem::conjure_zst` only for an inhabited type.** The 1.100 announcement calls it "the dedicated way to create a value of a zero-sized type when you know that doing so is safe to do". It's unsafe because an API can rely on a zero-sized token being impossible to construct, and its `# Safety` section requires an inhabited type, so conjuring `!` or a zero-variant enum is unsound ([`std::mem::conjure_zst`](https://doc.rust-lang.org/std/mem/fn.conjure_zst.html)).
- **Use `UnsafeCell::as_ref_unchecked` and `as_mut_unchecked`** for a `&T` or a `&mut T` to a cell's contents, instead of dereferencing the raw pointer `get` returns, and `UnsafeCell::replace` to swap the value out. All three are stable since 1.100, and each states its aliasing precondition in a `# Safety` section ([`std::cell::UnsafeCell`](https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html)).

The compiler catches some of these mistakes itself ([Rust Release Notes](https://doc.rust-lang.org/releases.html)). [`dangerous_implicit_autorefs`](https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html#dangerous-implicit-autorefs) denies an implicit reference through a raw-pointer dereference since 1.89, [`integer_to_ptr_transmutes`](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#integer-to-ptr-transmutes) warns about `transmute::<usize, *const T>` since 1.91, and [`static_mut_refs`](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#static-mut-refs) denies a reference to a `static mut` on edition 2024. Since 1.98, [`unsafe_code`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-code) fires on every unsafe attribute.

<!-- Verified: `&raw const` example passes `CARGO_BUILD_WARNINGS=deny cargo clippy --all-targets` under `clippy::pedantic` on 1.100.0, and the `&header.len as *const u32` form fails with E0793 (2026-12-18). `conjure_zst` and the three `UnsafeCell` methods pass `CARGO_BUILD_WARNINGS=deny cargo clippy` under `clippy::pedantic` on 1.100.0, and 1.99.1 rejects them with E0658 (2026-12-18). -->

### FFI

**Declare a foreign function with C types, such as a pointer and a length, and wrap it in a safe Rust function that takes a slice.** A slice has no C equivalent, so `&[u8]` in an `unsafe extern` block triggers [`improper_ctypes`](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#improper-ctypes), which warns by default. `tweede-golf`'s bzip2 port shows the gain of the slice on the Rust side. Its c2rust output is "full of unsafe", and changing a pointer argument to a slice removed every `unsafe` from one function ([Tweede golf: Translating bzip2 with c2rust](https://tweedegolf.nl/en/blog/151/translating-bzip2-with-c2rust/)).

```rust
use core::ffi::c_uint;

unsafe extern "C" {
    /// Returns the CRC-32 of the `len` bytes at `data`.
    fn crc32(data: *const u8, len: usize) -> c_uint;
}

/// Returns the CRC-32 of `data`.
#[must_use]
pub fn crc(data: &[u8]) -> u32 {
    // SAFETY: `data` points to `data.len()` readable bytes, and `crc32` only reads them.
    unsafe { crc32(data.as_ptr(), data.len()) }
}
```

<!-- Verified: passes `CARGO_BUILD_WARNINGS=deny cargo check` and `cargo clippy` under `clippy::pedantic` on 1.100.0. Declaring `fn crc32(data: &[u8]) -> c_uint` instead warns with `improper_ctypes`: "`extern` block uses type `[u8]`, which is not FFI-safe", and "slices have no C equivalent" (2026-12-19) -->

Mark an item `safe fn` in its `unsafe extern` block only when no argument can make it unsound.

- **Expect a panic at the boundary to abort.** Since 1.81, a panic that unwinds out of an `extern "C"` function aborts the process instead of being undefined behaviour ([Rust Release Notes: Version 1.81.0](https://doc.rust-lang.org/releases.html#version-1810-2024-09-05)).
- **Test FFI code with `cargo-careful`,** because Miri can't call foreign code. It runs the tests against a `std` built with debug assertions. It's "much faster than executing your program in Miri" and "fully FFI-compatible", though it misses much of what Miri catches ([Ralf Jung: cargo careful](https://www.ralfj.de/blog/2022/09/26/cargo-careful.html)). It needs a nightly toolchain.

### Testing with Miri

**Run `cargo miri test` in CI on every crate that has `unsafe`.** "Miri is an Undefined Behavior testing tool for Rust", and it aims to "find all de-facto Undefined Behavior in deterministic Rust programs" ([Ralf Jung: What's "new" in Miri](https://www.ralfj.de/blog/2025/12/22/miri.html)). The Book recommends it ([The Rust Programming Language: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)), and `corrode` recommends it for production hardening ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)). `tweede-golf` found it "extremely helpful to confirm the correctness of our code" in the bzip2 port.

Miri ships only as a nightly component. It's a tool, and the code it tests stays on stable, so install nightly only in the CI jobs that run Miri and [`cargo-careful`](#ffi). The README's CI steps ([rust-lang/miri: README](https://github.com/rust-lang/miri)):

```sh
rustup toolchain install nightly --component miri
rustup override set nightly
cargo miri setup
cargo miri test
```

- **Give Miri tests to run.** Miri checks only the executions the tests reach, so a module with no tests passes having checked nothing.
- **Set `MIRIFLAGS="-Zmiri-many-seeds"` for concurrent code.** `ralf-jung` says the flag makes Miri "randomly explore multiple possible executions" (2025-12-22, above). Without a range, it runs seeds `0..64`.
- **Mark a test that Miri can't run with `#[cfg_attr(miri, ignore)]`,** such as one that uses the network or calls foreign code. The README shows the attribute, "to ignore test cases that fail under Miri because they do things Miri does not support".
- **Don't read a pass as a proof.** "There might always be more executions that Miri did not find yet" (`ralf-jung`, 2025-12-22, above), and "Miri fundamentally cannot ensure that your code is sound" (README). When Miri reports undefined behaviour, find the code at fault. A test that breaks an `unsafe fn`'s documented precondition is itself the bug, and the API is unsound only if safe code can trigger the report.

## Coming next

These are unstable on nightly as of 2026-12-18, so don't use them yet:

- **Unsafe fields,** RFC 3458, partly implemented behind `unsafe_fields` ([rust-lang/rust#132922](https://github.com/rust-lang/rust/issues/132922)). It would let `NonEmpty`'s invariant live on the field. Once it's stable, the `# Safety` and `// SAFETY:` rules extend to unsafe field access, and `missing_safety_doc` already supports them ([rust-lang/rust-clippy#16767](https://github.com/rust-lang/rust-clippy/pull/16767)).
- **A normative aliasing model.** The Reference says "The exact aliasing rules are not determined yet". Tree Borrows was published at PLDI 2025 ([Ralf Jung: The Tree Borrows paper is finally published](https://www.ralfj.de/blog/2025/07/07/tree-borrows-paper.html)), but neither the Reference nor Miri's default has adopted it: Miri still checks Stacked Borrows unless you pass `-Zmiri-tree-borrows`.
- **The sanitizer flag.** `-Zsanitizer` is nightly-only: 1.100.0 rejects `-Zsanitizer=address`, and has no `-C sanitizer` option. The stabilisation pull request for AddressSanitizer and LeakSanitizer is open ([rust-lang/rust#123617](https://github.com/rust-lang/rust/pull/123617)), and MemorySanitizer and ThreadSanitizer are tracked in [rust-lang/rust#123615](https://github.com/rust-lang/rust/issues/123615). On stable, AddressSanitizer is available only through `x86_64-unknown-linux-gnuasan`, a Tier 2 target that ships an instrumented `std` "without requiring nightly features" ([The rustc book: x86_64-unknown-linux-gnuasan](https://doc.rust-lang.org/rustc/platform-support/x86_64-unknown-linux-gnuasan.html)). This opinion doesn't recommend it until a source says when to run it.
- **Unsafe binders,** which are experimental ([rust-lang/rust#130516](https://github.com/rust-lang/rust/issues/130516)).

<!-- Verified: 1.100.0 rejects `-Zsanitizer=address` with "the option `Z` is only accepted on the nightly compiler", `-Csanitizer=address` with "unknown codegen option: `sanitizer`", and `rustc -C help` lists no sanitizer option (2026-12-18) -->

<!-- Verified: on 1.100.0, `cargo test --target x86_64-unknown-linux-gnuasan` fails a test that reads one byte past a three-byte `Vec` with "AddressSanitizer: heap-buffer-overflow", and the same test passes on `x86_64-unknown-linux-gnu`. `rustup target list` on 1.100.0 also lists `x86_64-unknown-linux-gnumsan` and `x86_64-unknown-linux-gnutsan`, which weren't probed (2026-12-18) -->

## Sources

- **`rust-docs`:** the Reference on the `unsafe` keyword and soundness, the Rustonomicon on the module boundary and untrusted safe code, and the Book on `SAFETY` comments, small blocks, and Miri. The Edition Guide on `unsafe_op_in_unsafe_fn`, the `std` documentation on strict provenance, `conjure_zst`, and `UnsafeCell`, the release notes, and Clippy's lint list.
- **`ralf-jung`:** validity and safety invariants, Miri and many seeds, `cargo-careful`, and Tree Borrows.
- **`matklad`:** the module as the boundary for `unsafe`.
- **`rust-blog`:** the raw-pointer and provenance APIs in the 1.82, 1.84, and 1.100 announcements.
- **`corrode`:** Miri for production hardening.
- **`tweede-golf`:** safe types at the FFI boundary, and Miri in the bzip2 port.
