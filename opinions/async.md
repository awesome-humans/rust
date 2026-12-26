---
targets: [rust-1.101, edition-2024]
last-reviewed: 2026-12-26
sources:
  [
    alice-ryhl,
    corrode,
    rust-blog,
    rust-docs,
    sunshowers,
    tokio-blog,
    tweede-golf,
    yoshua-wuyts,
  ]
---

# Async

Use async for I/O-bound concurrency only, run it on Tokio, and hold every task to these rules:

- **Keep domain logic synchronous,** and confine async to I/O and the services you call.
- **Never block a runtime thread.** Reach a yielding `.await` at least every 10 to 100 µs. Send blocking I/O to `spawn_blocking`, CPU-bound work to rayon, and a loop that runs forever to its own thread.
- **Give every spawned task a parent,** and never drop a `JoinHandle` to detach a task that nothing tracks. Spawn a task that must finish before shutdown, an actor included, on a `TaskTracker`, and stop it with a `CancellationToken`.
- **Treat every `.await` as a cancellation point.** In a `select!` loop, use only cancel-safe futures. Spawn a cancel-unsafe operation on the `TaskTracker`, so it keeps running when its caller is cancelled.
- **Hold no lock across an `.await`.** Guard short critical sections with `std::sync::Mutex`, and give a shared I/O resource to one task behind a bounded channel instead of a `tokio::sync::Mutex`.
- **Bound every channel and queue.**

