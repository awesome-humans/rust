//! The roster, split so that no page holds all of it, and exported as `sources.json`. The
//! overview holds the admission criteria and the shape of a source's notes, each roster table
//! gets a page beside the notes for the sources in it, each collapsed so the page reads as a
//! list of sources, and the decision log gets its own. A source's collapsed notes keep the
//! anchor its heading had, and the site's open-details.js opens them when linked to.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::{Captures, Regex};
use serde_json::{Map, Value, json};

use super::links::SameFileAnchors;
use super::paths::{Page, slug};
use super::{HEADING, Output, Site};
use crate::repo::RepoPath;
use crate::roster::{Bucket, ROSTER};

pub const SCHEMA_BASE: &str =
    "https://raw.githubusercontent.com/awesome-humans/website/main/schemas";

// The ID cell that opens a roster table row: | `id` |.
static TABLE_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\| `(?<id>[a-z0-9-]+)` +\|").expect("valid pattern"));

// A whole roster table row: | `id` | Kind | Source | Focus | Since |.
static ROSTER_ROW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\| `(?<id>[a-z0-9-]+)` +\| (?<kind>person|publication) +\| (?<source>[^|]+)\| (?<focus>[^|]+)\| (?<since>[^|]+)\|$")
        .expect("valid pattern")
});

static FIRST_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[(?<text>[^\]]+)\]\((?<url>https://[^)\s]+)\)").expect("valid pattern")
});
static PERSON_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?<name>.+?)(?::\s| \(|'s\s|$)").expect("valid pattern"));
static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^~?\d{4}").expect("valid pattern"));
static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new("`([^`]+)`").expect("valid pattern"));
static STRONG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*(.+?)\*\*").expect("valid pattern"));

/// A page of the roster besides its overview.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RosterPage {
    Citable,
    WatchList,
    DecisionLog,
}

impl RosterPage {
    pub fn page(self) -> Page {
        Page::new(match self {
            Self::Citable => "awesome-humans/citable.md",
            Self::WatchList => "awesome-humans/watch-list.md",
            Self::DecisionLog => "awesome-humans/decision-log.md",
        })
    }

    /// The page for a source's notes, from their heading's standing: '### `id`: Citable'.
    fn for_notes(heading: &str) -> Option<Self> {
        if !heading.starts_with("### `") {
            return None;
        }
        if heading.contains("`: Citable") {
            Some(Self::Citable)
        } else if heading.contains("`: Watch list") {
            Some(Self::WatchList)
        } else {
            None
        }
    }
}

/// The roster, read and split into its pages.
pub struct RosterLayout {
    text: String,
    /// Each page's Markdown, in the order the pages are first filled, which decides the
    /// fallback when an anchor is on more than one page.
    pages: Vec<(Page, String)>,
    /// Each heading anchor in the roster, and the pages holding it, flagging a page's title.
    pub anchors: HashMap<String, Vec<(Page, bool)>>,
}

