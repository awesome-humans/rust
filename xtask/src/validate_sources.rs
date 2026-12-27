//! `validate-sources`: every source ID in an opinion's frontmatter or a template's comment
//! header resolves to the roster in `AWESOME-HUMANS.md`, and is allowed to feed one.
//! Watch-list sources haven't been admitted yet, opted-out sources asked not to be cited, and
//! discovery-only sources are channels that lead to a primary source rather than being one.
//! `templates/` is held to the same gate as `opinions/`, because it's what people copy.
//!
//! `research/` is deliberately outside the gate. A topic may cite unvetted material as long as
//! the text flags it (stage-research), and resolve-research drops or re-sources every
//! unvetted claim when it promotes one.
//!
//! A house profile's ID, `house:<profile>`, isn't on the roster. Instead, each one in a file's
//! sources must match a house block in the opinion, or a house region in the template, and
//! every house opinion must sit inside one (awesome-humans/website: House opinions).
//!
//! It also holds the roster to its shape: each table sorted by ID, no ID used twice, and the
//! count sentence above the Citable table in step with its rows. The roster is parsed by ID,
//! so a duplicate would otherwise decide a source's bucket by whichever row came last.

use std::collections::hash_map::Entry as Slot;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::LazyLock;

use anyhow::Result;
use regex::Regex;
use serde_yaml_ng::Value;

use crate::repo::{Repo, RepoPath};
use crate::roster::{Bucket, ROSTER};
use crate::{Report, comment_header, frontmatter, house};

const DISCOVERY_MARKER: &str = "**Discovery-only.**";
const CORROBORATE_MARKER: &str = "**Corroborate.**";
const NOTES_HEADING: &str = "## Source notes";
const FAILURE: &str = "Roster and source validation failed:";

// A roster row's first cell is a bare source ID in backticks: `matklad`.
static SOURCE_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A`([a-z0-9-]+)`\z").expect("valid pattern"));

// A notes heading opens with the ID and then says where the source stands:
// '### `matklad`: Citable, **Corroborate.**'.
static NOTES_HEADING_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A### `([a-z0-9-]+)`").expect("valid pattern"));

// The count sentence above the Citable table.
static CITABLE_COUNT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\AThe table lists (\d+) sources: (\d+) people and (\d+) publications\.\z")
        .expect("valid pattern")
});

/// A file held to the roster, and the IDs its sources list declares.
struct Citing {
    path: RepoPath,
    ids: Vec<String>,
}

pub fn run(repo: &Repo) -> Result<Report> {
    let mut errors = Vec::new();
    let citing = citing(repo, &mut errors)?;
    let roster = Roster::parse(&repo.read(ROSTER)?, &mut errors);

    for Citing { path, ids } in &citing {
        check_citations(path.as_str(), ids, &roster, &mut errors);
        check_house(path.as_str(), ids, &repo.read(path)?, &mut errors);
    }

    Ok(Report {
        failure: FAILURE,
        errors,
        summary: format!(
            "All sources in {} opinions and templates resolve to the roster ({} sources across {} tables, {} with notes, {} discovery-only, {} corroborate-only), and every table and the notes are sorted by id.",
            citing.len(),
            roster.entries.len(),
            roster.tables,
            roster.notes,
            roster.discovery.len(),
            roster.corroborate.len()
        ),
    })
}

// Every resource held to the roster, with its declared IDs. A file with no frontmatter, or
// unreadable frontmatter, is reported in detail by validate-metadata, so this check stays
// quiet about it.
fn citing(repo: &Repo, errors: &mut Vec<String>) -> Result<Vec<Citing>> {
    let mut citing = Vec::new();

    for path in repo.opinions()? {
        let Ok(fields) = frontmatter::parse(&repo.read(&path)?) else {
            continue;
        };

        match fields.get("sources") {
            None | Some(Value::Null) => {}
            Some(Value::String(text)) if text.is_empty() => {}
            Some(Value::Sequence(items)) => citing.push(Citing {
                path,
                ids: items
                    .iter()
                    .map(|item| frontmatter::scalar(item).unwrap_or_default())
                    .collect(),
            }),
            Some(_) => errors.push(format!("{path}: 'sources' must be a list")),
        }
    }

    // A template lists the same IDs comma-separated inside its one-line comment header.
    for path in repo.header_templates()? {
        let Ok(fields) = comment_header::parse(&repo.read(&path)?) else {
            continue;
        };

        if let Some(mut ids) = fields.get("sources").and_then(frontmatter::list) {
            // validate-metadata reports a blank item.
            ids.retain(|id| !id.is_empty());
            citing.push(Citing { path, ids });
        }
    }

    Ok(citing)
}