The example was checked with `tokio` 1.54.2 and `tokio-util` 0.7.20, the latest releases on 2026-12-19. `tokio` 1.54.2 is past the patched version of every advisory on [RustSec: tokio](https://rustsec.org/packages/tokio.html). The [RustSec package index](https://rustsec.org/packages/) lists no advisory for `tokio-util` or for the other crates this opinion names: rayon 1.12.0, `trait-variant` 0.1.3, `async-trait` 0.1.92, and `futures` 0.3.34.

## Opinions

### Whether to use async, and which runtime

**Use async where the work is I/O-bound and very concurrent, and threads where it's CPU-bound.** The Book puts CPU-bound, "very parallelizable" work on threads and I/O-bound, "very concurrent" work on async, and adds that "in many cases, the choice isn't threads _or_ async but rather threads _and_ async" ([The Rust Programming Language: Futures, Tasks, and Threads](https://doc.rust-lang.org/book/ch17-06-futures-tasks-threads.html)).

- **In a binary, start with threads.** `corrode`: "use async Rust only when you really need it", and "In binary crates, think twice if you really need to use async. It's probably easier to just spawn a thread and get away with blocking I/O." ([Matthias Endler: The State of Async Rust: Runtimes](https://corrode.dev/blog/async/)).
- **Keep domain logic synchronous,** and call it from the async code that does the I/O. In a library, "avoid async-only interfaces" (the same post).
- **Run it on Tokio.** "Tokio stands as Rust's canonical async runtime", and "for now, Tokio stands out as the pragmatic choice for real-world implementations" (the same post). `async-std` is discontinued, and its README sends users to `smol` ([async-rs/async-std](https://github.com/async-rs/async-std)), which has a fraction of Tokio's ecosystem. Embedded targets use their own executors, which this opinion doesn't cover.

### Blocking

**Reach a yielding `.await` at least every 10 to 100 µs.** `alice-ryhl`, a Tokio maintainer: "Async code should never spend a long time without reaching an `.await`", and "a good rule of thumb is no more than 10 to 100 microseconds between each `.await`" ([Alice Ryhl: Async: What is blocking?](https://ryhl.io/blog/async-what-is-blocking/)).

The rule measures time between yields, not between `.await` keywords. An `.await` gives the thread back only when its future is pending, and a future that's already ready continues in the same poll ([The Rust Reference: Await expressions](https://doc.rust-lang.org/reference/expressions/await-expr.html)). Tokio's own resources yield for you: "Each Tokio resource (socket, timer, channel, ...) is aware of this budget", and returns pending once the task spends it ([Tokio: Reducing tail latencies with automatic cooperative task yielding](https://tokio.rs/blog/2020-04-preemption)). So a loop that awaits a Tokio channel or socket yields without extra code. Check a loop that awaits something outside Tokio that's always ready, such as `std::future::ready` or a cache hit.

Move work that can't yield off the runtime's threads:

| Work                                        | Use                                            | Why                                                                                                                       |
| ------------------------------------------- | ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| Blocking I/O: files, a synchronous SDK      | `tokio::task::spawn_blocking`                  | A pool with "an upper limit of around 500 threads". A started call "cannot be aborted", and runtime shutdown waits for it |
| CPU-bound computation                       | rayon, with a `tokio::sync::oneshot` for reply | `spawn_blocking` is "poorly suited for expensive CPU-bound computations"                                                  |
| A loop that runs forever                    | `std::thread::spawn`                           | "If a blocking operation keeps running forever, you should run it on a dedicated thread"                                  |
| A short `std::sync::Mutex` critical section | Nothing                                        | Not blocking in practice. See [Shared state and channels](#shared-state-and-channels)                                     |

([Alice Ryhl: Async: What is blocking?](https://ryhl.io/blog/async-what-is-blocking/), [`spawn_blocking`](https://docs.rs/tokio/1.54.2/tokio/task/fn.spawn_blocking.html))

To call async code from a synchronous program, build a `Runtime` and call `block_on`, as [Tokio: Bridging with sync code](https://tokio.rs/tokio/topics/bridging) shows.

### Structured concurrency and shutdown

**Give every spawned task a parent that outlives it.** `yoshua-wuyts` defines structured concurrency as a program whose structure "is guaranteed to be a tree regardless of how much concurrency is going on internally", so that "When a function returns, you know it is done doing work". A task with no parent is a "dangling task" ([Yoshua Wuyts: Tree-Structured Concurrency](https://blog.yoshuawuyts.com/tree-structured-concurrency/)). Tokio's `spawn` leaves a dangling task whenever its handle is dropped: "A `JoinHandle` _detaches_ the associated task when it is dropped" ([`JoinHandle`](https://docs.rs/tokio/1.54.2/tokio/task/struct.JoinHandle.html)).

- **Join a fixed set of futures in one task with `tokio::join!` or `try_join!`,** instead of spawning a task for each. `yoshua-wuyts` argues that tasks are "a poor fit for non-parallel concurrent execution" ([Yoshua Wuyts: Tasks are the wrong abstraction](https://blog.yoshuawuyts.com/tasks-are-the-wrong-abstraction/)). Joined futures can borrow, and they're cancelled with the task.
- **Spawn a task that must finish before shutdown on a `tokio_util::task::TaskTracker`,** and stop it with a `tokio_util::sync::CancellationToken`. "Dropping a `TaskTracker` does not abort the tasks" ([`TaskTracker`](https://docs.rs/tokio-util/0.7.20/tokio_util/task/task_tracker/struct.TaskTracker.html)), so a tracked task survives its caller's cancellation. Shut down in the Tokio guide's three steps ([Tokio: Graceful Shutdown](https://tokio.rs/tokio/topics/shutdown)):
  1. Detect the signal, usually with `tokio::signal::ctrl_c`.
  2. Tell the tasks to stop, with `cancel` on the `CancellationToken`.
  3. Wait for them, with `close` and then `wait` on the `TaskTracker`.
- **Stop every task that spawns onto the tracker, such as an accept loop, before you call `wait`.** `close` "does not prevent you from spawning new tasks", and `wait` returns once the tracker is closed and empty, so a task spawned after that isn't waited for (the same page).
- **Run an actor on the tracker.** `alice-ryhl`'s actor pattern gives state to one task and talks to it through a cloneable handle, over "a bounded channel so that the number of messages waiting in the channel don't grow without bound". When every sender drops, `recv` returns `None` and the actor shuts down. Avoid a cycle made only of bounded channels, which can deadlock ([Alice Ryhl: Actors with Tokio](https://ryhl.io/blog/actors-with-tokio/)). The post drops the `JoinHandle` from `tokio::spawn`. Spawn the actor on the tracker instead, so shutdown waits while it drains its queue.

This actor stops on Ctrl-C, handles every message still queued, and gives the drain 10 s:

```rust
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

#[tokio::main]
async fn main() {
    let token = CancellationToken::new();
    let tracker = TaskTracker::new();
    let (tx, mut rx) = mpsc::channel::<PathBuf>(64);

    tracker.spawn({
        let token = token.clone();
        async move {
            while let Some(Some(path)) = token.run_until_cancelled(rx.recv()).await {
                report(path).await;
            }
            // Cancelled, or every sender dropped: refuse new messages, then drain the queue.
            rx.close();
            while let Some(path) = rx.recv().await {
                report(path).await;
            }
        }
    });

    for path in ["Cargo.toml", "src/main.rs"] {
        if tx.send(PathBuf::from(path)).await.is_err() {
            break;
        }
    }

    tokio::signal::ctrl_c()
        .await
        .expect("the process can listen for Ctrl-C");
    token.cancel();
    tracker.close();
    if tokio::time::timeout(Duration::from_secs(10), tracker.wait())
        .await
        .is_err()
    {
        eprintln!("tasks still running after 10 s");
    }
}

async fn report(path: PathBuf) {
    let len = tokio::task::spawn_blocking(move || std::fs::metadata(path).map(|m| m.len()))
        .await
        .expect("the closure doesn't panic");
    match len {
        Ok(len) => println!("{len} bytes"),
        Err(err) => eprintln!("{err}"),
    }
}
```

The example needs `tokio = "1.54.2"` and `tokio-util = "0.7.20"` under `[workspace.dependencies]`, and in the crate, `tokio` with the `macros`, `rt-multi-thread`, `signal`, `sync`, and `time` features, and `tokio-util` with `rt`.

<!-- Verified: passes CARGO_BUILD_WARNINGS=deny cargo check and cargo clippy with the lints in templates/Cargo.toml, and cargo fmt --check with templates/rustfmt.toml, on Rust 1.100.0 with tokio 1.54.2 and tokio-util 0.7.20. Run in a crate directory and sent SIGINT, it printed both file sizes and exited with 0 (2026-12-18) -->

- **No queued message is lost.** `recv` is cancel-safe, so `run_until_cancelled` loses nothing when the token fires, and `run_until_cancelled` returns `None` once it has ([`CancellationToken`](https://docs.rs/tokio-util/0.7.20/tokio_util/sync/struct.CancellationToken.html)). `close` then refuses new sends, and the second loop handles what the queue still holds ([`Receiver::close`](https://docs.rs/tokio/1.54.2/tokio/sync/mpsc/struct.Receiver.html#method.close)).
- **The timeout ends the wait, not the work.** When `main` returns, the runtime drops, and its tasks "keep running until they yield. Then they are dropped", so they "are not guaranteed to run to completion". Its blocking calls "keep running until they return", and the runtime's `Drop` "waits forever for this" ([`Runtime`](https://docs.rs/tokio/1.54.2/tokio/runtime/struct.Runtime.html#shutdown)).

### Cancellation

**Treat every `.await` as a point where the future can be dropped, and use only cancel-safe futures in a `select!` loop.** `sunshowers` separates two properties: "cancel safety is a local property of an individual future", while cancel correctness is a property of the whole system. Select loops "are particularly prone to cancel correctness issues", but `select!` isn't the only source. `try_join!` cancels the other futures when one fails, and `let _ = fut;` drops a future without polling it ([Rain: Cancelling async Rust](https://sunshowers.io/posts/cancelling-async-rust/)). `tokio::time::timeout` drops its future too.

Apply the post's mitigations:

1. **Don't use Tokio's mutexes.** A guard held across an `.await` usually leaves an invariant broken when the future is dropped. See [Shared state and channels](#shared-state-and-channels).
2. **Use the cancel-safe form of an API.** Reserve a channel slot with `reserve` before you build the message, and write with `write_all_buf` and a cursor, not `write_all`.
3. **Drive a cancel-unsafe future to completion in its own task.** At Oxide, "a task for each HTTP request" fixed a cancellation bug, because dropping a `JoinHandle` doesn't cancel the task. Spawn it on the `TaskTracker`, which doesn't abort on drop. It still stops when the runtime drops at the end of shutdown.
4. **Pin a future outside a `select!` loop, and poll `&mut fut`,** so a cancelled branch keeps its place.

Which Tokio futures are cancel-safe comes from each one's docs ([`select!`](https://docs.rs/tokio/1.54.2/tokio/macro.select.html), [`JoinHandle`](https://docs.rs/tokio/1.54.2/tokio/task/struct.JoinHandle.html)):

| Cancel-safe                                                                                                                                                                                | Not cancel-safe                                                                                                                                                                                 |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mpsc::Receiver::recv`, `broadcast::Receiver::recv`, `watch::Receiver::changed`, `TcpListener::accept`, `AsyncReadExt::read`, `AsyncWriteExt::write`, `StreamExt::next`, `&mut JoinHandle` | `read_exact`, `read_to_end`, `read_to_string`, and `write_all` lose data. `Mutex::lock`, `RwLock::read` and `write`, `Semaphore::acquire`, and `Notify::notified` lose their place in the queue |

### Shared state and channels

**Guard short critical sections with `std::sync::Mutex`, and give a shared I/O resource to one task that you message over a bounded channel.** "Contrary to popular belief, it is ok and often preferred to use the ordinary Mutex from the standard library in asynchronous code." The async mutex's one advantage is that it can be held across an `.await`, and for an I/O resource "it is often better to spawn a task to manage the IO resource, and to use message passing" ([`tokio::sync::Mutex`](https://docs.rs/tokio/1.54.2/tokio/sync/struct.Mutex.html)). The Tokio tutorial warns that a `MutexGuard` from a crate that implements `Send` for it compiles across an `.await`, and deadlocks ([Tokio: Shared state](https://tokio.rs/tokio/tutorial/shared-state)).

- **Wrap the `Arc<Mutex<T>>` in a type with synchronous methods,** so no caller can hold the guard across an `.await`. `sunshowers` and `alice-ryhl` both point to the actor instead of a Tokio mutex, as [Structured concurrency and shutdown](#structured-concurrency-and-shutdown) describes.
- **Use `mpsc::channel(capacity)`, never `unbounded_channel`.** "Unbounded queues will eventually fill up all available memory and cause the system to fail in unpredictable ways" ([Tokio: Channels](https://tokio.rs/tokio/tutorial/channels)), and Tokio's unbounded channel works "without backpressure" ([`tokio::sync::mpsc`](https://docs.rs/tokio/1.54.2/tokio/sync/mpsc/index.html)).
- **Pick the channel by shape:** `mpsc` for a queue, `oneshot` for a reply, `broadcast` for fan-out, and `watch` for the latest value.
- **Never call `recv` on a `std::sync::mpsc` or crossbeam receiver in a task.** It blocks the thread until a message arrives, which [Blocking](#blocking) forbids. To pass messages between a task and a synchronous thread, Tokio's `tokio::sync::mpsc` docs say "you should use a bounded Tokio mpsc channel for both directions of communication", with `blocking_send` or `blocking_recv` on the synchronous side ([`tokio::sync::mpsc`: Communicating between sync and async code](https://docs.rs/tokio/1.54.2/tokio/sync/mpsc/index.html#communicating-between-sync-and-async-code)).

### Lints

**Keep the async lints at their default levels.** Clippy and rustc catch a lock or borrow held across an `.await`, a future dropped without being polled, and a future that could be an `async fn`. Task parents, bounded queues, and where blocking work runs have no lint, so check them in review.

| Lint                                                                                                                 | Group       | Default | Reports                                                                                            |
| -------------------------------------------------------------------------------------------------------------------- | ----------- | ------- | -------------------------------------------------------------------------------------------------- |
| [`async_yields_async`](https://rust-lang.github.io/rust-clippy/stable/index.html#async_yields_async)                 | correctness | deny    | An `async` block whose output is a future that's never awaited                                     |
| [`await_holding_lock`](https://rust-lang.github.io/rust-clippy/stable/index.html#await_holding_lock)                 | suspicious  | warn    | A `std::sync` or `parking_lot` `MutexGuard` held across an `.await`                                |
| [`await_holding_refcell_ref`](https://rust-lang.github.io/rust-clippy/stable/index.html#await_holding_refcell_ref)   | suspicious  | warn    | A `RefCell` borrow held across an `.await`                                                         |
| [`await_holding_invalid_type`](https://rust-lang.github.io/rust-clippy/stable/index.html#await_holding_invalid_type) | suspicious  | warn    | A type listed in `await-holding-invalid-types` in a project's `clippy.toml`, such as its own guard |
| [`let_underscore_future`](https://rust-lang.github.io/rust-clippy/stable/index.html#let_underscore_future)           | suspicious  | warn    | `let _ = fut;`                                                                                     |
| [`manual_async_fn`](https://rust-lang.github.io/rust-clippy/stable/index.html#manual_async_fn)                       | style       | warn    | `fn f() -> impl Future { async { … } }` that could be an `async fn`                                |
| [`redundant_async_block`](https://rust-lang.github.io/rust-clippy/stable/index.html#redundant_async_block)           | complexity  | warn    | `async { fut.await }`                                                                              |
| [`large_futures`](https://rust-lang.github.io/rust-clippy/stable/index.html#large_futures)                           | pedantic    | allow   | A future over `future-size-threshold`, 16384 bytes by default. The fix is `Box::pin`               |
| [`unused_async`](https://rust-lang.github.io/rust-clippy/stable/index.html#unused_async)                             | pedantic    | allow   | An `async fn` with no `.await`                                                                     |
| [`future_not_send`](https://rust-lang.github.io/rust-clippy/stable/index.html#future_not_send)                       | nursery     | allow   | An `async fn` whose future isn't `Send`                                                            |

([Clippy Lints](https://rust-lang.github.io/rust-clippy/stable/index.html))

<!-- Verified: each lint fired at the level shown on a probe, and the three allow-level lints fired under -W clippy::pedantic -W clippy::nursery, on Clippy 0.1.100 (2026-12-18) -->

A workspace that warns on `clippy::pedantic` gets `large_futures` and `unused_async` with the group. To shrink a future on stable, write each `.await` once. `tweede-golf` measured duplicated states when the same call is awaited in every arm of a `match`. Hoisting the call after the `match` removes them ([Tweede golf: Async Rust never left the MVP state](https://tweedegolf.nl/en/blog/237/async-rust-never-left-the-mvp-state)). A future also stores its arguments, so a large value passed by value makes it large too. [runtime-performance.md: Allocation and copying](runtime-performance.md#allocation-and-copying) measures the difference, and says to pass such a value by reference.

### Async in traits and closures

**Use the language feature in the left column instead of the older idiom on its right.** Each row is from the release announcement of the version shown, on the [Rust Blog](https://blog.rust-lang.org/).

| Use                                     | Release | Instead of                                                                    |
| --------------------------------------- | ------- | ----------------------------------------------------------------------------- |
| `IntoFuture`                            | 1.64    | A `send()` call at the end of a builder before `.await`                       |
| `std::pin::pin!`                        | 1.68    | `Box::pin`, which allocates, or `tokio::pin!` to pin a future for a `select!` |
| `async fn` and RPITIT in traits         | 1.75    | `#[async_trait]`, for a trait used with static dispatch                       |
| Recursive `async fn` behind indirection | 1.77    | A helper crate                                                                |
| Async closures and `AsyncFn*` bounds    | 1.85    | `\|\| async move { … }` and `Fn() -> impl Future` bounds                      |

**Pin a future for a `select!` loop with `std::pin::pin!`.** The macro pins a value "anonymously captured in local state", which inside an `async fn` is the future's own state, so it doesn't allocate. It works like `tokio::pin!` ([Rust Blog: Announcing Rust 1.68.0](https://blog.rust-lang.org/2023/03/09/Rust-1.68.0/)). Before, `Box::pin` allocates on the heap. This line is a fragment: it replaces the `pin!` line in the next example, which has the `Duration` import and the function around it.

```rust
let mut deadline = Box::pin(tokio::time::sleep(Duration::from_secs(1)));
```

After:

```rust
use std::time::Duration;

use tokio::sync::mpsc;

pub async fn drain(rx: &mut mpsc::Receiver<u32>) -> u64 {
    let mut total = 0_u64;
    let mut deadline = std::pin::pin!(tokio::time::sleep(Duration::from_secs(1)));
    loop {
        tokio::select! {
            () = &mut deadline => break,
            message = rx.recv() => match message {
                Some(n) => total = total.saturating_add(u64::from(n)),
                None => break,
            },
        }
    }
    total
}
```

Don't rely on Clippy to find every `Box::pin` that `pin!` could replace. The [`unnecessary_box_pin`](https://rust-lang.github.io/rust-clippy/stable/index.html#unnecessary_box_pin) lint has warned by default since 1.101, but only where the box is used through `.as_mut()`. It doesn't report a box used through `&mut`, as in a `select!` branch.

<!-- Verified: on Clippy 0.1.101, `unnecessary_box_pin` reported a `Box::pin` polled through `.as_mut()`, and not the `Box::pin` fragment above in the `select!` example (2026-12-26) -->

**Take an async callback as `AsyncFn`, not as `Fn` with a second type parameter for its future.** The future of `|| async {}` "is not able to borrow from the closure captures, but this does work with async closures" ([Rust Blog: Announcing Rust 1.85.0 and Rust 2024](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/)), and the same holds for the closure's arguments. Before, the callback takes an owned path, because its future can't borrow one. This is a fragment, the old signature alone: around it, the file imports `PathBuf`, the loop calls `size(path.to_path_buf())`, and a caller passes `|path: PathBuf| async move { … }`.

```rust
pub async fn total_size<F, Fut>(paths: &[&Path], size: F) -> io::Result<u64>
where
    F: Fn(PathBuf) -> Fut,
    Fut: Future<Output = io::Result<u64>>,
```

After, one bound, and the callback borrows the path:

```rust
use std::io;
use std::path::Path;

/// # Errors
/// Returns the first error from `size`.
pub async fn total_size<F>(paths: &[&Path], size: F) -> io::Result<u64>
where
    F: AsyncFn(&Path) -> io::Result<u64>,
{
    let mut total = 0_u64;
    for path in paths {
        total = total.saturating_add(size(path).await?);
    }
    Ok(total)
}

/// # Errors
/// Returns the error for the first file whose metadata can't be read.
pub async fn file_sizes(paths: &[&Path]) -> io::Result<u64> {
    total_size(paths, async |path: &Path| {
        Ok(tokio::fs::metadata(path).await?.len())
    })
    .await
}
```

The `select!` example needs `tokio` with the `macros`, `sync`, and `time` features, and the `AsyncFn` example needs its `fs` feature.

<!-- Verified: both after-examples, the `Box::pin` fragment inside a function that imports `Duration`, and the `AsyncFn` before-signature inside a full `total_size` that imports `PathBuf`, calls `size(path.to_path_buf())`, and has a caller that passes `|path: PathBuf| async move { … }`, pass CARGO_BUILD_WARNINGS=deny cargo check and cargo clippy with clippy::pedantic, on Rust 1.100.0 with tokio 1.54.2. The before-example with `F: Fn(&Path) -> Fut` and a borrowing `async move` closure fails with "lifetime may not live long enough" (2026-12-20) -->

A recursive `async fn` hasn't needed a helper crate since 1.77: box the recursive call, as in `Box::pin(recurse()).await`.

- **In a public trait, declare a `Send` variant with `#[trait_variant::make(SendName: Send)]`,** or write `fn f(&self) -> impl Future<Output = T> + Send`. A caller can't require `Send` of a bare `async fn` in a trait, so rustc's [`async_fn_in_trait`](https://doc.rust-lang.org/rustc/lints/listing/warn-by-default.html#async-fn-in-trait) lint warns on one in a public trait. The announcement: "We recommend using the `trait_variant::make` proc macro to let your users choose" ([Rust Blog: Announcing `async fn` and return-position `impl Trait` in traits](https://blog.rust-lang.org/2023/12/21/async-fn-rpit-in-traits/)). `trait-variant` is at 0.1.3, from the rust-lang organisation.
- **Keep `async-trait` for a trait you use as `dyn`.** Traits with an `async fn` "are not object-safe" (the same announcement), until the `async fn` in `dyn` traits item in [Coming next](#coming-next) reaches stable.

## Coming next

These are unstable on nightly as of 2026-12-26, so don't use them yet:

- `async fn` in `dyn` traits ([rust-lang/rust#133119](https://github.com/rust-lang/rust/issues/133119)). It replaces `async-trait` once it's stable.
- Return type notation ([rust-lang/rust#109417](https://github.com/rust-lang/rust/issues/109417)), which lets a caller write `T::f(..): Send`. Once it's stable, a public trait can use a bare `async fn`, and callers add `Send` where they need it.
- Async drop ([rust-lang/rust#126482](https://github.com/rust-lang/rust/issues/126482)).
- `AsyncIterator` ([rust-lang/rust#79024](https://github.com/rust-lang/rust/issues/79024)). Until it lands, use `futures::Stream` and `StreamExt`.
- Pin ergonomics, `&pin mut` ([rust-lang/rust#130494](https://github.com/rust-lang/rust/issues/130494)).

## Sources

- **`alice-ryhl`:** the blocking rule and where blocking work goes, and the actor pattern.
- **`corrode`:** when to use async, and Tokio as the runtime.
- **`yoshua-wuyts`:** structured concurrency, and joining futures in one task.
- **`tokio-blog`:** how Tokio's budget works, graceful shutdown with `TaskTracker` and `CancellationToken`, the `Send` guard deadlock, unbounded channels, and bridging with sync code.
- **`sunshowers`:** cancel safety and cancel correctness, and the four mitigations.
- **`rust-docs`:** the Book on threads and async, the Reference on `.await`, and Clippy's lint list.
- **`rust-blog`:** the release announcements for the async language features, and `trait_variant`.
- **`tweede-golf`:** future size and duplicated `.await` states.
