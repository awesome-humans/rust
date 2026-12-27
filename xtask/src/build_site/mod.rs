//! `build-site`: stages the Rust ecosystem's pages of awesome-humans.net, under `/rust/`.
//! They're generated from this repository's own files, so the site never keeps a second copy
//! to drift: README.md up to its layout section becomes the overview, `opinions/`,
//! `research/`, and `skills/` are copied in full, the roster is split into a page per section, and every file
//! under `templates/` gets a page showing it. `llms.txt` points agents at raw copies of the
//! files under `raw/`, on the site itself, so an agent allowed to fetch only the site can read
//! every one. The agent instructions the skills link to, AGENTS.md and `agents/`, get copies
//! too, and a copy links to a file's page on the site when the file has a page and no copy.
//! Relative links are rewritten to the page they now point at, or to GitHub for a file the
//! site doesn't publish. The navigation is generated too: the opinions take their titles and
//! order from README.md's Scope list, and the skills theirs from its Maintenance via skills
//! table, which `validate-readme-index` holds to the directories.
//!
//! It follows the awesome-humans/website staging contract
//! (<https://github.com/awesome-humans/website#staging-contract>): everything goes under
//! `<dir>/rust/`, with the diagrams in `rust/assets/`, the section's navigation in `nav.json`,
//! the roster in `sources.json`, and this ecosystem's own `llms.txt`. The website repository
//! adds the shared pages, the configuration, and the root `llms.txt`, and builds the site.
//!
//! House opinions stay in the pages as house blocks, and the site shows a profile's only to a
//! reader who chooses it. A template with house regions shows its default copy, with each
//! profile's copy in a house block below it. Agents get the same choice as files: `llms.txt`
//! links copies with every house block and region removed, under `raw/none/`, and
//! `llms-<profile>.txt` links copies with only that profile's, under `raw/<profile>/`. Each
//! copy of an opinion has a citation-free copy beside it, `<name>.citation-free.md.txt`, which
//! the llms files list first, for applying the rules, and the cited copies after, for research.
//!
//! Every page is rendered in memory first, and each part returns its pages and findings. Only
//! a run with no findings writes anything: it stages into a temporary directory beside
//! `<dir>/rust/` and moves that into place, so a failed run leaves the last good output as it
//! was, rather than half of a new one.

mod links;
mod llms;
mod nav;
mod pages;
mod paths;
mod roster;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context as _, Result};
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use regex::Regex;

use self::paths::{Page, skill_path, template_page};
use self::roster::RosterLayout;
use crate::export_diagrams;
use crate::house::{self, Profile};
use crate::repo::{self, Repo, RepoPath};
use crate::roster::ROSTER;

pub const ECOSYSTEM: &str = "rust";
const ECOSYSTEM_NAME: &str = "Rust";
const REPOSITORY: &str = "awesome-humans/rust";
const SITE_URL: &str = "https://awesome-humans.net/";
const HOUSE_OPINIONS: &str = "HOUSE-OPINIONS.md";
const README: &str = "README.md";
const AGENTS: &str = "AGENTS.md";
const AGENT_INSTRUCTIONS: &str = "agents";

// A bullet in README.md's Scope list: - **[Title](opinions/file.md):** what it covers.
static SCOPE_BULLET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^- \*\*\[(?<title>[^\]]+)\]\((?<path>opinions/[^)]+)\):\*\*(?<summary>.*)$")
        .expect("valid pattern")
});