struct Entry {
    bucket: Bucket,
    notes: String,
}

struct Roster {
    entries: HashMap<String, Entry>,
    discovery: HashSet<String>,
    corroborate: HashSet<String>,
    tables: usize,
    notes: usize,
}

/// Where the roster parser is: outside the notes, in a table's section, or in the notes,
/// before the first source's heading or inside one source's section.
enum Place {
    Elsewhere,
    Table(Bucket),
    Notes(Option<String>),
}

/// The roster as it's read, line by line.
struct Parser<'a> {
    errors: &'a mut Vec<String>,
    place: Place,
    entries: HashMap<String, Entry>,
    // Notes sections in file order, for the same alphabetical check the tables get.
    note_ids: Vec<String>,
    notes: HashMap<String, String>,
    // IDs in the order they appear, one list per table. Order is checked per table, not
    // across the file, because the watch list starts over at 'a'.
    tables: Vec<(String, Vec<String>)>,
    // The Citable section states how many people and publications its table holds, and the
    // site shows that sentence. A hand-kept count drifts with every admission, so the rows
    // are counted here and the sentence has to agree.
    stated: Option<String>,
    people: usize,
    publications: usize,
}

impl Roster {
    fn parse(text: &str, errors: &mut Vec<String>) -> Self {
        let mut parser = Parser {
            errors,
            place: Place::Elsewhere,
            entries: HashMap::new(),
            note_ids: Vec::new(),
            notes: HashMap::new(),
            tables: Vec::new(),
            stated: None,
            people: 0,
            publications: 0,
        };
        for line in text.split('\n') {
            parser.line(line);
        }
        parser.finish()
    }
}

