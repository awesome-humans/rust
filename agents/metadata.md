# Metadata

Resources under `opinions/`, `templates/`, and `research/` each record `targets`, `last-reviewed`, and `sources`, in the syntax their file format allows.

**`opinions/` and `research/` use YAML frontmatter:**

```yaml
---
targets: [rust-1.99, edition-2024]
last-reviewed: 2026-10-14 # earliest date any sourced claim was last checked
sources: [matklad, rust-docs] # ids from AWESOME-HUMANS.md, sorted
---
```

A `research/` topic has no status field. Promoting or discarding a topic deletes it, so a topic on disk is unresolved by definition, and a status could only ever read `open`. For details, see the [`stage-research`](../skills/stage-research/SKILL.md) and [`resolve-research`](../skills/resolve-research/SKILL.md) skills.

**`templates/` use a first-line comment header.** A TOML or Rust file can't open with a `---` block and stay valid for the tools that read it. So the same fields go in a comment instead, separated by pipes after a fixed marker. TOML files, `rust-toolchain.toml` included, use `#`, and `.rs` files use `//`:

```toml
# awesome-humans/rust template | targets: rust-1.99, edition-2024 | last-reviewed: 2026-10-14 | sources: rust-docs
```

```rust
// awesome-humans/rust template | targets: rust-1.99, edition-2024 | last-reviewed: 2026-10-14 | sources: rust-docs
```

Rules:

- **Move `last-reviewed` forward only when every sourced claim in the file has been checked.** It's the earliest date on which any of those claims was last checked against its source, so one new citation can't make the rest look fresh:
  - **Every sourced claim was checked, and none is left unverified:** Use the UTC date of the check.
  - **Only some were checked, or only a house block or `targets` changed:** Leave the date as it is.
  - **Claims came in from another file without a new check,** such as a promoted research topic: Compare that file's `last-reviewed` with this one's, and use the earlier. A new file takes the earliest date among the files its claims came from.
  - **A template:** Its claims are the settings it recommends, and each comment that says how something behaves. Check each one against the opinion or source that supports it. These aren't claims, unless an opinion or source sets a rule for them:
    - A sample value that the reader replaces, such as `<SPDX expression>` in `Cargo.toml`.
    - A field that the format requires, such as the `[workspace]` table in `Cargo.toml`.
    - A version number, which `audit-freshness` checks.
- **Use `sources` IDs that exist in `AWESOME-HUMANS.md`,** either in the roster tables or as a house profile's reserved `house:<profile>` ID.
  - CI reads the `**Discovery-only.**` and `**Corroborate.**` markings from a source's section under `## Source notes`, not from its table row.
  - In `opinions/` and `templates/`, the source must also be citable. A watch-list source or a `**Discovery-only.**` source is rejected.
  - A file whose citable sources are all marked `**Corroborate.**` is rejected too, because an unmarked source has to stand beside them.
  - `research/` is exempt: a topic can cite unvetted material if the text flags it. For details, see the `stage-research` skill.
- **Sort `sources` by ID in ordinal order, with `house:<profile>` sorted like any other ID.** Write `[burntsushi, house:simon-mckenna, matklad, rust-docs]`. The rule applies in all three directories and to both syntaxes.
- **Write dates in ISO 8601 (`YYYY-MM-DD`), in UTC.** Always use absolute dates, never relative ones. To get today's date, run `date -u +%F`. CI, GitHub, and the site build run in UTC, as [awesome-humans/website: Writing style](https://github.com/awesome-humans/website/blob/main/pages/conventions/writing-style.md) describes.
- **A JSON template is exempt from the header,** because JSON has no comment syntax. None exists today. If one is added, what it pins is audited against the latest releases instead. Building the template workspace leaves `templates/target/` behind, which is gitignored. That output isn't a resource, and the check skips it.
- **`skills/` are deliberately exempt.** The [Agent Skills specification](https://agentskills.io/specification) defines their frontmatter, they're procedures and not reference material, and nothing reads a date from them. Use `git log` to see when a skill last changed.

CI runs `just validate-metadata` against both syntaxes, and a missing field, a relative date, or an unsorted `sources` list fails the pull request.
