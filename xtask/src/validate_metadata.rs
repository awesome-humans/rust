//! `validate-metadata`: every resource has the metadata fields agents/metadata.md requires
//! (`targets`, `last-reviewed`, and `sources`), the dates are ISO 8601, and each sources
//! list is in ordinal order.
//!
//! Three resource kinds record them two ways. `opinions/` and `research/` use YAML
//! frontmatter, and `templates/` use a first-line comment header. One required set spans
//! both syntaxes, so they can't drift apart.

use std::sync::LazyLock;

use anyhow::Result;
use jiff::civil::Date;
use regex::Regex;
use serde_yaml_ng::{Mapping, Value};

use crate::repo::{self, Repo, RepoPath};
use crate::{Report, comment_header, frontmatter};

const REQUIRED: &[&str] = &["targets", "last-reviewed", "sources"];

// A research topic must not have a status: a topic on disk is unresolved by definition, and
// deletion is the only promotion signal (agents/metadata.md). It's rejected, not ignored, so
// the retired field can't come back.
const RESEARCH_FORBIDDEN: &[&str] = &["status"];

const LIST_FIELDS: &[&str] = &["targets", "sources"];

const DATE_FIELDS: &[&str] = &["last-reviewed"];

static ISO_DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A\d{4}-\d{2}-\d{2}\z").expect("valid pattern"));

struct Resource {
    path: RepoPath,
    fields: Result<Mapping, String>,
    forbidden: &'static [&'static str],
}

pub fn run(repo: &Repo) -> Result<Report> {
    let mut errors = Vec::new();

    let opinions = repo.opinions()?;
    if opinions.is_empty() {
        errors.push(format!("no markdown files found under {}/", repo::OPINIONS));
    }

    // research/ is staging, and legitimately empty once every topic has been resolved, because
    // resolve-research deletes the file it finishes with. So an empty or absent directory
    // isn't a finding.
    let research = repo.research()?;

    // A JSON template has no header, but it still counts as one.
    if repo.template_files()?.is_empty() {
        errors.push(format!("no files found under {}/", repo::TEMPLATES));
    }
    let templates = repo.header_templates()?;

    let kinds = [
        (&opinions, frontmatter::parse as Parse, &[][..]),
        (&research, frontmatter::parse, RESEARCH_FORBIDDEN),
        (&templates, comment_header::parse, &[]),
    ];
    let mut resources = Vec::new();
    for (paths, parse, forbidden) in kinds {
        for path in paths {
            resources.push(Resource {
                fields: parse(&repo.read(path)?),
                path: path.clone(),
                forbidden,
            });
        }
    }

    for resource in &resources {
        check(resource, &mut errors);
    }

    Ok(Report {
        failure: "Resource metadata validation failed:",
        errors,
        summary: format!(
            "All {} resources have valid metadata ({} opinions, {} research, {} templates).",
            resources.len(),
            opinions.len(),
            research.len(),
            templates.len()
        ),
    })
}

/// A parser for one way of recording metadata, which says why it can't read a file.
type Parse = fn(&str) -> Result<Mapping, String>;

fn check(resource: &Resource, errors: &mut Vec<String>) {
    let path = &resource.path;
    let fields = match &resource.fields {
        Ok(fields) => fields,
        Err(error) => {
            errors.push(format!("{path}: {error}"));
            return;
        }
    };

    for field in REQUIRED {
        if fields.get(field).is_none_or(is_empty) {
            errors.push(format!("{path}: missing or empty metadata field '{field}'"));
        }
    }

    for field in LIST_FIELDS {
        // The required-field check above reports an empty value.
        let Some(value) = fields.get(field).filter(|value| !is_empty(value)) else {
            continue;
        };
        match frontmatter::list(value) {
            None => errors.push(format!("{path}: '{field}' must be a list")),
            Some(items) if items.iter().any(String::is_empty) => {
                errors.push(format!("{path}: '{field}' has an empty item"));
            }
            Some(_) => {}
        }
    }

    for field in resource.forbidden {
        if fields.contains_key(field) {
            errors.push(format!("{path}: field '{field}' isn't allowed here"));
        }
    }

    for field in DATE_FIELDS {
        let Some(value) = fields.get(field).filter(|value| !value.is_null()) else {
            continue;
        };

        match frontmatter::scalar(value) {
            Some(text) if is_iso_date(&text) => {}
            Some(text) => errors.push(format!(
                "{path}: '{field}' is '{text}', not an ISO 8601 date (YYYY-MM-DD)"
            )),
            None => errors.push(format!(
                "{path}: '{field}' isn't a single ISO 8601 date (YYYY-MM-DD)"
            )),
        }
    }

    // agents/metadata.md: a sources list is sorted by ID, house profiles included. One order
    // means two edits that add the same source land on the same line, and a reader scanning
    // for an ID knows where to look.
    if let Some(ids) = fields.get("sources").and_then(frontmatter::list) {
        let mut sorted = ids.clone();
        sorted.sort();
        // A blank item is reported above, and has no place in the order.
        if ids != sorted && !ids.iter().any(String::is_empty) {
            errors.push(format!(
                "{path}: 'sources' isn't sorted; expected [{}]",
                sorted.join(", ")
            ));
        }
    }
}

// A key that is present but holds nothing (null, "", []) is as much a gap as a missing
// key, so both fail the same way.
fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Sequence(items) => items.is_empty(),
        Value::Mapping(entries) => entries.is_empty(),
        _ => false,
    }
}

