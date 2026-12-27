use std::fmt::Write as _;
use std::fs;

use serde_json::{Value, json};

use super::llms::LLMS_READING;
use super::*;
use crate::tests::Fixture;

const README_TEXT: &str = "# Awesome Humans of Rust\n\nSee [house opinions](HOUSE-OPINIONS.md), [metadata](AGENTS.md#metadata), and [scope](#scope).\n\n## Scope\n\n- **[Rust](opinions/rust.md):** the language\n\n## Repository layout\n\n[Licence](LICENSE)\n\n## Maintenance via skills\n\n| Skill | Purpose |\n| --- | --- |\n| [`vet-source`](skills/vet-source/SKILL.md) | Vet a source |\n";

const ROSTER_TEXT: &str = "# Awesome humans\n\n## Admission criteria\n\nTwo years.\n\n## Citable: quotable in opinions and templates\n\nThe table lists 2 sources: 1 people and 1 publications.\n\n| ID | Kind | Source | Focus | Since |\n| --- | --- | --- | --- | --- |\n| `matklad` | person | [Alex Kladov: Blog](https://matklad.github.io/) | Tooling | 2017 |\n| `rust-docs` | publication | [The Rust Programming Language](https://doc.rust-lang.org/) | Language | ~2015 (book) |\n\n## Watch list\n\n| ID | Kind | Source | Focus | Since |\n| --- | --- | --- | --- | --- |\n\n## Named references\n\nRFCs.\n\n## Opted out\n\n| ID | Kind | Source | Focus | Since |\n| --- | --- | --- | --- | --- |\n\n## Source notes\n\nEach source's notes.\n\n### `matklad`: Citable, **Corroborate.**\n\nWrites about tooling.\n\n## Decision log\n\n- 2026-10-18: admitted both.\n";

const OPINION: &str = "---\ntargets: [rust-1.99, edition-2024]\nlast-reviewed: 2026-10-14\nsources: [house:simon-mckenna, matklad, rust-docs]\n---\n\n# Rust\n\nUse edition 2024 ([matklad](../AWESOME-HUMANS.md#matklad-citable-corroborate)), and start from [the config](../templates/.cargo/config.toml).\n\n/// house | simon-mckenna\n\n**House:** Deny warnings.\n\n///\n\nMore.\n";

/// A repository with every directory the site reads, a roster, and house opinions.
fn skeleton() -> Fixture {
    Fixture::new()
        .file("HOUSE-OPINIONS.md", "# House opinions\n")
        .file(ROSTER, ROSTER_TEXT)
        .dir("opinions")
        .dir("templates")
        .dir("skills")
        .dir("agents")
        .dir("assets/diagrams")
}

/// Runs the site build into `out/`, and returns its findings.
fn findings(fixture: &Fixture) -> Vec<String> {
    run(&fixture.repo(), &fixture.path().join("out")).expect("no I/O failure")
}

fn staged(fixture: &Fixture, page: &str) -> String {
    fs::read_to_string(fixture.path().join("out").join(page)).expect(page)
}

