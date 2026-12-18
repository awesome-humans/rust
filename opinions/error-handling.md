---
targets: [rust-1.100, edition-2024]
last-reviewed: 2026-12-06
sources:
  [burntsushi, corrode, matklad, nnethercote, rust-blog, rust-docs, sunshowers]
---

# Error handling

Choose an error's type by how its caller uses it: a concrete type where the caller branches on the failure, and `anyhow::Error` where the failure is only reported. Panic only on a bug. [templates/Cargo.toml](../templates/Cargo.toml) turns on the two lints this opinion names.

## Opinions

### Choosing an error type

**Give a caller that branches on the failure a concrete error type, and report every other failure with `anyhow::Error`.** `matklad` asks the question first: "When designing an Error type for use with `Result<T, E>`, the main question to ask is 'how the error will be used?'" Either the caller inspects the error, "so its internal structure needs to be exposed to a reasonable degree", or it passes the error on to a person, which "is typically handled by using a boxed trait object" ([Alex Kladov: Study of std::io::Error](https://matklad.github.io/2020/10/15/study-of-std-io-error.html)).

| Code                                                                    | Error type                                                       |
| ----------------------------------------------------------------------- | ---------------------------------------------------------------- |
| A public function of a library                                          | A concrete type, as in [Library errors](#library-errors)         |
| An application function whose caller retries or recovers on one failure | A concrete type                                                  |
| Any other application code, and `main`                                  | `anyhow::Error`, as in [Application errors](#application-errors) |

- **Return a failure as `Err`, never as a sentinel value of the `Ok` type.** A sentinel is a valid value too, so a caller that doesn't check for it carries on with the failure as data. musl's `crypt` returns `"*"` for a password too long to hash, and `"*"` also marks a locked Unix account. Together, they gave an unauthenticated user a shell through sshd on musl systems without PAM. In Rust, "a password that's too long would be returned as an error variant, and the caller would be compelled to handle it" ([Rain: \*sshole, or when are we finally going to get rid of C?](https://sunshowers.io/posts/sshole/)). The standard library names the same problem, that "it is easy to ignore the return value, thus failing to handle the error". So `Result` is `#[must_use]`, and the [`unused_must_use`](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#unused-must-use) lint warns when a caller ignores one ([`std::result`: Results must be used](https://doc.rust-lang.org/std/result/index.html#results-must-be-used)).
- **A library defines its own error type.** `burntsushi`: "If you're writing a library, defining your own error type should be strongly preferred so that you don't remove choices from the caller unnecessarily" ([Andrew Gallant: Error Handling in Rust](https://burntsushi.net/rust-error-handling/)). The Book agrees: "it's best to return an error if you can so that the user of the library can decide what they want to do in that case" ([The Rust Programming Language: To panic! or Not to panic!](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)).
- **Never return `anyhow::Error` from a library's public function.** "anyhow is great for application oriented code, but if one is building a library intended for others to use, I'd suggest writing out concrete error types and providing an appropriate `std::fmt::Display` impl" ([Andrew Gallant: Using unwrap() in Rust is Okay](https://burntsushi.net/unwrap/)).

### Library errors

**Make a library's public error an opaque struct that boxes a private enum, and give it a `kind()` method that returns a `#[non_exhaustive]` fieldless enum.** This is the design of `std::io::Error`. Its internal enum "is a well-hidden implementation detail", while "publicly exposing `ErrorKind` is much less scary": for a `#[non_exhaustive]` `Copy` fieldless enum, "there are no plausible alternatives or compatibility hazards" ([Alex Kladov: Study of std::io::Error](https://matklad.github.io/2020/10/15/study-of-std-io-error.html)).

```rust
use std::{fs, io, num::ParseIntError, path::Path};

/// The error [`load`] returns.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct LoadError(Box<Repr>);

/// What went wrong, for a caller that branches on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LoadErrorKind {
    /// The file couldn't be read.
    Read,
    /// A line wasn't a number.
    Parse,
}

#[derive(Debug, thiserror::Error)]
enum Repr {
    #[error("failed to read the file")]
    Read { source: io::Error },
    #[error("line {line} is not a number")]
    Parse { line: usize, source: ParseIntError },
}

impl LoadError {
    /// Returns what went wrong.
    #[must_use]
    pub fn kind(&self) -> LoadErrorKind {
        match *self.0 {
            Repr::Read { .. } => LoadErrorKind::Read,
            Repr::Parse { .. } => LoadErrorKind::Parse,
        }
    }
}

impl From<Repr> for LoadError {
    fn from(repr: Repr) -> Self {
        Self(Box::new(repr))
    }
}

/// Reads one number per line.
///
/// # Errors
///
/// Returns [`LoadErrorKind::Read`] if the file can't be read, and
/// [`LoadErrorKind::Parse`] if a line isn't a number.
pub fn load(path: &Path) -> Result<Vec<u64>, LoadError> {
    let text = fs::read_to_string(path).map_err(|source| Repr::Read { source })?;
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            line.trim().parse().map_err(|source| {
                Repr::Parse {
                    line: i + 1,
                    source,
                }
                .into()
            })
        })
        .collect()
}
```

The example needs `thiserror = "2.0.21"` under `[workspace.dependencies]` and `thiserror.workspace = true` in the crate, as [project-structure.md: `[workspace.dependencies]`](project-structure.md#workspacedependencies) sets out. `load` takes the path, so `LoadError` leaves it out, and the caller's context adds it once, as [Application errors](#application-errors) shows.

- **Don't make the public type an enum whose variants hold other crates' errors.** "Exposing errors from underlying libraries makes them a part of your public API. Major semver bump in your dependency would require you to make a new major version as well", and "it sets all the implementation details in stone" ([Alex Kladov: Study of std::io::Error](https://matklad.github.io/2020/10/15/study-of-std-io-error.html)). The `regex` crate's public `Error` enum has the comment "We really should have made the Error type in the regex crate completely opaque. Rookie mistake." ([rust-lang/regex: src/error.rs](https://github.com/rust-lang/regex/blob/master/src/error.rs)). `jiff` has one opaque `Error` instead, chosen "after attempting to provide finer grained error types. But finer grained error types proved difficult in the face of composition" ([BurntSushi/jiff: crates/jiff/src/error/mod.rs](https://github.com/BurntSushi/jiff/blob/master/crates/jiff/src/error/mod.rs)).
- **Box the representation, so the `Err` side is one pointer.** "On-the-stack size of errors is important: you pay for it even if there are no errors!" ([Alex Kladov: Study of std::io::Error](https://matklad.github.io/2020/10/15/study-of-std-io-error.html)). `nnethercote` gives the general rule: "If an enum has an outsized variant, consider boxing one or more fields" ([The Rust Performance Book: Type Sizes](https://nnethercote.github.io/perf-book/type-sizes.html)). In the example, `Result<Vec<u64>, LoadError>` is 24 bytes, the same as `Vec<u64>`. Clippy's [`result_large_err`](https://rust-lang.github.io/rust-clippy/stable/index.html#result_large_err) warns by default at an `Err` of 128 bytes or more.
  <!-- Verified: `size_of::<Result<Vec<u64>, LoadError>>()` and `size_of::<Vec<u64>>()` are both 24 on x86_64, on Rust 1.100.0. `result_large_err` reported an `Err` of 128 bytes and not one of 127, on Clippy 0.1.100 (2026-12-06) -->
- **In a crate that already depends on a proc macro, derive `Display` and `Error` with `thiserror` 2. In a crate that doesn't, write them by hand.** `burntsushi`: "The thiserror crate removes some of the boiler plate involved in doing that, but I'd skip it to avoid the procedural macro dependencies if one isn't already using procedural macro dependencies for something else" ([Andrew Gallant: Using unwrap() in Rust is Okay](https://burntsushi.net/unwrap/)). Moving between the two later breaks nothing: thiserror "deliberately does not appear in your public API", so "switching from handwritten impls to thiserror or vice versa is not a breaking change" ([dtolnay/thiserror: Details](https://github.com/dtolnay/thiserror#details)).
- **In a `no_std` library, set `default-features = false` on `thiserror`.** Version 2 then derives `core::error::Error` ([dtolnay/thiserror: 2.0.0](https://github.com/dtolnay/thiserror/releases/tag/2.0.0)), which is stable since Rust 1.81 ([Rust Blog: Announcing Rust 1.81.0](https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/)).

By hand, the two derives in the example become these two implementations. This is a fragment: it replaces `#[derive(thiserror::Error)]` and the `#[error(…)]` attributes on `LoadError` and `Repr`.

```rust
use std::{error::Error, fmt};

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &*self.0 {
            Repr::Read { .. } => f.write_str("failed to read the file"),
            Repr::Parse { line, .. } => write!(f, "line {line} is not a number"),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &*self.0 {
            Repr::Read { source } => Some(source),
            Repr::Parse { source, .. } => Some(source),
        }
    }
}
```

### `Display` and `source()`

**Write an error's message as a short lowercase phrase with no trailing punctuation, return the wrapped error from `source()`, and leave it out of the message.** The standard library's documentation sets both rules ([`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)):

- **The message:** "Error messages are typically concise lowercase sentences without trailing punctuation", as in `"invalid digit found in string"`.
- **The cause:** "the underlying error should be either returned by the outer error's `Error::source()`, or rendered by the outer error's `Display` implementation, but not both". A reporter such as `anyhow` prints every error in the chain, so an error that does both prints its cause twice.
- **With `thiserror`,** a field named `source` becomes the `source()` without an attribute, so don't also put `{source}` in the `#[error("…")]` message. `#[error(transparent)]` forwards both `Display` and `source()` to the inner type ([dtolnay/thiserror: Details](https://github.com/dtolnay/thiserror#details)).

No lint checks either rule, so check both in review.

### Application errors

**Return `anyhow::Result<()>` from `main`, and add context at each layer that knows what it was doing.** `burntsushi`: "Just cargo add anyhow and then use `fn main() -> anyhow::Result<()>`. That's it." Attaching "additional context to error values as they are returned to the caller" is one of the main benefits of errors as values, and "The anyhow crate makes this effortless" ([Andrew Gallant: Using unwrap() in Rust is Okay](https://burntsushi.net/unwrap/)).

```rust
use std::path::PathBuf;

use anyhow::{Context, Result, bail};

fn main() -> Result<()> {
    let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) else {
        bail!("usage: app <file>");
    };
    let numbers = probe::load(&path).with_context(|| format!("loading {}", path.display()))?;
    let total = numbers
        .iter()
        .try_fold(0_u64, |sum, &n| sum.checked_add(n))
        .context("the total overflows u64")?;
    println!("{total}");
    Ok(())
}
```

The example needs `anyhow = "1.0.105"` under `[workspace.dependencies]` and `anyhow.workspace = true` in the crate, and the library above as the crate `probe`.

- **When the message formats a value, use `with_context(|| …)`,** so it's built only on failure. For a fixed message, use `.context("…")` ([anyhow: `Context`](https://docs.rs/anyhow/1.0.105/anyhow/trait.Context.html)).
- **For an early `Err`, use `bail!`.** To turn `None` into an error, call `.context()` on the `Option` ([anyhow: `bail!`](https://docs.rs/anyhow/1.0.105/anyhow/macro.bail.html), [`Context`](https://docs.rs/anyhow/1.0.105/anyhow/trait.Context.html)).
- **Let `main` report the error.** `std` prints an `Err` from `main` to standard error with its `Debug` implementation, and exits with a failure code ([`std::process::Termination`](https://doc.rust-lang.org/std/process/trait.Termination.html)). `anyhow`'s `Debug` output is the message and then each cause once:

  ```text
  Error: loading n.txt

  Caused by:
      0: line 2 is not a number
      1: invalid digit found in string
  ```

  <!-- Verified: the binary printed this for a file whose second line is `x`, and exited with 1, on Rust 1.100.0 with anyhow 1.0.105 and thiserror 2.0.21 (2026-12-06) -->

- **To add a backtrace to the report, set `RUST_BACKTRACE=1`.** `anyhow` then captures one and prints it with the error: "If you want panics and errors to both have backtraces, set `RUST_BACKTRACE=1`" ([dtolnay/anyhow: Details](https://github.com/dtolnay/anyhow#details)). `std::backtrace` reads `RUST_LIB_BACKTRACE` first, so `RUST_LIB_BACKTRACE=0` turns the error's backtrace off whatever `RUST_BACKTRACE` says ([`std::backtrace`: Environment Variables](https://doc.rust-lang.org/std/backtrace/index.html#environment-variables)).

Both examples pass `cargo check` and `cargo clippy` with `CARGO_BUILD_WARNINGS=deny` and the lints in [templates/Cargo.toml](../templates/Cargo.toml), on Rust 1.100.0. On 2026-12-06, `thiserror` 2.0.21 and `anyhow` 1.0.105 were the latest releases on crates.io, with no advisory in the OSV database.

### Panics

**Panic only on a bug, and say in the message why it can't happen.** For the boundary between a `Result` and a panic, see [rust.md: Panics](rust.md#panics). These rules cover how to write the panic.

- **Prefer `expect("… should …")` to `unwrap()`, and keep `unwrap()` where a message would only repeat the code.** The standard library says to "focus on the word 'should'", as in ``expect("env variable `IMPORTANT_PATH` should be set by `wrapper_script.sh`")`` ([`Result::expect`: Recommended Message Style](https://doc.rust-lang.org/std/result/enum.Result.html#recommended-message-style)). `burntsushi`: "Prefer `expect()` to `unwrap()`, since it gives more descriptive messages when a panic does occur. But use `unwrap()` when `expect()` would lead to noise" ([Andrew Gallant: Using unwrap() in Rust is Okay](https://burntsushi.net/unwrap/)).
- **Leave [`unwrap_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#unwrap_used) and [`expect_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#expect_used) off.** A ban on `unwrap()` invites `expect("")` and messages that repeat the code: "I just happen to think the juice isn't worth the squeeze" ([Andrew Gallant: Using unwrap() in Rust is Okay](https://burntsushi.net/unwrap/)). `corrode` agrees that it's "okay to use `unwrap()` when you can prove that a failure is impossible" ([Matthias Endler: Don't Unwrap Options: There Are Better Ways](https://corrode.dev/blog/rust-option-handling-best-practices/)).
- **Keep `.lock().unwrap()` on a `std::sync::Mutex`.** A poisoned lock means a thread panicked while it held the guard, and the `unwrap()` passes that panic on instead of reading data that might be half-updated ([Rain: In defense of lock poisoning in Rust](https://sunshowers.io/posts/on-poisoning/)).
- **Leave `panic` at Cargo's default, `"unwind"`, and write a library that stays correct when a panic unwinds.** [templates/Cargo.toml](../templates/Cargo.toml) has no `[profile.release]` table, so it keeps the default ([The Cargo Book: Profiles: panic](https://doc.rust-lang.org/cargo/reference/profiles.html#panic)). Under `"unwind"`, a panic ends one thread or task, not the process: "A panic in a request-handling thread might only abort that one request, while the rest of the service remains available" ([Matthias Endler: Hardening Rust Code For Production](https://corrode.dev/blog/hardening-rust/)). A library gets no say: "Reusable Rust libraries _cannot_ require `panic = 'abort'`" ([Rain: In defense of lock poisoning in Rust](https://sunshowers.io/posts/on-poisoning/)).
- **For a binary that must exit on every panic, set `panic = "abort"` in the workspace root's `[profile.release]`, and nowhere else.** Cargo ignores a profile in any other manifest: "Profile settings defined in dependencies will be ignored" ([The Cargo Book: Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)).

### Documentation and lints

**Write an `# Errors` section on every public function that returns `Result`, and a `# Panics` section on every public function that can panic. Warn on the two pedantic lints that check it,** as [templates/Cargo.toml](../templates/Cargo.toml) does. A workspace that already warns on `clippy::pedantic` has both, and needs neither key.

```toml
[workspace.lints.clippy]
missing_errors_doc = "warn"
missing_panics_doc = "warn"
```

The Book: "Contracts for a function, especially when a violation will cause a panic, should be explained in the API documentation for the function" ([The Rust Programming Language: To panic! or Not to panic!](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)).

<!-- Verified: both lints reported a public function with no section, with these two keys and no `clippy::pedantic`, on Clippy 0.1.100 (2026-12-06) -->

| Lint                                                                                                 | Group       | Default | Reports                                              | Setting |
| ---------------------------------------------------------------------------------------------------- | ----------- | ------- | ---------------------------------------------------- | ------- |
| [`missing_errors_doc`](https://rust-lang.github.io/rust-clippy/stable/index.html#missing_errors_doc) | pedantic    | allow   | A public `Result` function with no `# Errors`        | `warn`  |
| [`missing_panics_doc`](https://rust-lang.github.io/rust-clippy/stable/index.html#missing_panics_doc) | pedantic    | allow   | A public function that can panic, with no `# Panics` | `warn`  |
| [`result_large_err`](https://rust-lang.github.io/rust-clippy/stable/index.html#result_large_err)     | perf        | warn    | An `Err` of 128 bytes or more                        | Default |
| [`result_unit_err`](https://rust-lang.github.io/rust-clippy/stable/index.html#result_unit_err)       | style       | warn    | A public function that returns `Result<_, ()>`       | Default |
| [`io_other_error`](https://rust-lang.github.io/rust-clippy/stable/index.html#io_other_error)         | style       | warn    | `io::Error::new(ErrorKind::Other, …)`                | Default |
| [`unwrap_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#unwrap_used)               | restriction | allow   | `unwrap()` on an `Option` or a `Result`              | Default |
| [`expect_used`](https://rust-lang.github.io/rust-clippy/stable/index.html#expect_used)               | restriction | allow   | `expect()` on an `Option` or a `Result`              | Default |

([Clippy Lints](https://rust-lang.github.io/rust-clippy/stable/index.html))

## Coming next

These are unstable on nightly as of 2026-12-06, so don't use them yet:

- `try` blocks ([rust-lang/rust#154391](https://github.com/rust-lang/rust/issues/154391)), and the `Try` trait that would let a type of your own work with `?` ([rust-lang/rust#84277](https://github.com/rust-lang/rust/issues/84277)).
- `std::error::Report` ([rust-lang/rust#90172](https://github.com/rust-lang/rust/issues/90172)) and `Error::sources` ([rust-lang/rust#58520](https://github.com/rust-lang/rust/issues/58520)), which would print an error's chain from `std`. Until they land, `anyhow` does the reporting.
- `Error::provide`, for passing a backtrace or other data through `dyn Error` ([rust-lang/rust#99301](https://github.com/rust-lang/rust/issues/99301)).

## Sources

- **`matklad`:** choosing the type by how the caller uses the error, the opaque struct with a kind enum, and the size of the `Err` side.
- **`burntsushi`:** a concrete error type in a library, `anyhow` in an application, when to use `thiserror`, and `expect` and `unwrap`.
- **`rust-docs`:** the standard library on `#[must_use]` on `Result`, `Display`, `source()`, `expect` messages, and `Termination`, the Book on documenting a function's contract, the Cargo Book on profiles and the `panic` default, and Clippy's lint list.
- **`corrode`:** `unwrap()` and the panic strategy.
- **`sunshowers`:** an error variant instead of a sentinel value, lock poisoning, and `panic = "abort"` in a library.
- **`nnethercote`:** boxing a large enum variant.
- **`rust-blog`:** `core::error::Error` in the 1.81 announcement.
