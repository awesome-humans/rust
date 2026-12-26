---
targets: [rust-1.101, edition-2024]
last-reviewed: 2026-12-26
sources:
  [
    burntsushi,
    corrode,
    matklad,
    niko-matsakis,
    rust-blog,
    rust-docs,
    yoshua-wuyts,
  ]
---

# Rust

Write every crate on edition 2024 with Rust 1.101, and use the features that releases 1.65 to 1.101 added where they replace an older idiom. Let the compiler and Clippy enforce the idioms, so a review doesn't have to.

## Opinions

### Edition 2024

**Set `edition = "2024"` in `[workspace.package]`, and inherit it in every crate with `edition.workspace = true`.** A manifest without an `edition` key still means 2015 ([The Cargo Book: The manifest format](https://doc.rust-lang.org/cargo/reference/manifest.html#the-edition-field)). Edition 2024 shipped with Rust 1.85.0 on 2025-02-20 ([Rust Blog: Announcing Rust 1.85.0 and Rust 2024](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/)).

- **Set `resolver = "3"` in a virtual workspace's `[workspace]`.** Edition 2024 implies it in a package, but a virtual manifest has no edition to imply it from. Resolver 3 prefers dependency versions whose `rust-version` your toolchain meets ([The Cargo Book: Resolver versions](https://doc.rust-lang.org/cargo/reference/resolver.html#resolver-versions)).
- **Set `edition = "2024"` and `style_edition = "2024"` in `rustfmt.toml`.** `cargo fmt` reads the edition from the manifest, but an editor that runs bare `rustfmt` defaults to 2015 for both. Without `edition`, it can't parse a let chain.

To migrate a crate, follow the Edition Guide's steps:

1. Run `cargo update`, and commit it on its own.
2. Run `cargo fix --edition --all-features`, once for each `--target` you ship. Otherwise cfg-gated code isn't migrated.
3. Set `edition = "2024"`.
4. Run `cargo build` and `cargo test`.
5. Run `cargo fmt`, and commit the formatting on its own.

([Rust Edition Guide: Transitioning an existing project to a new edition](https://doc.rust-lang.org/edition-guide/editions/transitioning-an-existing-project-to-a-new-edition.html), [Advanced migrations](https://doc.rust-lang.org/edition-guide/editions/advanced-migrations.html))

`cargo fix` doesn't touch doctests or code that macros and build scripts generate ([Rust Edition Guide: Transitioning an existing project to a new edition](https://doc.rust-lang.org/edition-guide/editions/transitioning-an-existing-project-to-a-new-edition.html)). Review these changes by hand, because it either can't make them or makes them too broadly:

| Change                      | Lint                                   | What you do                                                                                           |
| --------------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Tail-expression temporaries | `tail_expr_drop_order`                 | Move a temporary that the tail expression borrows into a `let`                                        |
| `if let` temporary scope    | `if_let_rescope`                       | Revert each `match` that `cargo fix` wrote, unless the code needs the old drop order                  |
| `static mut` references     | `static_mut_refs`                      | Use an atomic, a `Mutex`, or `&raw const` and `&raw mut`                                              |
| RPIT lifetime capture       | `impl_trait_overcaptures`              | Delete each `use<..>` that `cargo fix` added where capturing every lifetime is fine                   |
| Unsafe attributes           | `unsafe_attr_outside_unsafe`           | Check each `#[unsafe(no_mangle)]`, `export_name`, and `link_section`, which the compiler can't verify |
| `set_var` and `remove_var`  | `deprecated_safe_2024`                 | Remove the call, or prove no other thread is running, and delete the TODO comment                     |
| `expr` fragment specifier   | `edition_2024_expr_fragment_specifier` | Revert `expr_2021` to `expr` in most macros                                                           |
| Combined doctests           | none                                   | Mark a doctest that depends on `Location`, `type_name`, or line numbers as `standalone_crate`         |

([Rust Edition Guide: Tail expression temporary scope](https://doc.rust-lang.org/edition-guide/rust-2024/temporary-tail-expr-scope.html), [`if let` temporary scope](https://doc.rust-lang.org/edition-guide/rust-2024/temporary-if-let-scope.html), [Disallow references to `static mut`](https://doc.rust-lang.org/edition-guide/rust-2024/static-mut-references.html), [RPIT lifetime capture rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html), [Unsafe attributes](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-attributes.html), [Newly unsafe functions](https://doc.rust-lang.org/edition-guide/rust-2024/newly-unsafe-functions.html), [Macro fragment specifiers](https://doc.rust-lang.org/edition-guide/rust-2024/macro-fragment-specifiers.html), [Rustdoc combined tests](https://doc.rust-lang.org/edition-guide/rust-2024/rustdoc-doctests.html))

### Lints

**Deny warnings in CI with `CARGO_BUILD_WARNINGS=deny cargo clippy`, and add three lints to `[workspace.lints.clippy]`:**

```toml
[workspace.lints.clippy]
allow_attributes = "warn"
allow_attributes_without_reason = "warn"
manual_let_else = "warn"
```

- **Deny warnings through Cargo, not with `cargo clippy -- -D warnings`.** Cargo's `build.warnings` setting, stable since 1.97, fails the build on a rustc or Clippy lint warning in your own crates. Unlike `-D warnings`, it doesn't invalidate the build cache ([Rust Blog: Announcing Rust 1.97.0](https://blog.rust-lang.org/2026/07/09/Rust-1.97.0/#cargo-support-for-denying-warnings), [The Cargo Book: Configuration](https://doc.rust-lang.org/cargo/reference/config.html#buildwarnings), [Clippy Documentation: Usage](https://doc.rust-lang.org/clippy/usage.html#elevating-warning-to-errors)). For the CI job, see [ci.md: Warnings](ci.md#warnings).
- **Silence a lint on an item with `#[expect(…, reason = "…")]`, never `#[allow]`.** `#[expect]` raises `unfulfilled_lint_expectations` once the lint stops firing, so a stale suppression surfaces ([The Rust Reference: Diagnostic attributes](https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-expect-attribute), [The RFC Book: RFC 2383, `lint_reasons`](https://rust-lang.github.io/rfcs/2383-lint-reasons.html#expect-lint-attribute)). `allow_attributes` reports an outer `#[allow]` and suggests `#[expect]` in its place, and `allow_attributes_without_reason` reports an attribute with no `reason`. Both are restriction lints, so they're off until you set them ([Clippy Lints: `allow_attributes`](https://rust-lang.github.io/rust-clippy/stable/index.html#allow_attributes), [`allow_attributes_without_reason`](https://rust-lang.github.io/rust-clippy/stable/index.html#allow_attributes_without_reason)).
- **`manual_let_else` is pedantic,** so it's off by default, and the table above turns it on without the rest of the group. It reports a `match` or `if let` that `let … else` would replace ([Clippy Lints: `manual_let_else`](https://rust-lang.github.io/rust-clippy/stable/index.html#manual_let_else)).

```rust
#[expect(clippy::needless_pass_by_value, reason = "the callback API takes ownership")]
pub fn log_owned(message: String) {
    eprintln!("{message}");
}
```

The warn-by-default lints already enforce the rest of this file. Among them are `collapsible_if`, `question_mark`, `needless_return`, `manual_ok_err`, `unnecessary_map_or`, `io_other_error`, `manual_is_multiple_of`, and `manual_pop_if` ([Clippy Lints](https://rust-lang.github.io/rust-clippy/stable/index.html)). Two rustc lints change everyday code: `mismatched_lifetime_syntaxes` (1.89) asks for `Iter<'_, u8>` where a return type hides an elided lifetime, and `dangling_pointers_from_locals` (1.91) catches a raw pointer to a local that escapes its function ([Rust Blog: Announcing Rust 1.89.0](https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/), [Announcing Rust 1.91.0](https://blog.rust-lang.org/2025/10/30/Rust-1.91.0/)).

**Fix what Cargo's own lints report, in the manifest.** Cargo has lints of its own since 1.100, set in `[workspace.lints.cargo]`, and `CARGO_BUILD_WARNINGS=deny` fails the build on them too. Four of the warn-by-default ones fire on a workspace:

| Lint                              | Reports                                                                      | What you do                                                |
| --------------------------------- | ---------------------------------------------------------------------------- | ---------------------------------------------------------- |
| `missing_lints_inheritance`       | A member with no `[lints]` table, when `[workspace.lints]` exists            | Add `[lints] workspace = true`                             |
| `unused_dependencies`             | A `[dependencies]` or `[build-dependencies]` entry that no build target uses | Remove it, unless it's one of the false positives below    |
| `unused_workspace_dependencies`   | A `[workspace.dependencies]` entry that no member inherits                   | Remove it                                                  |
| `unused_workspace_package_fields` | A `[workspace.package]` field that no member inherits                        | Inherit it, as in `edition.workspace = true`, or remove it |

([Rust Blog: Announcing Rust 1.100.0](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/#reporting-unused-dependencies-in-cargo), [The Cargo Book: Lints](https://doc.rust-lang.org/cargo/reference/lints.html))

**A clean run doesn't prove that no dependency is unused.** `unused_dependencies` checks only the packages the command selects, and only when the command builds every target that could use the entry. So run it over the whole workspace: `cargo check -p foo` skips the path dependencies of `foo`, and `cargo check --bin foo` skips `[dependencies]`. It never checks `[dev-dependencies]`. The Cargo Book also documents two false positives:

- **An entry that only pins the version of a transitive dependency:** move it to `[target."cfg(false)".dependencies]`.
- **An entry that only turns on a feature of a transitive dependency:** keep it. The Cargo Book gives no fix, and a member that inherits `[workspace.lints]` can't set a level of its own. So set `unused_dependencies = "allow"` in `[workspace.lints.cargo]`, with a comment that names the entry. That turns the lint off for every member, so remove the line when the entry goes.

([The Cargo Book: Lints](https://doc.rust-lang.org/cargo/reference/lints.html#unused_dependencies))

### Flat control flow

**Use let chains and `if let` guards instead of nested `if let` blocks.** Both are stable on edition 2024: let chains since 1.88 and `if let` guards since 1.95 ([Rust Blog: Announcing Rust 1.88.0](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/), [Announcing Rust 1.95.0](https://blog.rust-lang.org/2026/04/16/Rust-1.95.0/), [rust-lang/rust#132833](https://github.com/rust-lang/rust/pull/132833), [rust-lang/rust#141295](https://github.com/rust-lang/rust/pull/141295)). On edition 2024, with no `rust-version` or one of 1.88 or later, Clippy's [`collapsible_if`](https://rust-lang.github.io/rust-clippy/stable/index.html#collapsible_if) suggests the chain in place of the nested form, and `cargo clippy --fix` applies it ([Clippy Changelog: Rust 1.88](https://github.com/rust-lang/rust-clippy/blob/master/CHANGELOG.md#rust-188), [rust-lang/rust-clippy: `can_use_if_let_chains`](https://github.com/rust-lang/rust-clippy/blob/953370a5d631cb7f56ba2d9c37394a29976882bf/clippy_utils/src/lib.rs#L3704-L3707)).

Before:

```rust
fn port(config: &Config) -> Option<u16> {
    if let Some(server) = &config.server {
        if let Some(port) = server.port {
            if port != 0 {
                return Some(port);
            }
        }
    }
    match config.fallback.as_deref() {
        Some(s) => match s.parse() {
            Ok(port) => Some(port),
            Err(_) => None,
        },
        None => None,
    }
}
```

After:

```rust
fn port(config: &Config) -> Option<u16> {
    if let Some(server) = &config.server
        && let Some(port) = server.port
        && port != 0
    {
        return Some(port);
    }
    match config.fallback.as_deref() {
        Some(s) if let Ok(port) = s.parse() => Some(port),
        _ => None,
    }
}
```

Both are fragments: they need a `Config` with `server: Option<Server>` and `fallback: Option<String>`, and a `Server` with `port: Option<u16>`. The Book's chapter 19 still says the two conditions can't be combined ([The Rust Programming Language: All the Places Patterns Can Be Used](https://doc.rust-lang.org/book/ch19-01-all-the-places-for-patterns.html), read 2026-11-14). That's wrong on edition 2024, and the Reference allows it ([The Rust Reference: `if` expressions](https://doc.rust-lang.org/reference/expressions/if-expr.html#chains-of-conditions)).

**Use `?` when the failure branch only propagates, and `let … else` when it does anything else.** `let … else` keeps the happy path unindented ([Matthias Endler: Don't Unwrap Options: There Are Better Ways](https://corrode.dev/blog/rust-option-handling-best-practices/)). Clippy's `question_mark` rewrites `let Some(x) = o else { return None };` as `let x = o?;`, so keep `let … else` for an `else` that logs, returns a different value, or uses `continue` or `break`:

```rust
fn total(lines: &[&str]) -> u32 {
    let mut sum = 0u32;
    for line in lines {
        let Ok(n) = line.trim().parse::<u32>() else {
            eprintln!("skipping {line:?}");
            continue;
        };
        sum = sum.saturating_add(n);
    }
    sum
}
```

**Put guard clauses at the top, and end with one tail expression.** `corrode` prefers a tail expression to an explicit `return` ([Matthias Endler: Thinking in Expressions](https://corrode.dev/blog/expressions/)), and Clippy's `needless_return` reports a `return` in tail position.

### Features that replace an older idiom

**Use the `std` item in the left column wherever the code does what the right column describes.** Each row is from the release announcement of the version shown, on the [Rust Blog](https://blog.rust-lang.org/). A row that retires a crate also removes a dependency.

| Use                                                 | Release | Instead of                                                             |
| --------------------------------------------------- | ------- | ---------------------------------------------------------------------- |
| `LazyLock` and `LazyCell`                           | 1.80    | The `once_cell` crate                                                  |
| Precise capturing `use<..>`                         | 1.82    | The `Captures<'a>` trait and `+ 'a` outlives tricks                    |
| Async closures and `AsyncFn*` bounds                | 1.85    | `\|\| async move { … }` and `Fn() -> impl Future` bounds               |
| Trait upcasting to a supertrait object              | 1.86    | An `as_any(&self) -> &dyn Any` method on every implementer             |
| `get_disjoint_mut` on slices and `HashMap`          | 1.86    | `split_at_mut` and index arithmetic                                    |
| `Vec::pop_if`                                       | 1.86    | Checking `last()`, then calling `pop()`                                |
| `extract_if` on `Vec`                               | 1.87    | `retain` plus a second pass. Maps and sets have it since 1.88 and 1.91 |
| `Cell::update`                                      | 1.88    | `c.set(c.get() + 1)`                                                   |
| `cfg(true)` and `cfg(false)`                        | 1.88    | `cfg(all())` and `cfg(any())`                                          |
| `File::lock` and `try_lock`                         | 1.89    | A third-party file-locking crate                                       |
| `fmt::from_fn`                                      | 1.93    | A one-off wrapper struct with a `Display` impl                         |
| `cfg_select!`                                       | 1.95    | The `cfg-if` crate                                                     |
| `Vec::push_mut` and `insert_mut`                    | 1.95    | `push` followed by `last_mut().unwrap()`                               |
| `assert_matches!`                                   | 1.96    | `assert!(matches!(…))`, which prints no value on failure               |
| `core::range` types                                 | 1.96    | Storing `std::ops::Range`, which isn't `Copy`                          |
| `{integer}::format_into`                            | 1.98    | The `itoa` crate                                                       |
| `!` in any type, such as `Result<T, !>`             | 1.100   | `std::convert::Infallible`, now an alias of `!`                        |
| `mem::DropGuard`                                    | 1.100   | A one-off struct with a `Drop` impl that runs code on every exit path  |
| `trim_prefix` and `trim_suffix` on `str` and slices | 1.100   | `s.strip_prefix(p).unwrap_or(s)`                                       |
| `Vec::from_fn`                                      | 1.100   | `(0..n).map(f).collect::<Vec<_>>()`                                    |
| `Vec::try_remove`                                   | 1.101   | Checking the index against `len()`, then calling `remove(i)`           |
| `split_once` and `rsplit_once` on slices            | 1.101   | `position` or `rposition`, then slicing on each side of the match      |
| `DebugStruct::field_with`                           | 1.101   | A wrapper type with a `Debug` impl for one field                       |
| `sync::SyncView`                                    | 1.101   | A `Mutex` around a value that only `&mut self` methods use             |

The standard library's documentation states three of the 1.100 replacements. It prefers `!` to `Infallible` "unless targeting older Rust versions", and says `Infallible` "may be deprecated in a future Rust version". Keep `Infallible` in a crate whose `rust-version` is below 1.100, where `Result<T, !>` doesn't compile. "Unlike `strip_prefix`", `trim_prefix` "always returns `&str` for easy method chaining". And `Vec::from_fn` is "similar to `(0..i).map(f)`, just for `Vec<T>`s not iterators" ([The Rust Standard Library: `Infallible`](https://doc.rust-lang.org/std/convert/type.Infallible.html), [`str::trim_prefix`](https://doc.rust-lang.org/std/primitive.str.html#method.trim_prefix), [`Vec::from_fn`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.from_fn)). The announcement gives `DropGuard`'s purpose: to "run some code unconditionally when a function exits" without implementing `Drop` ([Rust Blog: Announcing Rust 1.100.0](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/#dropguard-run-a-closure-on-every-exit-path)). Bind the guard to a named variable: since 1.101, rustc's deny-by-default [`let_underscore_drop_guard`](https://doc.rust-lang.org/rustc/lints/listing/deny-by-default.html#let-underscore-drop-guard) lint rejects `let _ = DropGuard::new(…)`, which runs the closure at once.

`SyncView` makes a type `Sync` when one of its fields isn't, such as an `mpsc::Receiver`, by giving access to that field only through `&mut`. The compiler checks that access, so it has no runtime cost, where "atomics or mutexes" do ([Rust Blog: Announcing Rust 1.101.0](https://blog.rust-lang.org/2026/12/24/Rust-1.101.0/#syncview-wrapper)).

The standard library's documentation describes the other three 1.101 replacements:

- **`Vec::try_remove`** returns `None` for an index that doesn't exist ([The Rust Standard Library: `Vec::try_remove`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.try_remove)).
- **`split_once` on a slice** leaves out the element it splits on ([The Rust Standard Library: `slice::split_once`](https://doc.rust-lang.org/std/primitive.slice.html#method.split_once)).
- **`field_with`** formats a field "using a provided closure rather than by calling `Debug::fmt`" ([The Rust Standard Library: `DebugStruct::field_with`](https://doc.rust-lang.org/std/fmt/struct.DebugStruct.html#method.field_with)).

<!-- Verified: each 1.101 row compiled and ran on 1.101.0, and 1.100.1 rejected each with E0658. A struct with a `SyncView<mpsc::Receiver<u32>>` field met a `Sync` bound, and `let _ = DropGuard::new(…)` failed `cargo check` on 1.101.0 and passed on 1.100.1 (2026-12-26) -->

For `async fn` in traits and the other async features, see [async.md: Async in traits and closures](async.md#async-in-traits-and-closures).

Use `thread::scope` for threads that borrow local data, instead of `thread::spawn` with `Arc` clones ([Matthias Endler: Sharp Edges In The Rust Standard Library](https://corrode.dev/blog/sharp-edges-in-rust-std/)).

### Panics

**Return `Result` for every failure a caller can cause, and panic only on a bug.** `unwrap()` and `expect()` are fine in tests, in examples, and where a panic means an invariant broke ([Andrew Gallant: Using unwrap() in Rust is Okay](https://burntsushi.net/unwrap/)). Outside those, use `ok_or_else` to turn an `Option` into an error ([Matthias Endler: Don't Unwrap Options: There Are Better Ways](https://corrode.dev/blog/rust-option-handling-best-practices/)).

- **Use `assert!`, not `debug_assert!`, for an invariant that guards production behaviour.** `debug_assert!` compiles out of release builds ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)).
- **Avoid the safe operations that fail silently or panic:**
  - Use `checked_*` or `saturating_*` on arithmetic over input values. Plain arithmetic wraps in release builds.
  - Use `From` or `TryFrom` instead of `as` between integer types. `as` truncates.
  - Use `.get()` instead of indexing with an index from input.
  - Write `Debug` by hand for a type that holds a secret, so it can't print the secret.

  ([Matthias Endler: Pitfalls of Safe Rust](https://corrode.dev/blog/pitfalls-of-safe-rust/))

A crate that parses untrusted input or runs privileged follows stricter rules on `unwrap`, `assert!`, and arithmetic, in [security.md: Untrusted input](security.md#untrusted-input). For error types, `expect` messages, and the panic strategy, see [error-handling.md](error-handling.md).

### Ownership and signatures

**Clone an `Arc` or a small value instead of adding a lifetime parameter to avoid it,** outside a hot path you've measured. `corrode` treats explicit lifetimes as "a last resort" ([Matthias Endler: Be Simple](https://corrode.dev/blog/simple/), [Don't Worry About Lifetimes](https://corrode.dev/blog/lifetimes/)). Treating the clone as an anti-pattern rests on `rust-patterns` alone, which the roster marks Corroborate.

- **Take `impl Trait` in argument position when a generic appears once,** and a named type parameter when it recurs ([Matthias Endler: Practical Rust API Design](https://corrode.dev/blog/practical-rust-api-design/)).
- **Move a condition to the caller.** A function takes `Walrus`, not `Option<Walrus>`, and the caller decides what `None` means ([Alex Kladov: Push Ifs Up And Fors Down](https://matklad.github.io/2023/11/15/push-ifs-up-and-fors-down.html)).
- **Chain iterator adaptors, and choose the collection at `collect`.** Split a long chain into named `let` steps when it no longer reads clearly ([Matthias Endler: Thinking in Iterators](https://corrode.dev/blog/iterators/)).

For public API shape, see [api-design.md](api-design.md).

## Coming next

These are unstable on nightly as of 2026-12-26, so don't use them yet:

- `try` blocks ([rust-lang/rust#154391](https://github.com/rust-lang/rust/issues/154391)) and `gen` blocks ([rust-lang/rust#117078](https://github.com/rust-lang/rust/issues/117078)).
- Default field values ([rust-lang/rust#132162](https://github.com/rust-lang/rust/issues/132162)).
- `async fn` in `dyn` traits, and the other async features in [async.md: Coming next](async.md#coming-next).
- Cheaper captures of reference-counted values in closures. `niko-matsakis` proposes a `Handle` trait ([Niko Matsakis: The Handle trait](https://smallcultfollowing.com/babysteps/blog/2025/10/07/the-handle-trait/)), and `yoshua-wuyts` proposes capture clauses ([Yoshua Wuyts: Capture Clauses as Effects](https://blog.yoshuawuyts.com/capture-clauses-as-effects)). Until one lands, clone before the closure.

## Sources

- **`rust-blog`:** the release announcements for 1.80 to 1.101, and edition 2024.
- **`rust-docs`:** the Edition Guide, the Cargo Book, the Reference, the Book, the standard library's documentation, and Clippy's usage guide and lint list.
- **`corrode`:** `let … else`, panics, safe-Rust pitfalls, cloning, signatures, and iterators.
- **`burntsushi`:** when a panic is the right response.
- **`matklad`:** moving conditions to the caller.
- **`niko-matsakis` and `yoshua-wuyts`:** the closure-capture proposals in Coming next only.