// A row in README.md's Maintenance via skills table: | [`name`](skills/name/SKILL.md) | purpose |.
static SKILL_ROW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^\| \[`(?<name>[^`]+)`\]\(skills/[^)]+\)\s*\|\s*(?<purpose>.*?)\s*\|$")
        .expect("valid pattern")
});

// A heading, or the opening of a source's collapsed notes, which stands in for one.
static HEADING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^(?:(?<hashes>#{1,6}) (?<text>.+)|<details id="(?<id>[^"]+)".*)$"#)
        .expect("valid pattern")
});

/// Stages the pages into `<out>/rust/`, or returns the findings that stopped a page or link
/// resolving and leaves `<out>/rust/` as it was. An I/O failure is an error.
pub fn run(repo: &Repo, out: &Path) -> Result<Vec<String>> {
    let staged = stage(repo)?;
    if staged.findings.is_empty() {
        publish(out, &staged.files)?;
    }
    Ok(staged.findings)
}

/// Pages a part of the site rendered, and the findings it hit along the way.
#[derive(Default)]
struct Output {
    files: Vec<(Page, String)>,
    findings: Vec<String>,
}

impl Output {
    fn write(&mut self, page: Page, content: impl Into<String>) {
        self.files.push((page, content.into()));
    }

    fn extend(&mut self, other: Self) {
        self.files.extend(other.files);
        self.findings.extend(other.findings);
    }
}

/// One bullet of README.md's Scope list.
struct ScopeBullet {
    title: String,
    path: RepoPath,
    summary: String,
}

/// One row of README.md's Maintenance via skills table.
struct Skill {
    name: String,
    purpose: String,
}

/// An open research topic and its title.
struct ResearchTopic {
    path: RepoPath,
    title: String,
}

/// What the site is made of, read once: where each file lands, and which files get raw
/// copies. Nothing changes it once it's built, so each part renders from a shared reference.
struct Site<'a> {
    repo: &'a Repo,
    // Where each repository file lands on the site. A link to anything else goes to GitHub.
    pages: HashMap<RepoPath, Page>,
    // The files with a copy under raw/ on the site, which llms.txt and the copies link to
    // instead of GitHub, so an agent that can fetch only the site can read every one. Each has
    // the profiles whose house opinions it holds, which is none for most files.
    copied: BTreeMap<RepoPath, Vec<Profile>>,
    // The copied files that are copied as they are, without their house blocks removed.
    verbatim: BTreeSet<RepoPath>,
    roster: RosterLayout,
    // The anchors of the README.md headings that the overview keeps.
    overview_anchors: BTreeSet<String>,
    today: Date,
}

impl Site<'_> {
    fn page(&self, path: &str) -> &Page {
        self.pages
            .get(path)
            .unwrap_or_else(|| panic!("{path} should have a page"))
    }
}

/// Renders every page in memory, in the order the findings are reported.
fn stage(repo: &Repo) -> Result<Output> {
    let mut out = Output::default();
    let readme = repo.read(README)?;

    let opinions = repo.opinions()?;
    let (research, findings) = research_topics(repo)?;
    out.findings.extend(findings);
    let mut templates = repo.template_files()?;
    templates.sort_by_key(|path| path.as_str().to_lowercase());
    let diagrams = repo.files_in(export_diagrams::OUTPUT, "svg")?;

    let skills: Vec<Skill> = SKILL_ROW
        .captures_iter(&readme)
        .map(|row| Skill {
            name: row["name"].to_string(),
            purpose: row["purpose"].to_string(),
        })
        .collect();
    let scope: Vec<ScopeBullet> = SCOPE_BULLET
        .captures_iter(&readme)
        .map(|bullet| ScopeBullet {
            title: bullet["title"].to_string(),
            path: RepoPath::new(&bullet["path"]),
            summary: bullet["summary"].to_string(),
        })
        .collect();

    // validate-sources holds each house opinion to its sources list, so a malformed one is
    // an error here too, rather than a page that shows the wrong thing.
    let mut copied = BTreeMap::new();
    for path in opinions.iter().chain(&templates) {
        let found = house::profiles(path.as_str(), &repo.read(path)?, &mut out.findings);
        copied.insert(path.clone(), found);
    }

    // The files copied as they are. The loop above doesn't scan them for house opinions,
    // and the ones that describe house opinions show a block as an example, so removing
    // house blocks from a copy could take text that belongs in it. The skills link to the
    // agent instructions, so those are copied too.
    let mut verbatim: BTreeSet<RepoPath> = skills
        .iter()
        .map(|skill| skill_path(&skill.name))
        .chain([ROSTER, HOUSE_OPINIONS, AGENTS].map(RepoPath::new))
        .chain(repo.markdown_in(AGENT_INSTRUCTIONS)?)
        .collect();
    verbatim.retain(|path| repo.is_file(path));
    for path in &verbatim {
        copied.insert(path.clone(), Vec::new());
    }

    let pages = page_map(&opinions, &research, &templates, &skills, &diagrams);
    let (roster, findings) = RosterLayout::split(repo.read(ROSTER)?, &pages[ROSTER]);
    out.findings.extend(findings);

    let site = Site {
        repo,
        pages,
        copied,
        verbatim,
        roster,
        overview_anchors: pages::overview_anchors(&readme),
        today: Timestamp::now().to_zoned_datetime(TimeZone::UTC).date(),
    };

    out.extend(site.diagrams(&diagrams)?);
    out.extend(site.roster_pages());
    out.extend(site.overview(&readme));
    out.extend(site.house_opinions()?);
    for path in &opinions {
        out.extend(site.with_meta(path, pages::Freshness::Shown, "")?);
    }
    out.extend(site.opinion_index(&scope));
    out.extend(site.templates(&templates)?);
    if !research.is_empty() {
        out.extend(site.research(&research)?);
    }
    out.extend(site.skills(&skills)?);
    out.extend(site.raw_copies()?);
    out.extend(site.llms(&scope, &templates, &skills));
    out.extend(site.nav(&scope, &opinions, &templates, &research, &skills));
    out.extend(site.sources());
    let clashes = clashes(&out.files);
    out.findings.extend(clashes);
    Ok(out)
}

/// A finding for each page that a second file lands on, because it would replace the first.
fn clashes(files: &[(Page, String)]) -> Vec<String> {
    let mut taken = BTreeSet::new();
    files
        .iter()
        .filter(|(page, _)| !taken.insert(page))
        .map(|(page, _)| format!("{page}: two files land on this page; rename one of them"))
        .collect()
}

/// Where each repository file lands, relative to `rust/`.
fn page_map(
    opinions: &[RepoPath],
    research: &[ResearchTopic],
    templates: &[RepoPath],
    skills: &[Skill],
    diagrams: &[RepoPath],
) -> HashMap<RepoPath, Page> {
    let fixed = [
        (README, "index.md"),
        (HOUSE_OPINIONS, "house-opinions.md"),
        (ROSTER, "awesome-humans/index.md"),
        (repo::OPINIONS, "opinions/index.md"),
        (repo::TEMPLATES, "templates/index.md"),
        ("templates/projects", "templates/index.md"),
        (repo::SKILLS, "skills/index.md"),
    ]
    .map(|(path, page)| (RepoPath::new(path), Page::new(page)));
    // With no open topics, research/ has no page, and a link to it goes to GitHub.
    let research_index = (!research.is_empty()).then(|| {
        (
            RepoPath::new(repo::RESEARCH),
            Page::new("research/index.md"),
        )
    });

    let skill_pages = skills.iter().flat_map(|skill| {
        let page = Page::new(&format!("skills/{}.md", skill.name));
        [
            (
                RepoPath::new(&format!("skills/{}", skill.name)),
                page.clone(),
            ),
            (skill_path(&skill.name), page),
        ]
    });
    let opinion_pages = opinions.iter().map(|path| {
        (
            path.clone(),
            Page::new(&format!("opinions/{}", path.file_name())),
        )
    });
    let research_pages = research.iter().map(|topic| {
        let page = Page::new(&format!("research/{}", topic.path.file_name()));
        (topic.path.clone(), page)
    });
    let template_pages = templates.iter().map(|template| {
        let page = Page::new(&format!("templates/{}", template_page(template)));
        (template.clone(), page)
    });
    let diagram_pages = diagrams.iter().map(|diagram| {
        let page = Page::new(&format!(
            "{}/{}",
            export_diagrams::OUTPUT,
            diagram.file_name()
        ));
        (diagram.clone(), page)
    });

    fixed
        .into_iter()
        .chain(research_index)
        .chain(skill_pages)
        .chain(opinion_pages)
        .chain(research_pages)
        .chain(template_pages)
        .chain(diagram_pages)
        .collect()
}

/// The open research topics, with their titles, ordered by title. resolve-research deletes a
/// topic once it's resolved, so every file here is open.
fn research_topics(repo: &Repo) -> Result<(Vec<ResearchTopic>, Vec<String>)> {
    let mut topics = Vec::new();
    let mut findings = Vec::new();
    for path in repo.research()? {
        // research/index.md would land on the research overview's page.
        if path.file_name() == "index.md" {
            findings.push(format!(
                "{path}: the research overview takes this page; rename the topic"
            ));
            continue;
        }
        let text = repo.read(&path)?;
        let title = HEADING.captures_iter(&text).find(|heading| {
            heading
                .name("hashes")
                .is_some_and(|hashes| hashes.len() == 1)
        });
        match title {
            Some(title) => topics.push(ResearchTopic {
                path,
                title: title["text"].to_string(),
            }),
            None => findings.push(format!("{path}: no '# ' title")),
        }
    }
    topics.sort_by_key(|topic| topic.title.to_lowercase());
    Ok((topics, findings))
}

/// Writes the pages into a temporary directory beside `<out>/rust/`, then moves it into place,
/// so `<out>/rust/` never holds half a run. Other ecosystems might already have staged beside
/// this one, so only this ecosystem's directory is replaced.
fn publish(out: &Path, files: &[(Page, String)]) -> Result<()> {
    fs::create_dir_all(out).with_context(|| format!("can't create {}", out.display()))?;
    let staging = temporary_directory(out)?;
    for (page, content) in files {
        let path = staging.path().join(page.in_ecosystem());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("can't create {}", parent.display()))?;
        }
        fs::write(&path, content).with_context(|| format!("can't write {}", path.display()))?;
    }

    let target = out.join(ECOSYSTEM);
    if !target.exists() {
        return move_into_place(&staging, &target);
    }

    // The last output moves aside, not away, until the new one is in place, so a move that
    // fails can put it back.
    let previous = temporary_directory(out)?;
    let aside = previous.path().join(ECOSYSTEM);
    fs::rename(&target, &aside)
        .with_context(|| format!("can't move the last output aside from {}", target.display()))?;
    if let Err(error) = move_into_place(&staging, &target) {
        return Err(match fs::rename(&aside, &target) {
            Ok(()) => error,
            Err(restore) => {
                let kept = previous.keep();
                error.context(format!(
                    "and can't put the last output back from {}: {restore}",
                    kept.display()
                ))
            }
        });
    }
    previous.close().with_context(|| {
        format!(
            "staged to {}, but can't remove the last output beside it",
            target.display()
        )
    })
}

/// A directory beside the output that's removed when it's dropped.
fn temporary_directory(out: &Path) -> Result<tempfile::TempDir> {
    tempfile::Builder::new()
        .prefix(&format!(".{ECOSYSTEM}-"))
        .tempdir_in(out)
        .with_context(|| format!("can't create a staging directory in {}", out.display()))
}

/// Moves the staged pages to `target`. Once they've moved, dropping `staging` removes nothing.
fn move_into_place(staging: &tempfile::TempDir, target: &Path) -> Result<()> {
    fs::rename(staging.path(), target).with_context(|| {
        format!(
            "can't move {} to {}",
            staging.path().display(),
            target.display()
        )
    })
}

#[cfg(test)]
mod tests;