impl Parser<'_> {
    fn line(&mut self, line: &str) {
        if let Some(heading) = line.strip_prefix("## ") {
            self.section(line, heading);
            return;
        }

        match &self.place {
            Place::Notes(_) if line.starts_with("### ") => self.notes_heading(line),
            Place::Notes(Some(id)) => {
                if let Some(body) = self.notes.get_mut(id) {
                    body.push('\n');
                    body.push_str(line);
                }
            }
            Place::Table(bucket) => {
                let bucket = *bucket;
                if bucket == Bucket::Citable
                    && let Some(count) = CITABLE_COUNT.captures(line)
                {
                    self.stated = Some(format!(
                        "{} sources: {} people and {} publications",
                        &count[1], &count[2], &count[3]
                    ));
                } else if line.starts_with('|') {
                    self.row(bucket, line);
                }
            }
            Place::Notes(None) | Place::Elsewhere => {}
        }
    }

    fn section(&mut self, line: &str, heading: &str) {
        self.place = if line.starts_with(NOTES_HEADING) {
            Place::Notes(None)
        } else if let Some(bucket) = Bucket::of_heading(line) {
            self.tables.push((heading.trim().to_string(), Vec::new()));
            Place::Table(bucket)
        } else {
            Place::Elsewhere
        };
    }

    // A '### `id`' heading opens a source's notes. Any other level-3 heading inside the notes
    // is ignored, and so is the text under it.
    fn notes_heading(&mut self, line: &str) {
        let Some(id) = NOTES_HEADING_ID.captures(line).map(|id| id[1].to_string()) else {
            return;
        };
        self.note_ids.push(id.clone());
        if self.notes.contains_key(&id) {
            self.errors.push(format!(
                "{ROSTER}: source id '{id}' has more than one notes section"
            ));
        } else {
            self.notes.insert(id.clone(), line.to_string());
        }
        self.place = Place::Notes(Some(id));
    }

    fn row(&mut self, bucket: Bucket, line: &str) {
        let cells: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        // A header or separator row has no ID.
        let Some(id) = SOURCE_ID.captures(cells[0]).map(|id| id[1].to_string()) else {
            return;
        };

        if let Some((_, ids)) = self.tables.last_mut() {
            ids.push(id.clone());
        }

        // The site reads the kind to decide how to take a source's name from its link, so a
        // row missing it, or one the site doesn't know, fails here rather than in the site
        // build.
        match cells.get(1).filter(|_| cells.len() >= 5) {
            None => self.errors.push(format!(
                "{ROSTER}: the row for '{id}' has {} cells, not the 5 of id, Kind, Source, Focus and Since",
                cells.len()
            )),
            Some(&"person") if bucket == Bucket::Citable => self.people += 1,
            Some(&"publication") if bucket == Bucket::Citable => self.publications += 1,
            Some(&("person" | "publication")) => {}
            Some(kind) => self.errors.push(format!(
                "{ROSTER}: the row for '{id}' has Kind '{kind}', not 'person' or 'publication'"
            )),
        }

        match self.entries.entry(id) {
            Slot::Occupied(slot) => self.errors.push(format!(
                "{ROSTER}: source id '{}' appears on more than one row: ids are unique",
                slot.key()
            )),
            Slot::Vacant(slot) => {
                slot.insert(Entry {
                    bucket,
                    notes: String::new(),
                });
            }
        }
    }

    fn finish(mut self) -> Roster {
        self.check_count();
        if self.entries.is_empty() {
            self.errors.push(format!(
                "{ROSTER}: no source rows parsed: roster tables may have changed shape"
            ));
        }
        self.check_order();
        self.check_notes();

        // The markings are read off the section, so fold it in before looking for them.
        for (id, body) in std::mem::take(&mut self.notes) {
            if let Some(entry) = self.entries.get_mut(&id) {
                entry.notes = body;
            }
        }

        let marked = |marker: &str| -> HashSet<String> {
            self.entries
                .iter()
                .filter(|(_, entry)| entry.notes.contains(marker))
                .map(|(id, _)| id.clone())
                .collect()
        };
        let discovery = marked(DISCOVERY_MARKER);
        // Rows admitted on track record but thin on depth: citable, never the only citation.
        let corroborate = marked(CORROBORATE_MARKER);

        Roster {
            discovery,
            corroborate,
            tables: self.tables.len(),
            notes: self.note_ids.len(),
            entries: self.entries,
        }
    }

    fn check_count(&mut self) {
        let expected = format!(
            "{} sources: {} people and {} publications",
            self.people + self.publications,
            self.people,
            self.publications
        );
        match &self.stated {
            None => self.errors.push(format!(
                "{ROSTER}: '## Citable' has no sentence of the form 'The table lists N sources: N people and N publications.'"
            )),
            Some(stated) if *stated != expected => self.errors.push(format!(
                "{ROSTER}: '## Citable' says it lists {stated}, but the table has {expected}"
            )),
            Some(_) => {}
        }
    }

    // Roster tables are kept alphabetical by ID (vet-source), so a new row lands in one
    // predictable place. Nothing about a 30-row table makes a misplaced row visible.
    fn check_order(&mut self) {
        for (heading, ids) in &self.tables {
            for pair in ids.windows(2).filter(|pair| pair[0] > pair[1]) {
                self.errors.push(format!(
                    "{ROSTER}: '{heading}' isn't sorted by id: '{}' follows '{}'",
                    pair[1], pair[0]
                ));
            }
        }
    }

    fn check_notes(&mut self) {
        for id in &self.note_ids {
            match self.entries.get(id) {
                // A notes section for an ID that no row declares is a leftover from a
                // demotion or a typo, and would look authoritative while applying to nothing.
                None => self.errors.push(format!(
                    "{ROSTER}: '{NOTES_HEADING}' has a section for '{id}', which is on no roster table"
                )),
                // An opted-out source's notes go with it: the evidence was about work it asked
                // us to stop citing, and its row and the decision log are all the roster keeps.
                Some(entry) if entry.bucket == Bucket::OptedOut => self.errors.push(format!(
                    "{ROSTER}: '{NOTES_HEADING}' has a section for '{id}', which has opted out: delete the section"
                )),
                Some(_) => {}
            }
        }

        for pair in self.note_ids.windows(2).filter(|pair| pair[0] > pair[1]) {
            self.errors.push(format!(
                "{ROSTER}: '{NOTES_HEADING}' isn't sorted by id: '{}' follows '{}'",
                pair[1], pair[0]
            ));
        }
    }
}