#[test]
#[expect(clippy::too_many_lines, reason = "one fixture checked page by page")]
fn a_full_repository_stages_every_part() {
    let fixture = skeleton()
        .file("README.md", README_TEXT)
        .file("AGENTS.md", "# Agents\n\nSee [worktrees](agents/worktrees.md).\n")
        .file("agents/worktrees.md", "# Worktrees\n\nSee [the index](../README.md#scope), [the layout](../README.md#repository-layout), and [the skills](../skills). A bullet reads `[Title](opinions/<file>.md)`. Follow [Writing style](https://github.com/awesome-humans/website/blob/main/pages/conventions/writing-style.md#voice).\n")
        .file("LICENSE", "Apache")
        .file("HOUSE-OPINIONS.md", "# House opinions\n\nA block looks like this:\n\n/// house | simon-mckenna\n\n**House:** An example.\n\n///\n")
        .file(ROSTER, ROSTER_TEXT)
        .file("opinions/rust.md", OPINION)
        .file("research/unsafe.md", "---\ntargets: [rust-1.99]\nlast-reviewed: 2026-10-19\nsources: [matklad]\n---\n\n# `unsafe` code in Rust: when and how\n\nSee [the opinion](../opinions/rust.md).\n")
        .file("skills/vet-source/SKILL.md", "---\nname: vet-source\n---\n\n# Vet a source\n\nSee [the roster](../../AWESOME-HUMANS.md), [the rules](../../AGENTS.md#skills), [the topic](../../research/unsafe.md), and [the licence](../../LICENSE).\n")
        .file(
            "templates/.cargo/config.toml",
            "# awesome-humans/rust template | sources: house:simon-mckenna, rust-docs\n[build]\n# house:simon-mckenna begin\n# **House:** Deny warnings.\nrustflags = [\"-Dwarnings\"]\n# house:simon-mckenna end\n",
        )
        .file("templates/Cargo.toml", "# awesome-humans/rust template | sources: rust-docs\n[workspace]\n");
    let errors = findings(&fixture);
    assert_eq!(errors, Vec::<String>::new());

    let overview = staged(&fixture, "rust/index.md");
    assert!(
        overview.contains(
            "[metadata](https://github.com/awesome-humans/rust/blob/main/AGENTS.md#metadata)"
        ),
        "{overview}"
    );
    assert!(
        overview
            .contains("[scope](https://github.com/awesome-humans/rust/blob/main/README.md#scope)"),
        "{overview}"
    );
    assert!(!overview.contains("Licence"), "{overview}");

    let research = staged(&fixture, "rust/research/unsafe.md");
    assert!(
        research.contains("<span class=\"ah-label\">Last reviewed</span> 2026-10-19</span>"),
        "{research}"
    );
    assert!(
        research.contains("{ .ah-meta }\n\n**Unresolved research.**"),
        "{research}"
    );
    assert!(
        research.contains("[the opinion](../opinions/rust.md)"),
        "{research}"
    );
    assert!(
        staged(&fixture, "rust/research/index.md")
            .contains("- [`unsafe` code in Rust: when and how](unsafe.md)\n")
    );

    let opinion = staged(&fixture, "rust/opinions/rust.md");
    assert!(opinion.contains("# Rust\n\n<span class=\"ah-meta__item\"><span class=\"ah-label\">Targets</span> `rust-1.99` `edition-2024`</span>"), "{opinion}");
    assert!(
        opinion.contains(
            "[house:simon-mckenna](../house-opinions.md){ .ah-chip data-house=\"simon-mckenna\" }"
        ),
        "{opinion}"
    );
    assert!(
        opinion.contains(
            "[matklad](../awesome-humans/citable.md#matklad-citable-corroborate){ .ah-chip }"
        ),
        "{opinion}"
    );
    assert!(
        opinion.contains("[rust-docs](../awesome-humans/citable.md){ .ah-chip }"),
        "{opinion}"
    );
    assert!(
        opinion.contains("([matklad](../awesome-humans/citable.md#matklad-citable-corroborate))"),
        "{opinion}"
    );
    assert!(opinion.contains("/// house | simon-mckenna"), "{opinion}");

    let citable = staged(&fixture, "rust/awesome-humans/citable.md");
    assert!(
        citable.starts_with("# Citable: quotable in opinions and templates\n"),
        "{citable}"
    );
    assert!(
        citable.contains("| [`matklad`](#matklad-citable-corroborate) |"),
        "{citable}"
    );
    assert!(citable.contains("<details id=\"matklad-citable-corroborate\" markdown=\"1\">\n<summary><code>matklad</code>: Citable, <strong>Corroborate.</strong></summary>"), "{citable}");
    let overview = staged(&fixture, "rust/awesome-humans/index.md");
    assert!(overview.contains("## Admission criteria"), "{overview}");
    assert!(overview.contains("## Named references"), "{overview}");
    assert!(
        staged(&fixture, "rust/awesome-humans/decision-log.md").starts_with("# Decision log\n")
    );

    let config = staged(&fixture, "rust/templates/cargo/config.toml.md");
    assert!(
        config.contains(
            "```toml\n# awesome-humans/rust template | sources: rust-docs\n[build]\n```\n"
        ),
        "{config}"
    );
    assert!(
        config.contains(
            "/// house | simon-mckenna\n\n**House:** With this house profile, the file reads:"
        ),
        "{config}"
    );
    assert!(
        config.contains("[Raw](../../raw/none/templates/cargo/config.toml)"),
        "{config}"
    );
    assert_eq!(
        staged(
            &fixture,
            "rust/raw/simon-mckenna/templates/cargo/config.toml"
        ),
        "# awesome-humans/rust template | sources: house:simon-mckenna, rust-docs\n[build]\n# **House:** Deny warnings.\nrustflags = [\"-Dwarnings\"]\n"
    );
    let copy = staged(&fixture, "rust/raw/none/opinions/rust.md.txt");
    assert!(!copy.contains("House"), "{copy}");
    assert!(copy.contains("[matklad](https://awesome-humans.net/rust/raw/none/AWESOME-HUMANS.md.txt#matklad-citable-corroborate)"), "{copy}");
    assert!(
        copy.contains(
            "[the config](https://awesome-humans.net/rust/raw/none/templates/cargo/config.toml)"
        ),
        "{copy}"
    );
    let copy = staged(&fixture, "rust/raw/simon-mckenna/opinions/rust.md.txt");
    assert!(copy.contains("[the config](https://awesome-humans.net/rust/raw/simon-mckenna/templates/cargo/config.toml)"), "{copy}");

    let skill = staged(&fixture, "rust/skills/vet-source.md");
    assert!(skill.starts_with("# Vet a source\n\n[View on GitHub](https://github.com/awesome-humans/rust/blob/main/skills/vet-source/SKILL.md) · [Raw](../raw/none/skills/vet-source/SKILL.md.txt)"), "{skill}");
    assert!(
        skill.contains("[the roster](../awesome-humans/index.md)"),
        "{skill}"
    );

    let llms = staged(&fixture, "rust/llms.txt");
    assert!(
        llms.contains(
            "- [Rust](https://awesome-humans.net/rust/raw/none/opinions/rust.md.txt): the language"
        ),
        "{llms}"
    );
    assert!(
        llms.contains(
            "- [Cargo.toml](https://awesome-humans.net/rust/raw/none/templates/Cargo.toml)"
        ),
        "{llms}"
    );
    assert!(llms.contains("- [vet-source](https://awesome-humans.net/rust/raw/none/skills/vet-source/SKILL.md.txt): Vet a source"), "{llms}");
    assert!(
        llms.contains(
            "- [Awesome humans](https://awesome-humans.net/rust/raw/none/AWESOME-HUMANS.md.txt): "
        ),
        "{llms}"
    );
    assert!(
        llms.contains(
            "- [House opinions](https://awesome-humans.net/rust/raw/none/HOUSE-OPINIONS.md.txt): "
        ),
        "{llms}"
    );
    assert!(!llms.contains("raw.githubusercontent.com"), "{llms}");
    assert_eq!(
        staged(&fixture, "rust/raw/none/templates/Cargo.toml"),
        "# awesome-humans/rust template | sources: rust-docs\n[workspace]\n"
    );
    let copy = staged(&fixture, "rust/raw/none/skills/vet-source/SKILL.md.txt");
    assert!(copy.starts_with("---\nname: vet-source\n---\n"), "{copy}");
    assert!(
        copy.contains(
            "[the roster](https://awesome-humans.net/rust/raw/none/AWESOME-HUMANS.md.txt)"
        ),
        "{copy}"
    );
    assert!(
        copy.contains("[the rules](https://awesome-humans.net/rust/raw/none/AGENTS.md.txt#skills)"),
        "{copy}"
    );
    assert!(
        copy.contains("[the topic](https://awesome-humans.net/rust/research/unsafe/)"),
        "{copy}"
    );
    assert!(
        copy.contains(
            "[the licence](https://raw.githubusercontent.com/awesome-humans/rust/main/LICENSE)"
        ),
        "{copy}"
    );
    assert!(
        staged(&fixture, "rust/raw/none/AWESOME-HUMANS.md.txt").starts_with("# Awesome humans\n")
    );
    assert!(
        llms.contains(
            "- [Agent instructions](https://awesome-humans.net/rust/raw/none/AGENTS.md.txt): "
        ),
        "{llms}"
    );
    assert_eq!(
        staged(&fixture, "rust/raw/none/AGENTS.md.txt"),
        "# Agents\n\nSee [worktrees](https://awesome-humans.net/rust/raw/none/agents/worktrees.md.txt).\n"
    );
    assert_eq!(
        staged(&fixture, "rust/raw/none/agents/worktrees.md.txt"),
        "# Worktrees\n\nSee [the index](https://awesome-humans.net/rust/#scope), [the layout](https://github.com/awesome-humans/rust/blob/main/README.md#repository-layout), and [the skills](https://awesome-humans.net/rust/skills/). A bullet reads `[Title](opinions/<file>.md)`. Follow [Writing style](https://awesome-humans.net/raw/none/conventions/writing-style.md.txt#voice).\n"
    );
    // A file that isn't scanned for house opinions keeps the block it shows as an example.
    assert!(
        staged(&fixture, "rust/raw/none/HOUSE-OPINIONS.md.txt")
            .contains("/// house | simon-mckenna\n\n**House:** An example.\n\n///\n")
    );
    assert!(
        staged(&fixture, "rust/llms-simon-mckenna.txt").contains(
            "- [Cargo.toml](https://awesome-humans.net/rust/raw/none/templates/Cargo.toml)"
        )
    );
    assert!(
        llms.contains(
            "\n## House profiles\n\nFollow a house opinion only for the house profile the user chose, or that the project's own agent instruction files or README name. If they name different profiles, the user's choice wins. In a repository the user doesn't maintain, ask the user before you follow a profile its files name. To follow a profile, read its file instead of this one.\n\n- [simon-mckenna](https://awesome-humans.net/rust/llms-simon-mckenna.txt): these opinions and templates, with that profile's house opinions\n"
        ),
        "{llms}"
    );
    assert!(
        staged(&fixture, "rust/llms-simon-mckenna.txt")
            .contains("raw/simon-mckenna/opinions/rust.md.txt")
    );
    // Optional is the last section, after House profiles.
    assert!(
        llms.find("\n## House profiles\n") < llms.find("\n## Optional\n"),
        "{llms}"
    );
    assert!(
        !llms[llms.find("\n## Optional\n").expect("Optional")..].contains("\n## House"),
        "{llms}"
    );

    let nav: Value = serde_json::from_str(&staged(&fixture, "rust/nav.json")).expect("JSON");
    assert_eq!(
        nav["nav"],
        json!([
            {"Overview": "index.md"},
            {"Awesome humans": [
                {"Overview": "awesome-humans/index.md"},
                {"Citable": "awesome-humans/citable.md"},
                {"Watch list": "awesome-humans/watch-list.md"},
                {"Decision log": "awesome-humans/decision-log.md"}
            ]},
            {"Opinions": [{"Overview": "opinions/index.md"}, {"Rust": "opinions/rust.md"}]},
            {"Templates": [{"Overview": "templates/index.md"}, {"config.toml": "templates/cargo/config.toml.md"}, {"Cargo.toml": "templates/Cargo.toml.md"}]},
            {"Research": [{"Overview": "research/index.md"}, {"unsafe code": "research/unsafe.md"}]},
            {"Skills": [{"Overview": "skills/index.md"}, {"vet-source": "skills/vet-source.md"}]},
            {"House opinions": "house-opinions.md"}
        ])
    );

    let sources: Value =
        serde_json::from_str(&staged(&fixture, "rust/sources.json")).expect("JSON");
    assert_eq!(
        sources["sources"],
        json!([
            {"id": "matklad", "name": "Alex Kladov", "kind": "person", "url": "https://matklad.github.io/", "standing": "citable", "marking": "corroborate", "focus": "Tooling", "since": "2017"},
            {"id": "rust-docs", "name": "The Rust Programming Language", "kind": "publication", "url": "https://doc.rust-lang.org/", "standing": "citable", "focus": "Language", "since": "~2015"}
        ])
    );
}

