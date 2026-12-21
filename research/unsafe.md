---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-11-29
sources: [anssi-rust, rust-docs]
---

# Unsafe: ANSSI's rules, the Clippy safety lints, and AddressSanitizer

`resolve-research` promoted most of this topic into [opinions/unsafe.md](../opinions/unsafe.md) on 2026-12-18: what `unsafe` promises, the module as the soundness boundary, `SAFETY` comments and `unsafe_op_in_unsafe_fn`, the raw-pointer and provenance APIs, FFI signatures and `cargo-careful`, and Miri. No template changed. On 2026-12-21, awesome-humans/rust#188 settled the workspace `unsafe_code` level in [opinions/security.md](../opinions/security.md#unsafe-code), from `anssi-rust`'s LANG-UNSAFE. Three parts are blocked, and each says what it's waiting for. The findings below are from the 2026-11-29 scan, and weren't checked again except where a date says so.

## ANSSI's rules on when to write `unsafe`, and on FFI

**Waiting for:** a ruling that `anssi-rust`'s scope covers `unsafe.md`. Its roster note in `AWESOME-HUMANS.md` reads "Citable for `security.md`", and asks for a `rust-docs` cross-check before an opinion rests on a rule. This topic cross-checked only LANG-UNSAFE-ENCP, which the opinion doesn't need, because the Reference and the Rustonomicon make the same point.

- **LANG-UNSAFE:** unsafe blocks "SHOULD be avoided, or MUST be justified" by FFI, hardware access at fixed addresses, or "a performance wall on a small portion of code". Otherwise [`#![forbid(unsafe_code)]`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-code) "must appear in the crate root" ([ANSSI: General information on `unsafe`](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html), changed 2026-03-25). The opinion would open with these three cases, and add the crate-root `forbid` to every crate with no `unsafe`. No template holds a crate root, so the rule would go in the opinion only.
- **A new abstraction as a fourth case** has no citable source. Only watch-list `ms-rust-guidelines` M-UNSAFE allows `unsafe` for "novel abstractions" ([Microsoft: Pragmatic Rust Guidelines, Universal](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html)).
- **FFI rules** ([ANSSI: Foreign Function Interface](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html)), the ones an opinion can apply mechanically:

| Rule                                 | Says                                                                                                                                                            |
| ------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FFI-SAFEWRAPPING (recommendation)    | Wrap the foreign library in a safe API                                                                                                                          |
| FFI-AUTOMATE (recommendation)        | Generate bindings with a tool such as `bindgen` or `cbindgen`                                                                                                   |
| FFI-CTYPE                            | Use only C-compatible types, such as primitive integers and floats, raw pointers, and `#[repr(C)]` structs, except for a type that's opaque to the foreign side |
| FFI-PFTYPE                           | For a platform-dependent C type such as `int` or `long`, use a portable alias such as `core::ffi::c_int`, unless the binding is generated for each platform     |
| FFI-CKNONROBUST and FFI-CK-PTR-VALID | Check foreign values and pointers before using them as Rust values                                                                                              |
| FFI-NOENUM                           | Don't accept a Rust `enum` from foreign code, whose discriminant could be invalid                                                                               |
| FFI-MEM-OWNER and FFI-MEM-NODROP     | Make ownership explicit, and pass no `Drop` type across the boundary                                                                                            |
| FFI-NOPANIC (recommendation)         | Don't let a panic cross the boundary                                                                                                                            |

The opinion states the 1.81 fact that a panic out of an `extern "C"` function aborts, but not FFI-NOPANIC's rule to catch it, which rests on ANSSI alone.

## The three Clippy safety lints

**Waiting for:** a roster source that turns the lints on. Only watch-list `ms-rust-guidelines` M-STATIC-VERIFICATION does ([Microsoft: Pragmatic Rust Guidelines, Correctness](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html)).

The proposal adds these to `[workspace.lints.clippy]` in `templates/Cargo.toml`. The Book supports the comments they check, and the opinion requires the comments without the lints. Groups and defaults are from `--explain` and a probe on 1.99.1 (2026-10-19):

| Lint                                                                                                                 | Group       | Default | Requires                                                                                    |
| -------------------------------------------------------------------------------------------------------------------- | ----------- | ------- | ------------------------------------------------------------------------------------------- |
| [`undocumented_unsafe_blocks`](https://rust-lang.github.io/rust-clippy/stable/index.html#undocumented_unsafe_blocks) | restriction | allow   | A `// SAFETY:` comment on every `unsafe` block and `unsafe impl`                            |
| [`unnecessary_safety_comment`](https://rust-lang.github.io/rust-clippy/stable/index.html#unnecessary_safety_comment) | restriction | allow   | No `// SAFETY:` comment on safe code, so comments don't outlive the `unsafe` they explained |
| [`unnecessary_safety_doc`](https://rust-lang.github.io/rust-clippy/stable/index.html#unnecessary_safety_doc)         | restriction | allow   | No `# Safety` section on a safe public function                                             |

`undocumented_unsafe_blocks` reports nothing in a crate without `unsafe`. The two `unnecessary_safety_*` lints report a `// SAFETY:` comment or a `# Safety` section on safe code in any crate (editor's probe on 1.99.1, 2026-11-14), so check the workspace under `CARGO_BUILD_WARNINGS=deny` before adding them.

## Running AddressSanitizer in CI

**Waiting for:** a roster source that says when to run a sanitizer on `unsafe` code.

The opinion states the reference fact: `x86_64-unknown-linux-gnuasan`, a Tier 2 target, runs AddressSanitizer on stable, and a probe on 1.100.0 (2026-12-18) caught a heap overflow with it. Whether every crate with `unsafe`, or only one with FFI, should run it in CI is a choice no roster source makes yet. `x86_64-unknown-linux-gnumsan` and `x86_64-unknown-linux-gnutsan` are listed by rustup on 1.100.0 but weren't probed.

## Dropped at promotion

Recorded so a later topic doesn't stage them again:

- **Keeping Miri's default aliasing model** rested on the Miri README alone. The opinion's Coming next note gives the reference fact that Stacked Borrows is still the default.
- **The `0..16` seed range** was the editor's choice. The opinion uses `-Zmiri-many-seeds` with its default range.
- **Leaving out `multiple_unsafe_ops_per_block`** was the editor's judgement. The lint is allow by default, so the opinion needs no rule for it.
- **ANSSI's leak rules,** MEM-FORGET and MEM-LEAK, belong to the security topic. [opinions/security.md: Untrusted input](../opinions/security.md#untrusted-input) takes both for the crates that parse untrusted input or run privileged.
- **`cargo-geiger`** has no roster source that says how to use it.
- **The Rust Project Goals statuses** in the Coming next table cite an unvetted site. The opinion cites the tracking issues instead, and leaves out BorrowSanitizer, which only a goal page supports.