// agents/metadata.md: dates are ISO 8601, always absolute, never relative. The exact shape is what
// rejects "yesterday", "August 2026", and 20-08-2026, and the parse rejects 2026-02-30.
fn is_iso_date(text: &str) -> bool {
    ISO_DATE.is_match(text) && text.parse::<Date>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    const OPINION: &str = "---\ntargets: [rust-1.99, edition-2024]\nlast-reviewed: 2026-10-14\nsources: [matklad, rust-docs]\n---\n# Rust\n";
    const TEMPLATE: &str = "# awesome-humans/rust template | targets: rust-1.99 | last-reviewed: 2026-10-14 | sources: rust-docs\n[workspace]\n";

    /// A repository with one valid opinion and template, for a test to break.
    fn repository() -> Fixture {
        Fixture::new()
            .file("opinions/rust.md", OPINION)
            .file("templates/Cargo.toml", TEMPLATE)
    }

    fn errors(fixture: &Fixture) -> Vec<String> {
        run(&fixture.repo()).expect("readable files").errors
    }

    #[test]
    fn a_missing_opinions_directory_is_an_error() {
        let fixture = Fixture::new().file("templates/Cargo.toml", TEMPLATE);
        let error = run(&fixture.repo()).err().expect("no opinions/");
        assert_eq!(error.to_string(), "can't list opinions/");
    }

    #[test]
    fn valid_resources_are_clean() {
        let fixture = repository()
            .file("templates/example.json", "{}")
            .file("templates/target/debug/build.toml", "no header");
        let report = run(&fixture.repo()).expect("readable files");
        assert_eq!(report.errors, Vec::<String>::new());
        assert_eq!(
            report.summary,
            "All 2 resources have valid metadata (1 opinions, 0 research, 1 templates)."
        );
    }

    #[test]
    fn an_empty_opinions_directory_is_a_finding() {
        let fixture = Fixture::new()
            .dir("opinions")
            .file("templates/Cargo.toml", TEMPLATE);
        assert_eq!(
            errors(&fixture),
            ["no markdown files found under opinions/"]
        );
    }

    #[test]
    fn a_relative_date_is_a_finding() {
        let fixture = repository().file(
            "opinions/rust.md",
            &OPINION.replace("last-reviewed: 2026-10-14", "last-reviewed: yesterday"),
        );
        assert_eq!(
            errors(&fixture),
            ["opinions/rust.md: 'last-reviewed' is 'yesterday', not an ISO 8601 date (YYYY-MM-DD)"]
        );
    }

    #[test]
    fn an_impossible_date_is_a_finding() {
        let fixture = repository().file(
            "templates/Cargo.toml",
            &TEMPLATE.replace("last-reviewed: 2026-10-14", "last-reviewed: 2026-02-30"),
        );
        assert_eq!(
            errors(&fixture),
            [
                "templates/Cargo.toml: 'last-reviewed' is '2026-02-30', not an ISO 8601 date (YYYY-MM-DD)"
            ]
        );
    }

    #[test]
    fn a_missing_field_is_a_finding() {
        let fixture = repository().file(
            "templates/Cargo.toml",
            &TEMPLATE.replace(" | sources: rust-docs", ""),
        );
        assert_eq!(
            errors(&fixture),
            ["templates/Cargo.toml: missing or empty metadata field 'sources'"]
        );
    }

    #[test]
    fn an_empty_list_is_a_finding() {
        let fixture = repository().file(
            "opinions/rust.md",
            &OPINION.replace("targets: [rust-1.99, edition-2024]", "targets: []"),
        );
        assert_eq!(
            errors(&fixture),
            ["opinions/rust.md: missing or empty metadata field 'targets'"]
        );
    }

    #[test]
    fn unsorted_sources_are_a_finding() {
        let fixture = repository().file(
            "opinions/rust.md",
            &OPINION.replace(
                "[matklad, rust-docs]",
                "[rust-docs, house:simon-mckenna, matklad]",
            ),
        );
        assert_eq!(
            errors(&fixture),
            [
                "opinions/rust.md: 'sources' isn't sorted; expected [house:simon-mckenna, matklad, rust-docs]"
            ]
        );
    }

    #[test]
    fn a_target_that_names_nothing_is_a_finding() {
        let targets = "[rust-1.99, edition-2024]";
        let fixture = repository()
            .file("opinions/a.md", &OPINION.replace(targets, "{a: b}"))
            .file("opinions/b.md", &OPINION.replace(targets, "[null]"))
            .file("opinions/c.md", &OPINION.replace(targets, "[\" \"]"))
            .file("templates/a.toml", &TEMPLATE.replace("rust-1.99", ","))
            .file(
                "templates/b.toml",
                &TEMPLATE.replace("sources: rust-docs", "sources: matklad, , rust-docs"),
            );
        assert_eq!(
            errors(&fixture),
            [
                "opinions/a.md: 'targets' must be a list",
                "opinions/b.md: 'targets' has an empty item",
                "opinions/c.md: 'targets' has an empty item",
                "templates/a.toml: 'targets' has an empty item",
                "templates/b.toml: 'sources' has an empty item",
            ]
        );
    }

    #[test]
    fn a_json_template_needs_no_header_beside_it() {
        let fixture = Fixture::new()
            .file("opinions/rust.md", OPINION)
            .file("templates/example.json", "{}");
        assert_eq!(errors(&fixture), Vec::<String>::new());
    }

    #[test]
    fn a_research_topic_rejects_a_status() {
        let fixture = repository().file(
            "research/async.md",
            &OPINION.replace("---\n# Rust", "status: open\n---\n# Rust"),
        );
        assert_eq!(
            errors(&fixture),
            ["research/async.md: field 'status' isn't allowed here"]
        );
    }

    #[test]
    fn a_template_without_a_header_is_a_finding() {
        let fixture = repository().file("templates/rustfmt.toml", "edition = \"2024\"\n");
        assert_eq!(
            errors(&fixture),
            ["templates/rustfmt.toml: first line has no comment header"]
        );
    }
}