impl RosterLayout {
    /// Splits the roster across its overview page and the others, and reports a section or a
    /// source's notes that have no page.
    pub fn split(text: String, overview: &Page) -> (Self, Vec<String>) {
        let mut findings = Vec::new();
        let mut pages: Vec<(Page, String)> = Vec::new();

        let sections = split_before(&text, "## ");
        append(&mut pages, overview.clone(), &sections[0]);
        for section in &sections[1..] {
            let first_line = section.lines().next().unwrap_or_default();
            let under_its_page = format!("{}\n## Source notes\n\n", &section[1..]);
            if [
                "## Admission criteria",
                "## Named references",
                "## Opted out",
            ]
            .iter()
            .any(|heading| section.starts_with(heading))
            {
                append(&mut pages, overview.clone(), section);
            } else if section.starts_with("## Citable") {
                append(&mut pages, RosterPage::Citable.page(), &under_its_page);
            } else if section.starts_with("## Watch list") {
                append(&mut pages, RosterPage::WatchList.page(), &under_its_page);
            } else if section.starts_with("## Decision log") {
                append(&mut pages, RosterPage::DecisionLog.page(), &section[1..]);
            } else if section.starts_with("## Source notes") {
                let notes = split_before(section, "### ");
                append(&mut pages, overview.clone(), &notes[0]);
                for note in &notes[1..] {
                    let heading = note.lines().next().unwrap_or_default();
                    let page = RosterPage::for_notes(heading).map(RosterPage::page);
                    match page {
                        // The notes follow their table's page, so that page exists already.
                        Some(page) if pages.iter().any(|(name, _)| *name == page) => {
                            append(&mut pages, page, &collapsible(note));
                        }
                        _ => findings.push(format!(
                            "{ROSTER}: no roster page for the notes headed {heading}"
                        )),
                    }
                }
            } else {
                findings.push(format!(
                    "{ROSTER}: no site page for the section headed {first_line}; add one in xtask/src/build_site/roster.rs"
                ));
            }
        }

        // Each ID in a roster table links to the source's notes on the same page, when it has
        // any.
        for (page, body) in &mut pages {
            if *page == RosterPage::Citable.page() || *page == RosterPage::WatchList.page() {
                *body = link_ids_to_notes(body);
            }
        }

        let mut anchors: HashMap<String, Vec<(Page, bool)>> = HashMap::new();
        for (page, body) in &pages {
            for heading in HEADING.captures_iter(body) {
                let anchor = heading
                    .name("id")
                    .map_or_else(|| slug(&heading["text"]), |id| id.as_str().to_string());
                let is_title = heading
                    .name("hashes")
                    .is_some_and(|hashes| hashes.len() == 1);
                anchors
                    .entry(anchor)
                    .or_default()
                    .push((page.clone(), is_title));
            }
        }

        (
            Self {
                text,
                pages,
                anchors,
            },
            findings,
        )
    }

    /// The anchor of a source's notes heading, if it has notes.
    pub fn notes_heading(&self, id: &str) -> Option<String> {
        Regex::new(&format!(r"(?m)^### (`{}`.*)$", regex::escape(id)))
            .expect("an escaped ID makes a valid pattern")
            .captures(&self.text)
            .map(|heading| slug(&heading[1]))
    }
}

/// Adds to a page's Markdown, starting the page when it's new.
fn append(pages: &mut Vec<(Page, String)>, page: Page, content: &str) {
    match pages.iter_mut().find(|(name, _)| *name == page) {
        Some((_, body)) => body.push_str(content),
        None => pages.push((page, content.to_string())),
    }
}

/// Links each table ID to the source's collapsed notes on the same page.
fn link_ids_to_notes(body: &str) -> String {
    TABLE_ID
        .replace_all(body, |row: &Captures| {
            let id = &row["id"];
            let note = Regex::new(&format!(
                r#"(?m)^<details id="({}-(?:citable|watch-list)[^"]*)""#,
                regex::escape(id)
            ))
            .expect("an escaped ID makes a valid pattern")
            .captures(body)
            .map(|found| found[1].to_string());
            note.map_or_else(
                || row[0].to_string(),
                |anchor| format!("| [`{id}`](#{anchor}) |"),
            )
        })
        .into_owned()
}