#[test]
fn each_copy_of_an_opinion_has_a_citation_free_copy_beside_it() {
    let readme = README_TEXT.replace(
        "- **[Rust](opinions/rust.md):** the language\n",
        "- **[Rust](opinions/rust.md):** the language\n- **[Async](opinions/async.md):** async code\n",
    );
    let fixture = skeleton()
        .file("README.md", &readme)
        .file("AGENTS.md", "# Agents\n")
        .file("HOUSE-OPINIONS.md", "# House opinions\n")
        .file(ROSTER, ROSTER_TEXT)
        .file(
            "skills/vet-source/SKILL.md",
            "---\nname: vet-source\n---\n\n# Vet a source\n",
        )
        .file("opinions/rust.md", OPINION)
        .file(
            "opinions/async.md",
            "---\ntargets: [rust-1.99]\nlast-reviewed: 2026-10-14\nsources: [matklad]\n---\n\n# Async\n\nRun it on Tokio ([matklad: Title](../AWESOME-HUMANS.md#matklad-citable-corroborate)), as [rust.md](rust.md#rust) says.\n",
        )
        .file(
            "templates/.cargo/config.toml",
            "# awesome-humans/rust template | sources: rust-docs\n[build]\n",
        );
    let errors = findings(&fixture);
    assert_eq!(errors, Vec::<String>::new());

    assert_eq!(
        staged(
            &fixture,
            "rust/raw/none/opinions/async.citation-free.md.txt"
        ),
        "---\ntargets: [rust-1.99]\nlast-reviewed: 2026-10-14\nsources: [matklad]\n---\n\n# Async\n\nRun it on Tokio, as [rust.md](https://awesome-humans.net/rust/raw/none/opinions/rust.citation-free.md.txt#rust) says.\n"
    );
    let free = staged(
        &fixture,
        "rust/raw/simon-mckenna/opinions/rust.citation-free.md.txt",
    );
    assert!(free.contains("Use edition 2024, and start from [the config](https://awesome-humans.net/rust/raw/none/templates/cargo/config.toml)."), "{free}");
    assert!(free.contains("**House:** Deny warnings."), "{free}");
    // The cited copy keeps its citations, and links the cited copy of another opinion.
    assert!(
        staged(&fixture, "rust/raw/none/opinions/async.md.txt")
            .contains("([matklad: Title](https://awesome-humans.net/rust/raw/none/AWESOME-HUMANS.md.txt#matklad-citable-corroborate)), as [rust.md](https://awesome-humans.net/rust/raw/none/opinions/rust.md.txt#rust) says.")
    );

    let llms = staged(&fixture, "rust/llms.txt");
    let cited = llms
        .find("\n## Cited Rust opinions\n")
        .expect("a cited section");
    assert!(
        llms[..cited].contains("- [Async](https://awesome-humans.net/rust/raw/none/opinions/async.citation-free.md.txt): async code"),
        "{llms}"
    );
    assert!(
        llms[cited..].contains(
            "- [Async](https://awesome-humans.net/rust/raw/none/opinions/async.md.txt): async code"
        ),
        "{llms}"
    );
    assert!(
        cited < llms.find("\n## Optional\n").expect("Optional"),
        "{llms}"
    );
    let profile = staged(&fixture, "rust/llms-simon-mckenna.txt");
    assert!(
        profile.contains("- [Rust](https://awesome-humans.net/rust/raw/simon-mckenna/opinions/rust.citation-free.md.txt): the language"),
        "{profile}"
    );
    assert!(
        profile.contains("- [Async](https://awesome-humans.net/rust/raw/none/opinions/async.citation-free.md.txt): async code"),
        "{profile}"
    );
}

