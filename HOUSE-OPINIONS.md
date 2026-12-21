# House opinions

House opinions are preferences from experience, not from a vetted source. Each belongs to a **house profile**, a named set of house opinions owned by a person or an organisation. They're **always visibly marked**, so a reader can tell community best practice from one owner's convention.

awesome-humans.net shows no house opinions by default, so every page is sourced community practice. A reader chooses a profile in the header to see its house opinions beside the sourced text, and an agent reads the profile's `llms-<profile>.txt` instead of `llms.txt`.

## Profiles

| Profile         | Owner                         | Kind   |
| --------------- | ----------------------------- | ------ |
| `simon-mckenna` | Simon McKenna, the maintainer | person |

The site registers every profile in [awesome-humans/website: `houses.toml`](https://github.com/awesome-humans/website/blob/main/houses.toml), and its build fails on a house opinion whose profile isn't registered there for this ecosystem. A new profile needs the maintainer's approval, recorded there. `simon-mckenna` is registered for `dotnet` and `rust`.

## How this works

Every awesome-humans ecosystem weaves house opinions the same way, as [awesome-humans/website: House opinions](https://github.com/awesome-humans/website/blob/main/pages/conventions/house-opinions.md) defines. It gives the [entry format](https://github.com/awesome-humans/website/blob/main/pages/conventions/house-opinions.md#entry-format) for the [Inbox](#inbox), how `weave-house-opinion` writes an entry in beside the sourced text, the fixed `**House:**` marking, and how a contributor's opinion is adopted. It's the canonical statement, so read it before you add or weave an entry, and work from it, not a paraphrase.

No house opinion transfers from the .NET repository. Each one comes back through the Inbox if it applies to Rust.

## Inbox

_Nothing waiting._

## Woven

| Date       | Profile         | Opinion                                                                                                                                    | Woven into                                                                                                                                                                                                 | Provenance                        |
| ---------- | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------- |
| 2026-12-21 | `simon-mckenna` | Check advisories with `cargo deny check` alone, and add `cargo audit` only where ANSSI's rules apply exactly                               | [opinions/security.md](opinions/security.md#dependency-advisories), [templates/deny.toml](templates/deny.toml)                                                                                             | Owner, in awesome-humans/rust#188 |
| 2026-12-21 | `simon-mckenna` | Set `deny.toml` stricter than its defaults on the supply chain, and choose the licence allow list separately                               | [opinions/security.md](opinions/security.md#dependency-advisories), [templates/deny.toml](templates/deny.toml)                                                                                             | Owner, in awesome-humans/rust#188 |
| 2026-12-21 | `simon-mckenna` | Fail a pull request on an advisory only when it adds the affected crate, and check the default branch daily                                | [opinions/security.md](opinions/security.md#dependency-advisories), [opinions/ci.md](opinions/ci.md#lockfile-and-dependency-updates)                                                                       | Owner, in awesome-humans/rust#188 |
| 2026-12-21 | `simon-mckenna` | Forbid `unsafe_code` in `[workspace.lints.rust]`. The crate that needs `unsafe` copies the lints with `deny`, and expects it on the module | [opinions/unsafe.md](opinions/unsafe.md#the-module-is-the-soundness-boundary), [opinions/project-structure.md](opinions/project-structure.md#workspacelints), [templates/Cargo.toml](templates/Cargo.toml) | Owner, in awesome-humans/rust#188 |
