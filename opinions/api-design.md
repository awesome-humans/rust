---
targets: [rust-1.101, edition-2024]
last-reviewed: 2026-12-26
sources: [burntsushi, corrode, matklad, predrag, rust-blog, rust-docs]
---

# API design

Design a library's public API so you can add to it in a minor release: follow the Cargo Book's SemVer rules, mark a new public type `#[non_exhaustive]` and seal a new public trait, put concrete types in signatures, and document every public item. These rules apply to a crate under `libs/`, which makes a SemVer promise, as [project-structure.md](project-structure.md#workspace-layout) says.

## Opinions

### What counts as a breaking change

**Treat [The Cargo Book: SemVer Compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) as the rule book, and make a major release for every change it classes as major.** These are its less obvious rows:

| Change                                                                                    | Class             | Cargo Book anchor                                                                                                                          |
| ----------------------------------------------------------------------------------------- | ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Add a public field when no private field or `#[non_exhaustive]` exists                    | Major             | [`struct-add-public-field-when-no-private`](https://doc.rust-lang.org/cargo/reference/semver.html#struct-add-public-field-when-no-private) |
| Add a private field when all fields are public and there's no `#[non_exhaustive]`         | Major             | [`struct-add-private-field-when-public`](https://doc.rust-lang.org/cargo/reference/semver.html#struct-add-private-field-when-public)       |
| Add or remove a private field when one already exists, keeping every public field's index | Minor             | [`struct-private-fields-with-private`](https://doc.rust-lang.org/cargo/reference/semver.html#struct-private-fields-with-private)           |
| Add an enum variant without `#[non_exhaustive]`                                           | Major             | [`enum-variant-new`](https://doc.rust-lang.org/cargo/reference/semver.html#enum-variant-new)                                               |
| Add `#[non_exhaustive]` to an existing type with no private fields                        | Major             | [`attr-adding-non-exhaustive`](https://doc.rust-lang.org/cargo/reference/semver.html#attr-adding-non-exhaustive)                           |
| Add a non-defaulted trait item                                                            | Major             | [`trait-new-item-no-default`](https://doc.rust-lang.org/cargo/reference/semver.html#trait-new-item-no-default)                             |
| Add a defaulted trait item                                                                | Possibly breaking | [`trait-new-default-item`](https://doc.rust-lang.org/cargo/reference/semver.html#trait-new-default-item)                                   |
| Add any inherent item                                                                     | Possibly breaking | [`impl-item-new`](https://doc.rust-lang.org/cargo/reference/semver.html#impl-item-new)                                                     |
| Capture more generic parameters in a return-position `impl Trait`                         | Major             | [`generic-rpit-capture`](https://doc.rust-lang.org/cargo/reference/semver.html#generic-rpit-capture)                                       |
| Change the minimum Rust version                                                           | Possibly breaking | [`env-new-rust`](https://doc.rust-lang.org/cargo/reference/semver.html#env-new-rust)                                                       |
| Remove a Cargo feature                                                                    | Major             | [`cargo-feature-remove`](https://doc.rust-lang.org/cargo/reference/semver.html#cargo-feature-remove)                                       |
| Remove an optional dependency                                                             | Possibly breaking | [`cargo-remove-opt-dep`](https://doc.rust-lang.org/cargo/reference/semver.html#cargo-remove-opt-dep)                                       |

<!-- Verified: a `#[non_exhaustive]` struct with only public fields gained a public and a private field, and a second crate's field reads and `S { a, .. }` patterns still compiled, on rustc 1.100.0 (2026-12-19) -->

From 1.0, a change in `x` of `x.y.z` is major and a change in `y` is minor. Before 1.0, Cargo's default caret matching, which a plain version in `[dependencies]` uses, shifts that rule one place right: in `0.y.z`, a change in `y` is major and a change in `z` is minor. In `0.0.z`, every release is major. A requirement of `0.0.3` matches only 0.0.3, so callers don't get 0.0.4 until they change it ([The Cargo Book: Caret requirements](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#caret-requirements)).

- **In a tuple struct with a public field, add or remove a private field only after the last public one.** In one with fields but none public, any position is minor. A field before a public field shifts its index: `pub struct Tuple(pub u8, u8)` to `Tuple(u8, pub u8, u8)` breaks every caller's `.0` with [E0616](https://doc.rust-lang.org/error_codes/E0616.html), so that change is major.
  <!-- Verified: the change above failed a second crate's `.0` with E0616, and `pub struct Foo(u8)` to `Foo(u8, u16)` broke nothing, because a caller can't name its fields or write `Foo(..)` (E0603), while `pub struct Foo()` to `Foo(u8)` broke a caller's `Foo()` with E0603, on rustc 1.100.0 (2026-12-19) -->
- **Treat a change that removes `Send` or `Sync` from a public type as major, even when only a private field changed.** A type made only of `Send` or `Sync` types is itself `Send` or `Sync` ([The Rustonomicon: Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)). So changing a private field from `String` to `Rc<str>` makes the public struct neither, and that breaks every caller that sends it to another thread ([Predrag Gruevski: Toward fearless cargo update](https://predr.ag/blog/toward-fearless-cargo-update/)). The Cargo Book's table doesn't name this case.
- **Add a public item in a minor release.** A new item can collide with a downstream glob import, so it's technically breaking, but RFC 1105 says "all major changes are breaking, but not all breaking changes are major", and the user can fix this one locally ([Predrag Gruevski: Some Rust breaking changes don't require a major version](https://predr.ag/blog/some-rust-breaking-changes-do-not-require-major-version/), [RFC 1105: API evolution](https://rust-lang.github.io/rfcs/1105-api-evolution.html)).
- **Raise `rust-version` only in a minor release,** under the library policy in [project-structure.md](project-structure.md#toolchain-and-rust-version).

### Cargo features

**Make every feature additive, and name each optional dependency with `dep:` in the feature that enables it.** The Cargo Book: "enabling a feature should not disable functionality, and it should usually be safe to enable any combination of features" ([The Cargo Book: Features](https://doc.rust-lang.org/cargo/reference/features.html)).

- **For `no_std`, add a `std` feature that enables `std`,** not a `no_std` feature that disables it.
- **In a minor release, don't remove a feature, move public code behind one, or remove a feature from another feature's list** (Cargo Book, above).
- **Add `dep:` when you first publish an optional dependency.** It removes the implicit feature that Cargo otherwise creates for the dependency, which keeps the dependency an internal detail. Adding it to a published crate removes that feature: `max_performance = ["dep:rayon"]` "is quietly removing the `rayon` feature", which is a major change ([Predrag Gruevski: Breakage! in the Cargo.toml](https://predr.ag/blog/breakage-in-the-cargo-toml-how-rust-package-features-work/)).

### `#[non_exhaustive]` and private fields

**Mark a public struct or enum `#[non_exhaustive]` when you introduce it, unless its set is closed, and mark each variant that may gain fields too, unit variants included.** The Cargo Book says to mark "structs, enums, and enum variants" "when first introducing them, rather than adding `#[non_exhaustive]` later on", because adding it later is a major change (Cargo Book: SemVer Compatibility, above). `corrode` gives the exception: "If the set of possibilities really is closed, exhaustive matching gives users a useful guarantee", and the test before you publish one is "am I willing to uphold this guarantee forever?" ([Matthias Endler: Local Reasoning in Rust](https://corrode.dev/blog/local-reasoning-in-rust/)).

- **For an open-ended set of codes, such as HTTP status, use an opaque struct with associated constants,** not an enum (Local Reasoning in Rust, above).
- **The enum's attribute covers only new variants.** Downstream code can still build `E::V { x: 1 }` from a `#[non_exhaustive]` enum, so adding a field to `V` breaks it with [E0063](https://doc.rust-lang.org/error_codes/E0063.html). `#[non_exhaustive]` on the variant itself makes that literal fail with [E0639](https://doc.rust-lang.org/error_codes/E0639.html) from the start, so the field can grow in a minor release. On a unit variant, `E::V` fails with [E0603](https://doc.rust-lang.org/error_codes/E0603.html) in an expression or a pattern, so callers match it as `E::V { .. }`.
  <!-- Verified: both errors from a second crate, on rustc 1.100.0 (2026-12-19). A unit variant that gained a field broke `E::V` with E0533, and a `#[non_exhaustive]` one failed `E::V` with E0603 while `E::V { .. }` still matched after it gained a field, on rustc 1.100.0 (2026-12-19) -->
- **A struct that already has a private field needs no attribute.** Downstream code can't build it with a literal either, and you can add fields in a minor release.
- **`#[non_exhaustive]` acts only across a crate boundary.** Inside the crate, matches and struct literals work as before. Outside it, a caller can't build the type with a literal, so it goes through your constructor ([Matthias Endler: Patterns for Defensive Programming in Rust](https://corrode.dev/blog/defensive-programming/)).

**A public options struct can't take both `#[non_exhaustive]` and `..Default::default()`.** For a function with many optional parameters, `corrode` takes an options struct with `Default`, and keeps a builder for "when construction requires validation or conversion" ([Matthias Endler: We Have Named Arguments at Home](https://corrode.dev/blog/named-arguments-at-home/)). Its call form, `Options { retry: true, ..Default::default() }`, fails with [E0639](https://doc.rust-lang.org/error_codes/E0639.html) in another crate once the struct is `#[non_exhaustive]`, because such a struct "cannot be constructed using struct literal syntax, including functional update syntax" (Cargo Book: SemVer Compatibility, above). Without the attribute, every field you add is a major change. Struct-update syntax still works inside your own crate.

<!-- Verified: `Options { retry: true, ..Default::default() }` failed with E0639 from a second crate, on rustc 1.100.0 (2026-12-18) -->

### Sealed traits

**Seal a public trait unless downstream code must implement it.** Adding a required item to an unsealed trait is major, and adding a defaulted one is possibly breaking (Cargo Book: SemVer Compatibility, above). Use the supertrait seal: the trait requires a supertrait in a private module, so downstream code can call its methods but can't implement it ([Predrag Gruevski: A definitive guide to sealed traits in Rust](https://predr.ag/blog/definitive-guide-to-sealed-traits-in-rust/)).

```rust
mod private {
    pub trait Sealed {}
}

/// A shape this crate can measure.
pub trait Shape: private::Sealed {
    /// The area, in square metres.
    fn area(&self) -> f64;
}

/// A square.
#[derive(Debug, Clone, Copy)]
pub struct Square(pub f64);

impl private::Sealed for Square {}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}
```

<!-- Verified: passes CARGO_BUILD_WARNINGS=deny cargo check and cargo clippy, with no crate beyond std, on rustc 1.100.0 (2026-12-18) -->

The standard library shows the cost of an unsealed trait: Rust 1.94.1 removed new methods from `std::os::windows::fs::OpenOptionsExt`, because "the trait itself is not sealed and so cannot be extended with non-default methods" ([Rust Blog: Announcing Rust 1.94.1](https://blog.rust-lang.org/2026/03/26/1.94.1-release/)).

**Two changes unseal a trait silently:** a `pub use` that makes the private supertrait nameable, and a blanket impl such as `impl<T: Clone> Sealed for T` ([Predrag Gruevski: Is this trait sealed, or not sealed](https://predr.ag/blog/is-this-trait-sealed-or-not-sealed/)). Check for both in review.

### Signatures and types

**Write the signature so the caller can see the contract.** Decide what an empty string and `None` mean, and whether each is an error, when you design the function, not when a caller asks. These rules are `corrode`'s ([Local Reasoning in Rust](https://corrode.dev/blog/local-reasoning-in-rust/), [Patterns for Defensive Programming in Rust](https://corrode.dev/blog/defensive-programming/)):

- **Keep `&` on an argument the function doesn't consume,** so the call site shows the value doesn't move.
- **Take an enum, not a `bool` parameter.** [`clippy::fn_params_excessive_bools`](https://rust-lang.github.io/rust-clippy/stable/index.html#fn_params_excessive_bools) (pedantic) reports a function with four or more.
- **Wrap a value with an invariant in a newtype with a validating constructor,** and give it an explicit accessor such as `as_str()`. Implement `Deref` only "when the wrapper transparently behaves like its target and dereferencing is cheap and unsurprising".
- **Add `#[must_use]` to a guard type and to a result the caller has to check.** [`clippy::must_use_candidate`](https://rust-lang.github.io/rust-clippy/stable/index.html#must_use_candidate) and [`clippy::return_self_not_must_use`](https://rust-lang.github.io/rust-clippy/stable/index.html#return_self_not_must_use) (both pedantic) report candidates.
- **Take `BorrowedFd` or `OwnedFd`, not `RawFd`,** and wrap an unsafe API in a type that owns the resource. [unsafe.md: The module is the soundness boundary](unsafe.md#the-module-is-the-soundness-boundary) says how to keep that wrapper sound for every safe caller.
- **Return `impl Trait` to hide a complex concrete type:** "`impl Iterator<Item = &str>` tells the caller what they can do with the result".

**Two parts of a hidden return type stay in the API.** Changing either breaks callers, as changing a private field can:

- **The generic parameters it captures.** In edition 2024, it captures "all in-scope generic parameters, including generic type, const, and lifetime parameters", unless a `use<..>` bound limits it ([The Rust Reference: Impl trait](https://doc.rust-lang.org/reference/types/impl-trait.html)). Capturing more is a major change.
- **Its auto traits.** "OIBITs like `Send` and `Sync` will leak through an abstract return type", so changing the function's body can be "a silent breaking change" ([RFC 1522: Conservative `impl Trait`](https://rust-lang.github.io/rfcs/1522-conservative-impl-trait.html)). A hidden type that holds an `Rc` fails a caller's `Send` bound with [E0277](https://doc.rust-lang.org/error_codes/E0277.html).

<!-- Verified: an `impl Fn()` capturing an `Rc<i32>` failed a `T: Send` bound in a second crate with E0277, on rustc 1.100.0 (2026-12-18) -->

**Put a concrete type in a public signature, not a generic parameter, where one type serves.** Jiff's time-zone-aware datetime is concrete, not generic over a time-zone trait, because writing it "as a concrete type without any generics is a huge win for comprehensibility". Its `TimeZone` is a closed type for the same reason ([Andrew Gallant: Jiff design](https://github.com/BurntSushi/jiff/blob/master/DESIGN.md)). `corrode` gives the same order for traits: "Write the code concretely first", and look for a shared trait only once you find yourself "copying similar implementations across different types" ([Matthias Endler: Thinking in Traits](https://corrode.dev/blog/thinking-in-traits/)). For `impl Trait` in argument position, see [rust.md: Ownership and signatures](rust.md#ownership-and-signatures).

**Share code between two public functions through a private helper, not by having one call the other.** A public function that another one calls tends to "grow optional parameters that should never be set by the user", and the parameters can appear long after the code was first shared. A private helper takes those parameters instead, so changing its signature is "a cheap, local change". The exception is a shortcut: a public function that only chains other public calls and calls no private function ([Alex Kladov: Avoid Public Functions Calling Other Public Functions](https://matklad.github.io/2026/10/29/pub-calls-pub.html)).

**Shape the public paths with `pub use`, and re-export a dependency's items that your API exposes.** The Book says re-exports "make a public structure that's different from your private structure" ([The Rust Programming Language: Publishing a Crate to Crates.io](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html)).

### Documentation and lints

**Document every public item, and warn on [`missing_docs`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html) and [`unreachable_pub`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html) at the top of a library's `lib.rs`.** The rustdoc book says "If an item is public then it should be documented", with a one-sentence summary, a longer explanation, and "at least one code example that users can copy/paste to try it" ([The rustdoc book: How to write documentation](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html)). Put the attribute in the library crate, not in `[workspace.lints.rust]`. Both lints fire on every binary crate in the workspace, `missing_docs` on its crate root and `unreachable_pub` on each `pub` item in its modules, so every binary would need a crate-level `#![expect]` to undo them. This is the one exception to [project-structure.md: `[workspace.lints]`](project-structure.md#workspacelints).

```rust
//! A crate this library publishes.
#![warn(missing_docs, unreachable_pub)]
```

<!-- Verified: both lints reported in a crate that inherits no lint table, the attribute passed CARGO_BUILD_WARNINGS=deny cargo clippy on a documented crate, and both lints fired on a binary crate's root and on a `pub fn` in its private module, on rustc 1.100.0 (2026-12-18) -->

- **Give an `unsafe fn` a `# Safety` section.** The Book names it beside `# Panics` and `# Errors` (Publishing a Crate to Crates.io, above), and `clippy::missing_safety_doc` in the table below reports a public `unsafe fn` or `unsafe trait` without it. [unsafe.md: Documenting `unsafe`](unsafe.md#documenting-unsafe) says what the section holds, and which `// SAFETY:` comments go with it. For `# Errors` and `# Panics`, see [error-handling.md: Documentation and lints](error-handling.md#documentation-and-lints).
- **Document the crate's features at the top of `lib.rs`,** and leave out an optional dependency that users shouldn't enable directly (Cargo Book: Features, above).
- **Keep Clippy's `avoid-breaking-exported-api` at its default, `true`.** It suppresses a lint, such as `wrong_self_convention` or `unnecessary_wraps`, "whenever the suggested change would cause breakage for other crates" ([Clippy Documentation: Lint configuration](https://doc.rust-lang.org/clippy/lint_configuration.html#avoid-breaking-exported-api)).
- **Leave [`clippy::exhaustive_structs`](https://rust-lang.github.io/rust-clippy/stable/index.html#exhaustive_structs) and [`clippy::exhaustive_enums`](https://rust-lang.github.io/rust-clippy/stable/index.html#exhaustive_enums) off.** They fire on every closed set, which the rule above keeps exhaustive, so each would need an `#[expect]`.

| Lint                                                                                                         | Group or level | Reports                                                   |
| ------------------------------------------------------------------------------------------------------------ | -------------- | --------------------------------------------------------- |
| [`missing_docs`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html)                      | rustc, allow   | A public item, or the crate, without documentation        |
| [`unreachable_pub`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html)                   | rustc, allow   | A `pub` item nobody outside the crate can reach           |
| [`clippy::missing_safety_doc`](https://rust-lang.github.io/rust-clippy/stable/index.html#missing_safety_doc) | style, warn    | A public `unsafe fn` or `unsafe trait` without `# Safety` |

## Coming next

These are unstable on nightly as of 2026-12-26, so don't use them yet:

- `impl` restrictions, as in `pub impl(crate) trait`, which would replace the sealed-trait technique ([rust-lang/rust#105077](https://github.com/rust-lang/rust/issues/105077)).
- Public and private dependencies, and the `exported_private_dependencies` lint that reports a private dependency's type in a public API ([rust-lang/rust#44663](https://github.com/rust-lang/rust/issues/44663), [rust-lang/cargo#6129](https://github.com/rust-lang/cargo/issues/6129)).
- `#[doc(cfg)]`, which would show the feature an item needs in its documentation ([rust-lang/rust#43781](https://github.com/rust-lang/rust/issues/43781)).

## Sources

- **`rust-docs`:** the Cargo Book on SemVer compatibility and features, the Rustonomicon on `Send` and `Sync`, the Reference on `impl Trait` captures, the Book and the rustdoc book on documentation, the rustc lint listing, and Clippy's lint list and configuration.
- **`predrag`:** auto traits as API, glob-import breakage, `dep:` in a published crate, and sealed traits.
- **`corrode`:** `#[non_exhaustive]` and closed sets, options structs, signatures, and writing code concretely before adding a trait.
- **`burntsushi`:** a concrete type in place of a generic parameter, from Jiff's design.
- **`matklad`:** sharing code between public functions through a private helper.
- **`rust-blog`:** the 1.94.1 announcement on the unsealed `OpenOptionsExt`.