fn check_citations(path: &str, ids: &[String], roster: &Roster, errors: &mut Vec<String>) {
    for id in ids {
        // A house profile isn't on the roster. The pairing check holds it to its blocks.
        if house::profile_of(id).is_some() {
            continue;
        }

        if id == "house" {
            errors.push(format!(
                "{path}: 'house' names no profile: write {}<profile>, such as {}simon-mckenna",
                house::PREFIX,
                house::PREFIX
            ));
            continue;
        }

        let Some(entry) = roster.entries.get(id) else {
            errors.push(format!(
                "{path}: source '{id}' isn't on the roster in {ROSTER}"
            ));
            continue;
        };

        match entry.bucket {
            Bucket::WatchList => errors.push(format!(
                "{path}: source '{id}' is on the watch list and may not feed opinions or templates: corroborate with a citable source or admit it via vet-source"
            )),
            Bucket::OptedOut => errors.push(format!(
                "{path}: source '{id}' has opted out and may not feed opinions or templates: re-source the claim with research-topic, or cut it back to what other citable sources support"
            )),
            Bucket::Citable if roster.discovery.contains(id) => errors.push(format!(
                "{path}: source '{id}' is marked discovery-only and never appears in 'sources:': cite the primary source it led you to"
            )),
            Bucket::Citable => {}
        }
    }

    // A Corroborate-marked source may support the shape of a claim but never the claim alone,
    // so something unmarked has to stand beside it. A house profile doesn't count: it's its
    // owner's position, not a second reading of the evidence.
    let marked = ids.iter().any(|id| roster.corroborate.contains(id));
    let unmarked = ids.iter().any(|id| {
        !roster.corroborate.contains(id)
            && roster.entries.contains_key(id)
            && !roster.discovery.contains(id)
    });
    if marked && !unmarked {
        errors.push(format!(
            "{path}: every citable source here is marked '{CORROBORATE_MARKER}': add a citable source that isn't, or drop the claim"
        ));
    }
}