#[test]
fn an_invalid_profile_never_names_a_path() {
    let readme = "# Rust\n\n## Scope\n\n- **[Rust](opinions/rust.md):** the language\n\n## Repository layout\n";
    let opinion = OPINION
        .replace(
            "house:simon-mckenna, matklad, rust-docs",
            "house:../../escaped",
        )
        .replace("/// house | simon-mckenna", "/// house | ../../escaped");
    let fixture = skeleton()
        .file("README.md", readme)
        .file("HOUSE-OPINIONS.md", "# House opinions\n")
        .file("opinions/rust.md", &opinion);
    let errors = findings(&fixture);
    assert!(
        errors.contains(&"opinions/rust.md:11: '../../escaped' isn't a profile id: use lowercase words joined by hyphens, other than none".to_string()),
        "{errors:?}"
    );
    // A run with findings writes nothing, so no copy lands anywhere.
    assert!(!fixture.path().join("out").exists());
    assert!(!fixture.path().join("escaped").exists());
    assert!(!fixture.path().join("out/escaped").exists());
}

#[test]
fn two_templates_that_share_a_raw_copy_are_an_error() {
    let readme = "# Rust\n\n## Repository layout\n";
    let fixture = skeleton()
        .file("README.md", readme)
        .file("HOUSE-OPINIONS.md", "# House opinions\n")
        .file("templates/.cargo/config.toml", "[build]\n")
        .file("templates/cargo/config.toml", "[build]\n");
    let errors = findings(&fixture);
    assert_eq!(
        errors,
        [
            "templates/cargo/config.toml: its raw copy lands on rust/raw/none/templates/cargo/config.toml, as the copy of templates/.cargo/config.toml does; rename one of them",
            "rust/templates/cargo/config.toml.md: two files land on this page; rename one of them"
        ]
    );
}