impl Site<'_> {
    /// Each roster page, with its links pointing from where it now lives.
    pub(super) fn roster_pages(&self) -> Output {
        let mut out = Output::default();
        let roster = RepoPath::new(ROSTER);
        for (page, text) in &self.roster.pages {
            let staged = self.rewrite(
                &roster,
                &format!("{}\n", text.trim_end_matches('\n')),
                SameFileAnchors::OnPage,
                page,
                &mut out.findings,
            );
            out.write(page.clone(), staged);
        }
        out
    }

    /// The roster export. An opted-out source is exported too, so intake can turn away a
    /// suggestion of it.
    pub(super) fn sources(&self) -> Output {
        let mut out = Output::default();
        let sections = split_before(&self.roster.text, "## ");
        let mut sources: Vec<Value> = Vec::new();
        for bucket in Bucket::ALL {
            let heading = bucket.heading();
            let Some(text) = sections.iter().find(|section| section.starts_with(heading)) else {
                out.findings
                    .push(format!("{ROSTER}: no '{heading}' section to export"));
                continue;
            };

            for row in ROSTER_ROW.captures_iter(text) {
                match self.source(&row, bucket) {
                    Ok(source) => sources.push(source),
                    Err(finding) => out.findings.push(finding),
                }
            }
        }

        sources.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        let document = json!({
            "$schema": format!("{SCHEMA_BASE}/sources.schema.json"),
            "version": 1,
            "sources": sources,
        });
        out.write(Page::new("sources.json"), to_json(&document));
        out
    }

    /// One source in `sources.json`, from its roster row and its notes, which hold the marking. A person's name is the start of their Source link text, before
    /// ": ", " (", or "'s". A publication's is the whole link text. Since keeps only its
    /// leading year, so "~2016 (old docs)" exports as "~2016".
    fn source(&self, row: &Captures, bucket: Bucket) -> Result<Value, String> {
        let id = &row["id"];
        let kind = &row["kind"];
        let link = FIRST_LINK
            .captures(&row["source"])
            .ok_or_else(|| format!("{ROSTER}: the Source cell for '{id}' has no link"))?;

        let text = &link["text"];
        let name = match PERSON_NAME
            .captures(text)
            .and_then(|found| found.name("name"))
        {
            Some(name) if kind == "person" => name.as_str(),
            _ => text,
        };

        let since = row["since"].trim();
        let year = YEAR.find(since).map(|year| year.as_str().to_string());
        if year.is_none() && since != "—" {
            return Err(format!(
                "{ROSTER}: the Since cell for '{id}' is '{since}', not a year, a ~year, or —"
            ));
        }

        let notes = notes_for(&self.roster.text, id);
        let marking = if notes.contains("**Discovery-only.**") {
            Some("discovery-only")
        } else if notes.contains("**Corroborate.**") {
            Some("corroborate")
        } else {
            None
        };

        let mut source = Map::new();
        source.insert("id".into(), id.into());
        source.insert("name".into(), name.into());
        source.insert("kind".into(), kind.into());
        source.insert("url".into(), link["url"].into());
        source.insert("standing".into(), bucket.standing().into());
        if let Some(marking) = marking {
            source.insert("marking".into(), marking.into());
        }
        source.insert("focus".into(), row["focus"].trim().into());
        source.insert("since".into(), year.map_or(Value::Null, Value::String));
        Ok(Value::Object(source))
    }
}

/// A source's notes with their heading, up to the next source's or the end of the section, as
/// `validate-sources` reads them. Empty when it has none.
fn notes_for(roster: &str, id: &str) -> String {
    let heading = format!("### `{id}`");
    let mut lines = roster
        .lines()
        .skip_while(|line| !line.starts_with(&heading));
    let first = lines.next().unwrap_or_default();
    std::iter::once(first)
        .chain(lines.take_while(|line| !line.starts_with("## ") && !line.starts_with("### `")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A JSON document as the site reads it: pretty-printed, with a final newline.
pub fn to_json(document: &Value) -> String {
    serde_json::to_string_pretty(document).expect("a JSON value always serialises") + "\n"
}

/// Turns a source's notes, headed '### `id`: Citable', into a collapsed block whose id is the
/// anchor the heading had, so links to it still land.
fn collapsible(note: &str) -> String {
    let (heading, body) = note.split_once('\n').unwrap_or((note, ""));
    let heading = &heading[4..];
    let summary = STRONG
        .replace_all(
            &CODE.replace_all(&html_encode(heading), "<code>$1</code>"),
            "<strong>$1</strong>",
        )
        .into_owned();
    format!(
        "<details id=\"{}\" markdown=\"1\">\n<summary>{summary}</summary>\n\n{}\n\n</details>\n\n",
        slug(heading),
        body.trim_matches('\n')
    )
}

fn html_encode(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Splits Markdown before each line that starts with the prefix, keeping the text ahead of the
/// first such line as the first part.
fn split_before(text: &str, prefix: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    for line in text.split_inclusive('\n') {
        if line.starts_with(prefix) {
            parts.push(String::new());
        }
        if let Some(part) = parts.last_mut() {
            part.push_str(line);
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::notes_for;

    #[test]
    fn a_sources_notes_run_to_the_next_source() {
        let roster = "## Source notes\n\n### `ada`: Citable\n\n### Books\n\n**Corroborate.** Dated.\n\n### `bea`: Citable, **Discovery-only.**\n\nLinks.\n\n## Decision log\n\nMore.\n";
        assert_eq!(
            notes_for(roster, "ada"),
            "### `ada`: Citable\n\n### Books\n\n**Corroborate.** Dated.\n"
        );
        assert_eq!(
            notes_for(roster, "bea"),
            "### `bea`: Citable, **Discovery-only.**\n\nLinks.\n"
        );
        assert_eq!(notes_for(roster, "cal"), "");
    }
}