// A house profile in the sources and its blocks or regions always appear together, and every
// house opinion sits inside one, so removing them leaves no house opinion behind.
fn check_house(path: &str, ids: &[String], text: &str, errors: &mut Vec<String>) {
    let spans = house::spans(path, text, errors);
    let kind = if house::is_template(path) {
        "region"
    } else {
        "block"
    };
    let declared: BTreeSet<&str> = ids.iter().filter_map(|id| house::profile_of(id)).collect();
    let found: BTreeSet<&str> = spans.iter().map(|span| span.profile.as_str()).collect();

    for profile in declared.difference(&found) {
        errors.push(format!(
            "{path}: sources name {}{profile}, but no house {kind} here belongs to it",
            house::PREFIX
        ));
    }

    for profile in found.difference(&declared) {
        errors.push(format!(
            "{path}: a house {kind} belongs to {profile}, but sources don't name {}{profile}",
            house::PREFIX
        ));
    }

    for span in spans.iter().filter(|span| !span.marked) {
        errors.push(format!(
            "{path}:{}: the house {kind} for {} doesn't contain '{}'",
            span.start + 1,
            span.profile,
            house::MARKING
        ));
    }

    for (index, line) in text.split('\n').enumerate() {
        if line.contains(house::MARKING)
            && !spans
                .iter()
                .any(|span| span.start < index && index < span.end)
        {
            errors.push(format!(
                "{path}:{}: '{}' outside a house {kind}, so the default copy would include it",
                index + 1,
                house::MARKING
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    const ROSTER_TEXT: &str = "# Awesome humans\n\n## Citable: quotable in opinions and templates\n\nThe table lists 3 sources: 2 people and 1 publications.\n\n| ID | Kind | Source | Focus | Since |\n| --- | --- | --- | --- | --- |\n| `burntsushi` | person | [Andrew Gallant: Blog](https://blog.burntsushi.net/) | Regex, errors | 2014 |\n| `matklad` | person | [Alex Kladov: Blog](https://matklad.github.io/) | Tooling | 2017 |\n| `rust-docs` | publication | [The Rust Programming Language](https://doc.rust-lang.org/) | Language | 2015 |\n\n## Watch list\n\n| ID | Kind | Source | Focus | Since |\n| --- | --- | --- | --- | --- |\n| `newcomer` | person | [New Comer](https://example.org/) | Async | 2025 |\n\n## Opted out\n\n| ID | Kind | Source | Focus | Since |\n| --- | --- | --- | --- | --- |\n\n## Source notes\n\n### `matklad`: Citable, **Corroborate.**\n\nNotes.\n\n## Decision log\n";

    fn roster() -> String {
        ROSTER_TEXT.to_string()
    }

    fn opinion(sources: &str, body: &str) -> String {
        format!(
            "---\ntargets: [rust-1.99]\nlast-reviewed: 2026-10-14\nsources: [{sources}]\n---\n# Rust\n\n{body}"
        )
    }

    /// A repository with the roster and nothing that cites it, for a test to add to.
    fn repository() -> Fixture {
        Fixture::new()
            .file(ROSTER, &roster())
            .dir("opinions")
            .dir("templates")
    }

    fn errors(fixture: &Fixture) -> Vec<String> {
        run(&fixture.repo()).expect("readable files").errors
    }

    #[test]
    fn a_missing_roster_is_an_error() {
        let fixture = Fixture::new()
            .file("opinions/rust.md", &opinion("rust-docs", ""))
            .dir("templates");
        let error = run(&fixture.repo()).err().expect("no roster");
        assert_eq!(error.to_string(), "can't read AWESOME-HUMANS.md");
    }

    #[test]
    fn citable_sources_are_clean() {
        let fixture = repository().file("opinions/rust.md", &opinion("matklad, rust-docs", ""));
        assert_eq!(errors(&fixture), Vec::<String>::new());
    }

    #[test]
    fn a_wrong_count_sentence_is_a_finding() {
        let fixture = repository().file(ROSTER, &roster().replace("The table lists", "It lists"));
        assert_eq!(
            errors(&fixture),
            [
                "AWESOME-HUMANS.md: '## Citable' has no sentence of the form 'The table lists N sources: N people and N publications.'"
            ]
        );

        let fixture = repository().file(ROSTER, &roster().replace("2 people", "3 people"));
        assert_eq!(
            errors(&fixture),
            [
                "AWESOME-HUMANS.md: '## Citable' says it lists 3 sources: 3 people and 1 publications, but the table has 3 sources: 2 people and 1 publications"
            ]
        );
    }

    #[test]
    fn a_duplicate_roster_id_is_a_finding() {
        let duplicate = roster().replace("| `newcomer` |", "| `matklad` |");
        let fixture = repository().file(ROSTER, &duplicate);
        assert_eq!(
            errors(&fixture),
            ["AWESOME-HUMANS.md: source id 'matklad' appears on more than one row: ids are unique"]
        );
    }

    #[test]
    fn an_unsorted_table_is_a_finding() {
        let unsorted = roster().replace("`burntsushi`", "`zz-top`");
        let fixture = repository().file(ROSTER, &unsorted);
        assert_eq!(
            errors(&fixture),
            [
                "AWESOME-HUMANS.md: 'Citable: quotable in opinions and templates' isn't sorted by id: 'matklad' follows 'zz-top'"
            ]
        );
    }

    #[test]
    fn an_orphaned_notes_section_is_a_finding() {
        let orphan = roster().replace("### `matklad`", "### `nobody`");
        let fixture = repository().file(ROSTER, &orphan);
        assert_eq!(
            errors(&fixture),
            [
                "AWESOME-HUMANS.md: '## Source notes' has a section for 'nobody', which is on no roster table"
            ]
        );
    }

    #[test]
    fn sources_that_cant_be_cited_are_findings() {
        let fixture = repository()
            .file("opinions/a.md", &opinion("newcomer, rust-docs", ""))
            .file("opinions/b.md", &opinion("matklad", ""))
            .file("opinions/c.md", &opinion("house, unknown", ""));
        assert_eq!(
            errors(&fixture),
            [
                "opinions/a.md: source 'newcomer' is on the watch list and may not feed opinions or templates: corroborate with a citable source or admit it via vet-source",
                "opinions/b.md: every citable source here is marked '**Corroborate.**': add a citable source that isn't, or drop the claim",
                "opinions/c.md: 'house' names no profile: write house:<profile>, such as house:simon-mckenna",
                "opinions/c.md: source 'unknown' isn't on the roster in AWESOME-HUMANS.md",
            ]
        );
    }

    #[test]
    fn a_house_profile_pairs_with_its_blocks() {
        let block = "/// house | simon-mckenna\n\n**House:** Deny warnings.\n\n///\n";
        let fixture = repository()
            .file(
                "opinions/a.md",
                &opinion("house:simon-mckenna, rust-docs", block),
            )
            .file(
                "opinions/b.md",
                &opinion("house:simon-mckenna, rust-docs", ""),
            )
            .file("opinions/c.md", &opinion("rust-docs", block))
            .file(
                "opinions/d.md",
                &opinion("rust-docs", "**House:** Loose.\n"),
            );
        assert_eq!(
            errors(&fixture),
            [
                "opinions/b.md: sources name house:simon-mckenna, but no house block here belongs to it",
                "opinions/c.md: a house block belongs to simon-mckenna, but sources don't name house:simon-mckenna",
                "opinions/d.md:8: '**House:**' outside a house block, so the default copy would include it",
            ]
        );
    }

    #[test]
    fn a_house_region_needs_the_marking() {
        let template = "# awesome-humans/rust template | targets: rust-1.99 | last-reviewed: 2026-10-14 | sources: house:simon-mckenna, rust-docs\n# house:simon-mckenna begin\nwarnings = \"deny\"\n# house:simon-mckenna end\n";
        let fixture = repository().file("templates/Cargo.toml", template);
        assert_eq!(
            errors(&fixture),
            [
                "templates/Cargo.toml:2: the house region for simon-mckenna doesn't contain '**House:**'"
            ]
        );
    }
}