#[test]
fn an_opinion_that_takes_a_generated_page_is_an_error() {
    let meta = "---\ntargets: [rust-1.99]\nlast-reviewed: 2026-10-14\nsources: [matklad]\n---\n\n";
    for (names, page) in [
        (vec!["index.md"], "rust/opinions/index.md"),
        (
            vec!["x.citation-free.md", "x.md"],
            "rust/raw/none/opinions/x.citation-free.md.txt",
        ),
    ] {
        let mut readme = "# Rust\n\n".to_string();
        let mut fixture = skeleton();
        for name in names {
            writeln!(readme, "- **[X](opinions/{name}):** x").expect("a String never fails");
            fixture = fixture.file(&format!("opinions/{name}"), &format!("{meta}# X\n"));
        }
        let fixture = fixture.file("README.md", &(readme + "\n## Repository layout\n"));
        assert_eq!(
            findings(&fixture),
            [format!(
                "{page}: two files land on this page; rename one of them"
            )]
        );
    }
}

#[test]
fn a_broken_link_is_an_error() {
    let readme = "# Rust\n\nSee [nothing](missing.md).\n\n## Repository layout\n";
    let fixture = skeleton()
        .file("README.md", readme)
        .file("HOUSE-OPINIONS.md", "# House opinions\n");
    assert_eq!(
        findings(&fixture),
        ["README.md: link to missing.md resolves to missing.md, which doesn't exist"]
    );
}

