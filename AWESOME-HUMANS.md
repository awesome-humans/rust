# Awesome humans

These are the vetted sources behind every opinion in this repository. An opinion can use content only if it traces to a source listed here, or cites a reserved `house:<profile>` ID described below.

To propose a source, [suggest it for vetting](https://github.com/awesome-humans/website/issues/new?template=suggest-source.yml&ecosystem=Rust). If you're a listed source and don't want your work cited, [ask to opt out](https://github.com/awesome-humans/website/issues/new?template=opt-out.yml). For how both work, see [Want in or out?](https://awesome-humans.net/want-in-or-out/)

## Admission criteria

Every awesome-humans ecosystem admits a source by the same rules, in [awesome-humans/website: Admission criteria](https://github.com/awesome-humans/website/blob/main/pages/conventions/admission-criteria.md). Read it before you vet a source or cite one. It defines the track record a source needs, the reserved `house:` prefix, the `**Discovery-only.**` and `**Corroborate.**` markings, and the references an opinion can link without vetting. This roster applies them this way:

- **Independence:** `ferrous-systems`, `tokio-blog`, and `tweede-golf` each record a usage limit under [Source notes](#source-notes). `armin-ronacher`, `kobzol`, `predrag`, `sunshowers`, and `william-woodruff` each record a conflict, where an opinion might recommend their own crate.
- **Dormancy:** `burntsushi` is admitted on documentation written in a repository.
- **References:** A RustSec advisory also qualifies as a reference for the vulnerability it describes, and an accepted RFC in the RFC Book for the design it specifies.

### How the roster is organised

- **IDs:** Each source has a stable `id`, which `sources:` metadata uses.
- **Order:** Rows in every roster table, and the sections under [Source notes](#source-notes), are sorted by `id`. Insert a new source in order.
- **Tables:** A row holds only what identifies a source: its ID, its kind, where to read it, what it covers, and how far back it goes.
- **Kind:** `person` or `publication`. A newsletter or link blog that one person writes is still a `publication`. A person's Source link text starts with their name, as in `Ralf Jung: Ralf's Ramblings`, because the site takes the name from it.
- **Notes:** The evidence behind a row goes in its notes section, in the shape [Source notes](#source-notes) describes, one sentence per line. Rows stay short, and a reworded sentence shows in a diff as that one sentence.
- **Decision log:** Entries run newest first, so add each one at the top, under the header row. Each entry gives the decision and the fact behind it. The evidence is in the source's notes and the pull request. It's the only table Prettier doesn't align: `<!-- prettier-ignore -->` stops one long Detail cell from realigning every row.

## Citable: quotable in opinions and templates

Every source here meets all four criteria. The `Since` column shows the length of each record, and any independence concern, conflict of interest, or usage limit is in the source's section under [Source notes](#source-notes).

The table lists 26 sources: 15 people and 11 publications.

| id                  | Kind        | Source                                                                                                                                              | Focus                                                                       | Since |
| ------------------- | ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- | ----- |
| `alice-ryhl`        | person      | [Alice Ryhl](https://ryhl.io/blog/)                                                                                                                 | Tokio and async design, Rust for Linux, smart pointers and in-place init    | 2020  |
| `anssi-rust`        | publication | [ANSSI: Secure Rust Guidelines](https://anssi-fr.github.io/rust-guide/)                                                                             | Secure development, `unsafe`, FFI, tooling for security-critical software   | 2018  |
| `armin-ronacher`    | person      | [Armin Ronacher: Thoughts and Writings](https://lucumr.pocoo.org/)                                                                                  | `unsafe` and `std` pitfalls, serialization, dependencies, library design    | 2012  |
| `awesome-rust`      | publication | [awesome-rust](https://github.com/rust-unofficial/awesome-rust)                                                                                     | Curated crate and tool list                                                 | 2014  |
| `blessed-rs`        | publication | [Blessed.rs](https://blessed.rs/crates)                                                                                                             | Hand-picked default crates by task                                          | 2022  |
| `burntsushi`        | person      | [Andrew Gallant: burntsushi.net](https://burntsushi.net/) and the [Jiff design documents](https://github.com/BurntSushi/jiff/blob/master/DESIGN.md) | Error handling, regex and text search internals, datetime API design        | 2014  |
| `corrode`           | person      | [Matthias Endler: corrode.dev](https://corrode.dev/blog/) and [endler.dev](https://endler.dev/)                                                     | API design, defensive programming, standard library pitfalls, compile times | 2017  |
| `fasterthanlime`    | person      | [Amos Wenger: fasterthanli.me](https://fasterthanli.me/articles)                                                                                    | Long-form deep dives: async, networking, compilation, serialization         | ~2019 |
| `ferrous-systems`   | publication | [Ferrous Systems blog](https://ferrous-systems.com/blog/)                                                                                           | Embedded and safety-critical Rust, compiler internals                       | 2018  |
| `kobzol`            | person      | [Jakub Beránek: Kobzol's blog](https://kobzol.github.io/)                                                                                           | Compiler and build performance, binary size, PGO, Cargo profiles            | 2020  |
| `lib-rs`            | publication | [lib.rs](https://lib.rs/)                                                                                                                           | Quality-ranked crate index                                                  | 2018  |
| `matklad`           | person      | [Alex Kladov: matklad](https://matklad.github.io/)                                                                                                  | Project structure, `xtask`, testing, compiler and IDE architecture          | 2017  |
| `niko-matsakis`     | person      | [Niko Matsakis: Baby Steps](https://smallcultfollowing.com/babysteps/)                                                                              | Borrow checker and trait solving, async design, language direction          | 2011  |
| `nnethercote`       | person      | [Nicholas Nethercote: The Rust Performance Book](https://nnethercote.github.io/perf-book/) and [blog](https://nnethercote.github.io/)               | Program and compiler performance, profiling, allocations, build times       | 2020  |
| `predrag`           | person      | [Predrag Gruevski: predr.ag](https://predr.ag/blog/)                                                                                                | SemVer and API compatibility, sealed traits, Cargo features                 | 2022  |
| `ralf-jung`         | person      | [Ralf Jung: Ralf's Ramblings](https://www.ralfj.de/blog/)                                                                                           | `unsafe` and undefined behaviour, Miri, aliasing and the memory model       | 2015  |
| `raph-levien`       | person      | [Raph Levien](https://raphlinus.github.io/) and posts on the [Linebender blog](https://linebender.org/blog/)                                        | 2D graphics and GPU compute, UI architecture, SIMD                          | 2017  |
| `rust-blog`         | publication | [Rust Blog](https://blog.rust-lang.org/) and [Inside Rust](https://blog.rust-lang.org/inside-rust/)                                                 | Release announcements, language and compiler status, security advisories    | 2014  |
| `rust-docs`         | publication | [Rust documentation](https://doc.rust-lang.org/): the Book, Reference, Rustonomicon, Edition Guide, Cargo Book, Clippy, and `std`                   | Official documentation: language, Cargo, lints, and the standard library    | 2015  |
| `rust-patterns`     | publication | [Rust Design Patterns](https://rust-unofficial.github.io/patterns/)                                                                                 | Idioms, design patterns, and anti-patterns                                  | 2015  |
| `sunshowers`        | person      | [Rain: sunshowers.io](https://sunshowers.io/)                                                                                                       | Async cancellation, testing and `cargo-nextest`, Unix process behaviour     | 2020  |
| `this-week-in-rust` | publication | [This Week in Rust](https://this-week-in-rust.org/)                                                                                                 | Weekly newsletter aggregation                                               | 2013  |
| `tokio-blog`        | publication | [Tokio blog](https://tokio.rs/blog) and [tutorial](https://tokio.rs/tokio/tutorial)                                                                 | The Tokio runtime, axum, tracing, runtime tooling                           | 2017  |
| `tweede-golf`       | publication | [Tweede golf blog](https://tweedegolf.nl/en/blog)                                                                                                   | Embedded and async Rust, memory-safe infrastructure, compiler work          | 2019  |
| `william-woodruff`  | person      | [William Woodruff: ENOSUCHBLOG](https://blog.yossarian.net/)                                                                                        | GitHub Actions and supply chain security, packaging, Rust tooling           | 2015  |
| `yoshua-wuyts`      | person      | [Yoshua Wuyts](https://blog.yoshuawuyts.com/)                                                                                                       | Async and effects design, iterators, structured concurrency, WebAssembly    | 2016  |

## Watch list: track record still forming, or previously strong but now dormant

A watch-list source is never cited. `just validate-sources` rejects a watch-list ID in any `sources:` list, however good the back catalogue. Use these sources for discovery and cross-checking: follow a claim you find here to a citable source, and cite that. `vet-source` re-evaluates them when a blocker might have cleared.

| id                   | Kind        | Source                                                                                                                  | Focus                                                     | Since |
| -------------------- | ----------- | ----------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------- | ----- |
| `api-guidelines`     | publication | [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)                                                      | Library API design conventions                            | 2014  |
| `effective-rust`     | person      | [David Drysdale: Effective Rust](https://www.lurklurk.org/effective-rust/)                                              | Idiomatic Rust: types, traits, dependencies, tooling, FFI | 2021  |
| `jon-gjengset`       | person      | [Jon Gjengset: Rust for Rustaceans](https://rust-for-rustaceans.com/)                                                   | Intermediate and advanced Rust: API design, `unsafe`      | 2016  |
| `luca-palmieri`      | person      | [Luca Palmieri](https://lpalmieri.com/posts/) and posts on the [Mainmatter blog](https://mainmatter.com/blog/tag/rust/) | Web backends, error handling, testing, telemetry          | 2020  |
| `mara-bos`           | person      | [Mara Bos](https://blog.m-ou.se/) and [Rust Atomics and Locks](https://mara.nl/atomics/)                                | Atomics and memory ordering, `std` internals              | 2020  |
| `ms-rust-guidelines` | publication | [Microsoft: Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)                                    | Coding standards for application and library teams        | 2025  |
| `sabrina-jewson`     | person      | [Sabrina Jewson](https://sabrinajewson.org/blog)                                                                        | Lifetimes, GATs, error design, async destructors          | 2022  |
| `without-boats`      | person      | [withoutboats: without.boats](https://without.boats/blog/)                                                              | Async and await design, `Pin`, generators                 | 2017  |

## Named references

The [admission criteria](https://github.com/awesome-humans/website/blob/main/pages/conventions/admission-criteria.md#reserved-ids-markings-and-references) define a reference and the rules for citing one. They also define a reference fact, which a reference supports without a roster source. For a choice or a judgement, a reference only corroborates a roster source. A reference never appears in `sources:`. A crate's or tool's own material already qualifies when an opinion names it, such as its repository (`rust-lang/cargo` or `rust-lang/rust-clippy`), its docs.rs page, or its crates.io page, so it isn't listed here. This roster also names:

- **[rust-lang/rfcs](https://github.com/rust-lang/rfcs):** The RFC for a language, Cargo, or library feature an opinion names, for how the feature behaves, not whether to use it. Link its page in [the RFC Book](https://rust-lang.github.io/rfcs/), such as `https://rust-lang.github.io/rfcs/2383-lint-reasons.html`.
- **[rust-lang/rust](https://github.com/rust-lang/rust):** The tracking issue or stabilisation pull request for a feature or lint an opinion names, for when it shipped or what still blocks it.
- **[rust-lang/libs-team](https://github.com/rust-lang/libs-team):** The API change proposal for a `std` addition an opinion names, for what it adds and the problem it solves.
- **[rustsec/advisory-db](https://github.com/rustsec/advisory-db):** The RustSec advisory for a crate an opinion names, for what's affected and which version fixes it. Link its page on [rustsec.org](https://rustsec.org/advisories/), such as `https://rustsec.org/advisories/RUSTSEC-2020-0071.html`.

The repositories behind `rust-docs`, such as `rust-lang/reference` and `rust-lang/book`, aren't references. Cite the published page as `rust-docs`.

## Opted out

A source moves here when its author asks to stop being cited. Its row keeps the same five columns, and its section under [Source notes](#source-notes) goes. The ID stays reserved, so a later suggestion of the source is turned away, and `just validate-sources` rejects it in any `sources:` list. An opt-out from any awesome-humans ecosystem covers this one too, so `vet-source` reads every other ecosystem's Opted out section before admitting anyone. Opting back in is a suggestion like any other, and the source leaves this section only on admission. For the policy, see [Want in or out?](https://awesome-humans.net/want-in-or-out/)

No source has opted out.

## Source notes

Each section holds the evidence behind a row: the track record, what a citation can rest on, and any conflict to declare. Each source has at most one section, sorted by ID. A source with nothing to record has none.

Write each section in this shape:

1. **Verdict:** Open with the verdict in a line or two. For a watch-listed source, say what blocks it. A short note stops here.
2. **Labelled bullets:** A longer note continues with one `**Label:**` bullet per criterion or rule that has something to record, in this order, leaving out empty labels:
   1. **Scope**
   2. **Longevity** or **Dormancy**
   3. **Depth**
   4. **Accuracy**
   5. **Authorship**
   6. **Independence**
   7. **Conflict of interest**
   8. **Cite** for a citable source, or **Use** for a watch-listed one
   9. **Re-evaluate**
3. **One sentence per line:** Put each sentence on its own line, indented under its bullet, so a reworded sentence shows in a diff as that one sentence.

The check reads markings from the whole section, heading included, so `**Discovery-only.**` or `**Corroborate.**` in either place marks the source.

### `alice-ryhl`: Citable

Citable on async and Tokio design, and on the Rust for Linux abstractions, from a Tokio maintainer.

- **Longevity:** Rust writing since [2020-08-15](https://ryhl.io/blog/temporary-shared-mutation/), at one to three posts a year.
  The longest gap in the last three years is about eight months, from 2023-11-01 to 2024-07-11.
- **Depth:** ["Actors with Tokio"](https://ryhl.io/blog/actors-with-tokio/) works through handles, backpressure, and shutdown.
  ["Async: What is blocking?"](https://ryhl.io/blog/async-what-is-blocking/) gives a measurable rule for how long a task may run between `.await` points.
- **Cite:** The async and Tokio posts for practice.
  The 2024 to 2025 posts are RFCs and design write-ups for the Rust project, such as `#[derive(SmartPointer)]` and in-place initialization, so cite them for design, never as stable Rust.
- **Re-evaluate:** The latest post is from 2025-11-05.
  If nothing follows by 2026-11-05, check whether the design writing continues elsewhere before demoting.

### `anssi-rust`: Citable

Citable for `security.md`: a government security agency's rule-and-rationale guide, maintained since 2018.

- **Longevity:** First commit 2018-12-13, with content changes through 2026-04-07.
- **Depth:** Each rule states a requirement and its rationale, with examples, but no measurements.
- **Cite:** Rules by their ID.
  The guide calls itself unstable and recommends no edition, though it names Rust 2021, Rust 2024, and Clippy's stable release, 1.29, so check a rule against `rust-docs` before an opinion rests on it.

### `api-guidelines`: Watch list

Dormant: the last change beyond a fixed link is from 2024-03, and nothing since 2025-07-08.

- **Dormancy:** The guidelines call themselves "still in development", and nothing reflects the 2021 or 2024 edition.
- **Use:** As a checklist for discovery. Cite the rule's current treatment in `rust-docs` or a citable source instead.
- **Re-evaluate:** When the guidelines change again, or when `ms-rust-guidelines`, which builds on them, qualifies.

### `armin-ronacher`: Citable

Citable on the Rust posts, with a conflict on Armin Ronacher's own crates, `insta` among them.

- **Scope:** The posts the blog tags `rust`, 30 since 2012.
  Most posts since 2025 are on AI agents and company building, which are out of scope.
- **Longevity:** Rust writing since [2012-10-18](https://lucumr.pocoo.org/2012/10/18/such-a-little-thing/), sparse from 2016 to 2020, then one to six posts a year from 2021-11 to 2025-03, and three since 2026-09.
  The latest is from 2026-12-13.
  Between 2025-03-27 and 2026-09-29 the only Rust-tagged post is about porting MiniJinja to Go.
- **Depth:** ["Abolish Lock Poisoning"](https://lucumr.pocoo.org/2026/11/25/poisoning/) argues from deadlocks and outages in named projects' code.
  ["You Can't Do That: Abstracting over Ownership in Rust with Higher-Rank Type Bounds"](https://lucumr.pocoo.org/2022/9/11/abstracting-over-ownership/) works from a compiler error to a bound that abstracts over borrowed and owned values, and says where it still fails.
  ["MiniJinja: Learnings from Building a Template Engine in Rust"](https://lucumr.pocoo.org/2024/8/27/minijinja/) works through the engine's design decisions.
- **Accuracy:** ["Uninitialized Memory: Unsafe Rust is Too Hard"](https://lucumr.pocoo.org/2022/1/30/unsafe-rust/) was rewritten after a reader showed its example was wrong, and says so at the top, crediting the reader.
- **Conflict of interest:** Author of `insta`, `minijinja`, and `deser`, among other crates.
  Never cite Armin Ronacher alone on adopting one of them, such as `insta` for snapshot tests, or `deser` over `serde`.
- **Cite:** For how something works and where it can fail.
  Posts such as "Abolish Lock Poisoning" and "Build It Yourself" argue a position, so cite them as an argument, and never alone on a change to Rust that hasn't shipped.

### `awesome-rust`: Citable, **Discovery-only.**

A curated list of crates and tools since 2014-07-17, still taking additions in 2026-10.
Its [contribution rules](https://github.com/rust-unofficial/awesome-rust/blob/main/CONTRIBUTING.md) gate entries on popularity, such as 50 GitHub stars or 2,000 downloads, not on review.

### `blessed-rs`: Citable, **Discovery-only.**

A hand-curated guide to default crates, maintained by Nico Burns since 2022-03-13, with updates through 2026-08-03.
It makes editorial calls between crates, so follow each to the crate's own material and a roster source.

### `burntsushi`: Citable

Citable on error handling, regex and text search, and datetime design, under the dormancy exception.

- **Dormancy:** The blog's latest technical post is from 2023-07-05.
  The writing continues in the Jiff documentation: [`COMPARE.md`](https://github.com/BurntSushi/jiff/blob/master/COMPARE.md) gained new benchmarks on 2026-01-05 and an updated comparison with `time` on 2026-02-06, both written by Andrew Gallant.
- **Depth:** ["Regex engine internals as a library"](https://burntsushi.net/regex-internals/) is a guided tour of the `regex-automata` design.
  ["Error Handling in Rust"](https://burntsushi.net/rust-error-handling/) and ["Using unwrap() in Rust is Okay"](https://burntsushi.net/unwrap/) reason from invariants to rules.
- **Conflict of interest:** Author of `regex`, `ripgrep`, and `jiff`.
  Never cite Andrew Gallant alone on adopting `jiff` over `chrono` or `time`.
- **Cite:** "Error Handling in Rust" dates from 2015, before `?` and the error crates in use today, so cite it for the reasoning, not its code.
- **Re-evaluate:** If the Jiff documentation goes a year without new writing.

### `corrode`: Citable

Citable on practical Rust, with a consultancy conflict on whether to adopt Rust at all.

- **Scope:** Covers both corrode.dev and Matthias Endler's personal blog, endler.dev, where the Rust writing goes back to 2017.
- **Depth:** ["Tips for Faster Rust Compile Times"](https://endler.dev/2020/rust-compile-times/) is practical and measured.
  The corrode posts on standard library sharp edges and defensive programming give rules with code.
- **Conflict of interest:** corrode is a Rust consultancy that sells migration, training, and mentoring.
  Several posts argue for adopting Rust, so never cite it alone on that question.
  Endler also maintains `lychee`, the link checker this repository uses.
- **Cite:** The technical posts.
  Most endler.dev posts since 2026 are on careers and craft, which are out of scope.

### `effective-rust`: Watch list

Dormant: the book came out in print in 2024-04, and no later writing was found.

- **Dormancy:** No edition covers Rust 2024, and the author publishes nowhere else on Rust.
- **Use:** Its 35 items for discovery and cross-checking.
- **Re-evaluate:** On a revised edition or new writing.

### `fasterthanlime`: Citable

Citable on long-form technical articles, text only.

- **Scope:** Articles only. The videos are out of scope.
  Some articles start as sponsor early access, so cite only an article that's public.
- **Longevity:** Articles since 2013, with Rust the main subject since about 2019.
  The latest is from 2025-12-31, which keeps the source inside the dormancy line until 2026-12-31.
- **Conflict of interest:** Funded by sponsors, and articles promote Amos Wenger's own crates, such as `facet`.
  Never cite the source alone on adopting one of them.
- **Re-evaluate:** If no public article appears by 2026-12-31.

### `ferrous-systems`: Citable

Citable on engineering posts, with a vendor limit.

- **Depth:** ["Query cycles: A compiler murder mystery"](https://ferrous-systems.com/blog/query-cycles-a-compiler-murder-mystery/) traces a hung build to three interacting query-cycle bugs.
- **Independence:** Ferrous Systems sells Ferrocene, a qualified toolchain, with training and consulting.
  About half of the 2025 to 2026 posts are product announcements, events, and hiring, and engineering posts end with sales links.
- **Cite:** Engineering posts for how something works.
  Never cite it on adopting Ferrocene, or on whether a project needs a qualified toolchain.

### `jon-gjengset`: Watch list

Blocked on scope: the written Rust work is one book, from 2021, and the rest is video.

- **Dormancy:** The blog's last Rust post is from 2017-05-10.
- **Accuracy:** The book's [errata page](https://rust-for-rustaceans.com/) lists 37 corrections, the latest reported 2026-01-04, which is a strong record.
- **Use:** The book for discovery and cross-checking.
- **Re-evaluate:** On a second edition or new written work.

### `kobzol`: Citable

Citable on compiler and build performance, binary size, and PGO, with a conflict on `cargo-pgo` and `cargo-wizard`.

- **Longevity:** Since 2020-07-31, with 13 posts in 2025 and the latest on 2026-09-30.
  The longest gap in the last three years is about eight months, from 2024-03-15 to 2024-11-12.
- **Depth:** ["What part of Rust compilation is the bottleneck?"](https://kobzol.github.io/rust/rustc/2024/03/15/rustc-what-takes-so-long.html) profiles the 100 most popular crates in 12 configurations, and splits the time into frontend, backend, and linker.
  ["Process spawning performance in Rust"](https://kobzol.github.io/rust/2024/01/28/process-spawning-performance-in-rust.html) traces slow spawns on a cluster to `fork` cost growing with the parent's memory, and checks it against a second language.
  ["Making Rust binaries smaller by default"](https://kobzol.github.io/rust/cargo/2024/01/23/making-rust-binaries-smaller-by-default.html) explains why release builds carried the standard library's debuginfo, and the change that stopped it.
- **Accuracy:** Posts add EDIT notes when a reader finds a gap, such as the 2024-03-15 post's note that its binary-versus-library split was misleading, and the 2026-06-21 post's credited correction.
- **Independence:** Funded to work on upstream Rust, by Futurewei and then a Sovereign Tech Fellowship from 2026-06, and maintains the Rust compiler benchmark suite.
  Nothing on the blog is sold.
- **Conflict of interest:** Author of `cargo-pgo` and `cargo-wizard`, which posts present.
  Never cite Jakub Beránek alone on adopting either.
- **Cite:** For measured claims about compile time, binary size, and runtime performance, and how the compiler gets them.
  The maintenance reports list pull requests, so cite the posts instead.

### `lib-rs`: Citable, **Discovery-only.**

An alternative crates.io front end, announced 2018-06-04 and maintained by one person.
It ranks crates by reverse dependencies, maintenance, and documentation, [as its About page describes](https://lib.rs/about), which helps find candidates but isn't a recommendation.

### `luca-palmieri`: Watch list

Dormant: the latest post is from 2025-02.

- **Dormancy:** Neither lpalmieri.com nor the Mainmatter blog has a post by Luca Palmieri since 2025-02.
  The Pavex repository's 2025 to 2026 changes are maintenance, not new documentation.
- **Use:** _Zero To Production in Rust_ and the error handling posts, for discovery.
- **Re-evaluate:** When the writing resumes.

### `mara-bos`: Watch list

Dormant: the latest blog post is from 2023-12-05.

- **Dormancy:** _Rust Atomics and Locks_ (2023-01) is the latest long-form writing, and no later writing was found.
- **Use:** The book, free to read online, for discovery and cross-checking on atomics and memory ordering.
- **Re-evaluate:** When the writing resumes.

### `matklad`: Citable

Citable on project structure, `xtask`, testing, and software design.

- **Longevity:** About 240 posts from 2017-03-12 to 2026-10-07.
- **Cite:** The Rust posts and the general design posts that apply to Rust.
  Most posts since 2024 are on Zig or general craft, so an opinion on a Rust detail needs a Rust post.

### `ms-rust-guidelines`: Watch list

Short on longevity: the repository's first commit is from 2025-08-11.

- **Use:** For discovery. Version 2026.6, released 2026-09-25, adds guidance on macros, performance, FFI, and agent-assisted coding.
- **Re-evaluate:** After 2027-08-11.

### `niko-matsakis`: Citable

Citable on language design and direction.

- **Longevity:** Since 2011-12-02, with 22 posts in 2025 and the latest on 2026-10-14.
- **Depth:** Design reasoning on the borrow checker, trait solving, and async.
- **Cite:** For how the language works and where it's going.
  Most posts are proposals, such as ["Battery packs"](https://smallcultfollowing.com/babysteps/blog/2026/07/15/battery-packs/), so never cite a proposal as current Rust.
  Use a "Coming next" note for a proposal.

### `nnethercote`: Citable

Citable on performance, with measurements in both the book and the blog.

- **Scope:** Covers The Rust Performance Book, first published in 2020-11, and Nicholas Nethercote's blog.
- **Longevity:** The book has updates through 2026-04-23, and the blog runs from 2021 to 2026-09-30.
  The longest gap in the last three years is about nine months, from 2024-03-06 to 2024-12-19.
- **Depth:** The [Heap Allocations](https://nnethercote.github.io/perf-book/heap-allocations.html) chapter works from DHAT output to a general rule.
  ["How much code does that proc macro generate?"](https://nnethercote.github.io/2025/06/26/how-much-code-does-that-proc-macro-generate.html) measures the code `serde`'s derive generates.

### `predrag`: Citable

Citable on SemVer and API compatibility, with a conflict on `cargo-semver-checks`.

- **Longevity:** Rust writing since 2022-02-03, and the latest post is from 2026-08-15.
- **Depth:** "A definitive guide to sealed traits in Rust" and the posts on how Cargo features break compatibility are practical and exact.
- **Conflict of interest:** Author of `cargo-semver-checks`, which many posts are built around.
  Never cite Predrag Gruevski alone on adopting it.
- **Cite:** Not the 2026-04-01 or other April Fools posts.

### `ralf-jung`: Citable

The reference on `unsafe` Rust semantics, undefined behaviour, and Miri.

- **Longevity:** Since 2015-10-08, and the latest post is from 2026-03-13.
  The longest gap in the last three years is about six and a half months, from 2023-06 to 2023-12.
- **Cite:** For `unsafe` code and its rules.
  Where a post describes a proposed model, such as Tree Borrows, say whether the Reference has adopted it.

### `raph-levien`: Citable

Citable on graphics, GPU compute, UI architecture, and SIMD, with the writing moved to the Linebender blog.

- **Dormancy:** The personal blog's latest post is from 2025-03-21.
  The writing continues on the Linebender blog, where Raph Levien wrote "A plan for SIMD" (2025-06-06), "Linebender in 2026 Q1" (2026-04-19), and a post on hyperbezier curves (2026-08-08).
- **Accuracy:** Publishes retrospectives on failed or replaced projects, such as the xi-editor retrospective.
- **Conflict of interest:** Leads the Linebender projects, including Xilem, Vello, and `kurbo`.
  Never cite Raph Levien alone on adopting one of them.
- **Cite:** Not the 2023-04-01 April Fools post, "Moving from Rust to C++".

### `rust-blog`: Citable

The Rust project's canonical record of what shipped in each release.

- **Cite:** Release announcements for what changed and when.
  Inside Rust posts on process and governance make no technical claim.

### `rust-docs`: Citable

The Rust project's official documentation.

- **Accuracy:** The [Rustonomicon](https://doc.rust-lang.org/nomicon/) says it's incomplete in places, and that the Reference is more correct where the two disagree.
- **Cite:** The Reference before the Rustonomicon on language rules, and the Book for the idiom it teaches.
  Check the Book's stated Rust version before citing a version-specific claim.

### `rust-patterns`: Citable, **Corroborate.**

Marked for uneven depth: community-written, maintained, and shallow in places.

- **Longevity:** Since 2015-08-30, with a new pattern on 2025-12-14 and changes through 2026-09-21.
- **Depth:** Each entry lists trade-offs, but argues in prose without measurements.

### `sabrina-jewson`: Watch list

Dormant: the latest of six posts is from 2024-09-22.

- **Accuracy:** "Why the 'Null' Lifetime Does Not Exist" includes a correction, dated 2023-07-22, that credits the reader who found the mistake.
- **Re-evaluate:** When the writing resumes.

### `sunshowers`: Citable

Citable on async cancellation, testing, and process behaviour, with a conflict on `cargo-nextest`.

- **Longevity:** Since 2020-08-22, and the latest Rust post is from 2026-06-02.
  The longest gap between Rust posts in the last three years is about ten months, from 2023-10-09 to 2024-08-04.
- **Depth:** ["Cancelling async Rust"](https://sunshowers.io/posts/cancelling-async-rust/) separates cancel safety from cancel correctness, with mitigations for `select!` and Tokio's mutexes.
- **Accuracy:** "Cancelling async Rust" fixed a code sample on 2025-10-24, crediting the reader who found the bug.
- **Conflict of interest:** Rain writes `cargo-nextest`, and posts such as "Why nextest is process-per-test" argue for its design.
  Never cite them alone on adopting it.
  This repository's own checks run on `cargo-nextest`.
- **Cite:** The Rust posts. Many other posts are personal essays, which are out of scope.

### `this-week-in-rust`: Citable, **Discovery-only.**

A weekly newsletter since 2013-06-07, at issue 673 on 2026-10-14.

### `tokio-blog`: Citable

Citable on how Tokio works, with a project limit.

- **Depth:** ["Introducing dial9"](https://tokio.rs/blog/2026-03-18-dial9) works from production traces to scheduling delays and lock contention.
  The tutorial explains futures and the runtime in worked steps, but gives no date or Tokio version.
- **Independence:** A project's view of itself: since 2025, most posts announce TokioConf, Toasty, or Topcoat.
- **Cite:** How Tokio and axum work.
  Never cite it on whether to adopt Tokio or any other tokio-rs crate, axum included.
  One exception: cite it on using `tokio-util`'s `TaskTracker` and `CancellationToken`, once another roster source supports adopting Tokio.
  They're built in the [tokio-rs/tokio](https://github.com/tokio-rs/tokio/tree/master/tokio-util) repository and only extend Tokio's task API.
  Choosing them over Tokio's own types, such as `JoinSet`, picks between two tokio-rs options, so the project has no stake in the choice.
  The rest of `tokio-util`, such as its codecs, keeps the limit, because crates outside tokio-rs compete with it.
  Check a tutorial claim against the current docs.rs pages, because the tutorial names no version.

### `tweede-golf`: Citable

Citable on engineering posts, with a vendor limit.

- **Longevity:** Rust posts since 2019-02-20, monthly through 2026-10-14.
- **Depth:** ["Async Rust never left the MVP state"](https://tweedegolf.nl/en/blog/237/async-rust-never-left-the-mvp-state/) measures async state machine sizes and proposes compiler fixes.
- **Independence:** A Rust consultancy that sells engineering, training, and consulting.
  Some posts are client case studies or ask for funding, and many end with a sales link.
- **Cite:** Engineering posts for how something works.
  Never cite it on adopting a product or service it sells, or alone on adopting Rust.

### `william-woodruff`: Citable

Citable on GitHub Actions and supply chain security, with a conflict on `zizmor` and trusted publishing.

- **Scope:** The security, Rust, and tooling posts on ENOSUCHBLOG.
  Posts on music, cycling, and personal news are out of scope.
- **Longevity:** 209 posts from 2015-02-10 to 2026-12-07, at 8 to 31 a year.
  The 37 posts tagged `security` run the whole span, and 8 posts appeared in 2026.
- **Depth:** ["zizmor would have caught the Ultralytics workflow vulnerability"](https://blog.yossarian.net/2024/12/06/zizmor-ultralytics-injection) traces a compromise from a `pull_request_target` trigger and a template injection to a poisoned cache and malicious releases.
  ["Bypassing GitHub Actions policies in the dumbest way possible"](https://blog.yossarian.net/2025/06/11/github-actions-policies-dumb-bypass) shows that a local action escapes the allow list.
  ["We should all be using dependency cooldowns"](https://blog.yossarian.net/2025/11/21/We-should-all-be-using-dependency-cooldowns) and its [follow-up](https://blog.yossarian.net/2025/12/13/cooldowns-redux) reason from recent supply chain attacks to a policy, and answer the objections.
- **Accuracy:** Posts carry dated updates when the facts change.
  The Ultralytics post added a later analysis that corrected which pull request carried the exploit, and the policy bypass post records GitHub's documentation change of 2025-06-13.
- **Independence:** A personal blog.
  William Woodruff worked at Trail of Bits, a security consultancy, until 2025-06, and has worked at Astral, which builds Python tooling, since then.
- **Conflict of interest:** Author of `zizmor`, which several posts introduce or argue for.
  Never cite William Woodruff alone on adopting it.
  This repository's own checks run `zizmor`.
  William Woodruff also built much of trusted publishing for PyPI, as [PyPI's announcement](https://blog.pypi.org/posts/2023-04-20-introducing-trusted-publishers/) credits, and co-wrote the crates.io design, as [rust-lang/rfcs#3691](https://github.com/rust-lang/rfcs/pull/3691) credits.
  Never cite William Woodruff alone on adopting trusted publishing.
- **Cite:** The security posts for how an attack works and what a workflow should avoid.
  The `dear-github` posts ask GitHub for changes, so never cite one as current GitHub behaviour.

### `without-boats`: Watch list

Dormant: the latest post is from 2024-10-25.

- **Use:** The async and `Pin` design writing, for how those features came to be.
- **Re-evaluate:** When the writing resumes.

### `yoshua-wuyts`: Citable

Citable on async and effects design, from 177 posts since 2016.

- **Depth:** Mostly language design: effects, linear types, and in-place initialization.
  A minority is practical, such as "A Survey of Every Iterator Variant" and the `futures-concurrency` posts.
- **Conflict of interest:** Maintains `futures-concurrency`, and took part in the keyword generics initiative.
  Never cite Yoshua Wuyts alone on adopting `futures-concurrency`, or on a proposal of their own.
- **Cite:** For design and mechanism.
  Never cite a proposal as current Rust. Use a "Coming next" note.

## Decision log

<!-- prettier-ignore -->
| Date | Decision | Detail |
| --- | --- | --- |
| 2026-12-20 | Admitted `armin-ronacher` | Rust writing since 2012, latest 2026-12-13, with a correction on record. Conflict recorded: author of `insta` |
| 2026-12-20 | Admitted `william-woodruff` | Security writing since 2015, with 8 posts in 2026. Conflict recorded: author of `zizmor`, and co-author of trusted publishing on PyPI and crates.io |
| 2026-12-20 | Admitted `kobzol` | Writing since 2020-07, latest 2026-09, with measured compiler and build performance work. Conflict recorded: author of `cargo-pgo` and `cargo-wizard` |
| 2026-12-18 | Harvested 2026-10-18 to 2026-12-18 (no roster change) | The first harvest, so the window starts on the roster's vetting date, as awesome-humans/rust#169 now has `harvest-sources` do. The old fallback, the newest `last-reviewed` date in `opinions/`, was 2026-12-05, from a topic promotion, and would have skipped 2026-10-18 to 2026-12-04. Updated `opinions/api-design.md` and `opinions/project-structure.md`'s Coming next |
| 2026-11-14 | Let a reference support a reference fact alone (no roster change) | A reference fact is a statement about a reference's own subject that a reader can check against it, including what the subject requires of a project that uses it. It needs no roster source. A choice or a judgement still rests on one. The shared admission criteria define the terms. The maintainer's decision, in awesome-humans/website#188 |
| 2026-11-12 | Listed `tokio-util`'s `TaskTracker` and `CancellationToken` in `tokio-blog`'s usage limit (no roster change) | They're built in the `tokio-rs/tokio` repository and only extend Tokio's task API, so choosing them over a type such as `JoinSet` is a choice between two tokio-rs options once another source supports adopting Tokio. The rest of `tokio-util` and every other tokio-rs crate keep the limit |
| 2026-10-23 | Named four repositories as references (no roster change) | `rust-lang/rfcs`, `rust-lang/rust`, `rust-lang/libs-team`, and `rustsec/advisory-db` can corroborate a roster-sourced claim inline. Crate and tool repositories already qualify, and the repositories behind `rust-docs` stay part of that source |
| 2026-10-18 | Watch-listed `without-boats` | No writing since 2024-10 |
| 2026-10-18 | Watch-listed `sabrina-jewson` | No writing since 2024-09 |
| 2026-10-18 | Watch-listed `ms-rust-guidelines` | First published 2025-08, short of two years |
| 2026-10-18 | Watch-listed `mara-bos` | No writing since 2023-12 |
| 2026-10-18 | Watch-listed `luca-palmieri` | No writing since 2025-02 |
| 2026-10-18 | Watch-listed `jon-gjengset` | One 2021 book, with the rest of the output on video |
| 2026-10-18 | Watch-listed `effective-rust` | No writing since the 2024-04 print edition |
| 2026-10-18 | Watch-listed `api-guidelines` | No content change since 2024-03 |
| 2026-10-18 | Admitted `yoshua-wuyts` | Writing since 2016. Proposed as Corroborate, but its proposals are deep, so it gets a usage limit instead |
| 2026-10-18 | Admitted `tweede-golf` | Rust posts since 2019, monthly through 2026-10. Proposed for the watch list as dormant, but the checked page was out of date |
| 2026-10-18 | Admitted `tokio-blog` | Publishing since 2017. Usage limit as the project's view of itself |
| 2026-10-18 | Admitted `this-week-in-rust` (discovery-only) | Weekly since 2013-06 |
| 2026-10-18 | Admitted `sunshowers` | Writing since 2020, with a correction on record. Conflict recorded: author of `cargo-nextest` |
| 2026-10-18 | Admitted `rust-patterns` (corroborate) | Maintained since 2015, uneven depth |
| 2026-10-18 | Admitted `rust-docs` | The Rust project's documentation since 2015 |
| 2026-10-18 | Admitted `rust-blog` | The Rust project's blog since 2014 |
| 2026-10-18 | Admitted `raph-levien` | Writing since 2017, continuing on the Linebender blog through 2026-08 |
| 2026-10-18 | Admitted `ralf-jung` | Writing since 2015, latest 2026-03 |
| 2026-10-18 | Admitted `predrag` | Rust writing since 2022. Conflict recorded: author of `cargo-semver-checks` |
| 2026-10-18 | Admitted `nnethercote` | The Rust Performance Book since 2020, blog through 2026-09. Proposed as `perf-book`, renamed because it's one person's work |
| 2026-10-18 | Admitted `niko-matsakis` | Writing since 2011. Proposals are never cited as current Rust |
| 2026-10-18 | Admitted `matklad` | Writing since 2017, weekly in 2026 |
| 2026-10-18 | Admitted `lib-rs` (discovery-only) | Running since 2018 |
| 2026-10-18 | Admitted `ferrous-systems` | Publishing since 2018. Usage limit for its toolchain and services |
| 2026-10-18 | Admitted `fasterthanlime` | Articles since 2013, latest 2025-12-31. Text only |
| 2026-10-18 | Admitted `corrode` | Rust writing since 2017. Conflict recorded: a Rust consultancy |
| 2026-10-18 | Admitted `burntsushi` | Blog quiet since 2023-07. Admitted under the dormancy exception, on Jiff documentation written in 2026 |
| 2026-10-18 | Admitted `blessed-rs` (discovery-only) | Curated since 2022-03, updated 2026-08 |
| 2026-10-18 | Admitted `awesome-rust` (discovery-only) | Curated since 2014-07 |
| 2026-10-18 | Admitted `anssi-rust` | Maintained since 2018-12, with content changes in 2026 |
| 2026-10-18 | Admitted `alice-ryhl` | Rust writing since 2020, latest 2025-11-05 |
| 2026-10-18 | Initial roster | First vetting pass over the 31 candidates in PLAN.md phase 3. No other ecosystem lists an opted-out source, so none was declined on that ground |