#[test]
fn a_research_topic_named_index_is_an_error() {
    let readme = "# Rust\n\n## Repository layout\n";
    let fixture = skeleton()
        .file("README.md", readme)
        .file("HOUSE-OPINIONS.md", "# House opinions\n")
        .file("research/index.md", "# Index\n");
    assert_eq!(
        findings(&fixture),
        ["research/index.md: the research overview takes this page; rename the topic"]
    );
}

#[test]
fn a_failed_run_leaves_the_last_output_as_it_was() {
    let readme = "# Rust\n\nSee [house opinions](HOUSE-OPINIONS.md).\n\n## Repository layout\n";
    let fixture = skeleton().file("README.md", readme);
    assert_eq!(findings(&fixture), Vec::<String>::new());
    let before = staged(&fixture, "rust/index.md");
    assert!(staged(&fixture, "rust/llms.txt").contains(LLMS_READING));

    let broken = "# Rust\n\nSee [house opinions](HOUSE-OPINIONS.md).\n\nSee [nothing](missing.md).\n\n## Repository layout\n";
    let fixture = fixture.file("README.md", broken);
    assert_eq!(
        findings(&fixture),
        ["README.md: link to missing.md resolves to missing.md, which doesn't exist"]
    );
    assert_eq!(staged(&fixture, "rust/index.md"), before);
    let leftovers: Vec<_> = fs::read_dir(fixture.path().join("out"))
        .expect("out/")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(leftovers, ["rust"]);
}

#[test]
fn a_missing_part_is_an_error() {
    let fixture = Fixture::new()
        .file("README.md", "# Rust\n\n## Repository layout\n")
        .file("HOUSE-OPINIONS.md", "# House opinions\n");
    let error = run(&fixture.repo(), &fixture.path().join("out")).expect_err("no opinions/");
    assert_eq!(error.to_string(), "can't list opinions/");
    assert!(!fixture.path().join("out").exists());
}

#[test]
fn a_second_run_replaces_the_output_and_leaves_nothing_beside_it() {
    let readme = "# Rust\n\nFirst.\n\n## Repository layout\n";
    let fixture = skeleton().file("README.md", readme);
    assert_eq!(findings(&fixture), Vec::<String>::new());

    let fixture = fixture.file("README.md", &readme.replace("First.", "Second."));
    assert_eq!(findings(&fixture), Vec::<String>::new());
    assert!(staged(&fixture, "rust/index.md").contains("Second."));
    let entries: Vec<_> = fs::read_dir(fixture.path().join("out"))
        .expect("out/")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(entries, ["rust"]);
}
