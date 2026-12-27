//! Links: a page's relative links rewritten to the pages they now point at, and a raw copy's
//! made absolute, because a copy is served from `raw/<profile>/`, where a relative link leads
//! nowhere.

use std::sync::LazyLock;

use regex::{Captures, Regex};

use super::paths::{Page, github, github_raw, is_opinion, relative, split_anchor};
use super::{HOUSE_OPINIONS, README, SITE_URL, Site};
use crate::house::{self, Profile};
use crate::repo::RepoPath;
use crate::roster::ROSTER;

// Where a file links a shared convention, and the copy of it the site serves. The website
// stages each convention to raw/none/conventions/, so an agent that can fetch only the site
// reads it there.
const CONVENTION_SOURCE: &str =
    "https://github.com/awesome-humans/website/blob/main/pages/conventions/";
const CONVENTION_COPY: &str = "https://awesome-humans.net/raw/none/conventions/";

// The anchor of the Citable table's heading, for a source with no notes section to link to.
const CITABLE_ANCHOR: &str = "citable-quotable-in-opinions-and-templates";

static HEADING_TRAILING_HASH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<text>#{1,6} .*[^\s\\#])(?<hashes>#+)$").expect("valid pattern")
});
static MARKDOWN_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\((?<target>[^)\s]+)\)").expect("valid pattern"));

/// Where a link to an anchor in the same file goes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SameFileAnchors {
    /// To the anchor on the page, which holds the whole file.
    OnPage,
    /// To the file on GitHub, because the page holds only part of it.
    ToGithub,
}

/// Which copy of an opinion a raw copy's links lead to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Copy {
    Cited,
    CitationFree,
}

/// Applies `rewrite` to each line outside a fenced code block, which keeps its links as written.
fn outside_fences(text: &str, mut rewrite: impl FnMut(&str) -> String) -> String {
    let mut fenced = false;
    text.split('\n')
        .map(|line| {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
            }
            if fenced {
                line.to_string()
            } else {
                rewrite(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_external(target: &str) -> bool {
    target.contains("://") || target.starts_with("mailto:")
}

impl Site<'_> {
    /// Rewrites every relative link in a Markdown file, read from its repository path, to
    /// point from its page on the site, and escapes a heading's trailing #, which GitHub keeps
    /// but Zensical reads as a closing sequence. A link that resolves nowhere is a finding.
    pub(super) fn rewrite(
        &self,
        source: &RepoPath,
        text: &str,
        anchors: SameFileAnchors,
        from: &Page,
        findings: &mut Vec<String>,
    ) -> String {
        outside_fences(text, |line| {
            let line = HEADING_TRAILING_HASH.replace(line, |heading: &Captures| {
                format!(
                    "{}{}",
                    &heading["text"],
                    heading["hashes"].replace('#', "\\#")
                )
            });
            MARKDOWN_LINK
                .replace_all(&line, |link: &Captures| {
                    let target = &link["target"];
                    let resolved =
                        self.target(source, from, target, anchors)
                            .unwrap_or_else(|finding| {
                                findings.push(finding);
                                target.to_string()
                            });
                    format!("]({resolved})")
                })
                .into_owned()
        })
    }

    /// Where a link in `source`, shown on the page `from`, points on the site, or the finding
    /// when it points nowhere.
    pub(super) fn target(
        &self,
        source: &RepoPath,
        from: &Page,
        target: &str,
        anchors: SameFileAnchors,
    ) -> Result<String, String> {
        if is_external(target) {
            return Ok(target.to_string());
        }

        let (path, anchor) = split_anchor(target);
        if path.is_empty() && anchors == SameFileAnchors::ToGithub {
            return Ok(github(source, false) + anchor);
        }

        let resolved = if path.is_empty() {
            source.clone()
        } else {
            source.resolve(path)
        };

        if resolved.as_str() == ROSTER
            && let Some(anchor) = anchor.strip_prefix('#').filter(|name| !name.is_empty())
        {
            return self.roster_target(source, from, target, anchor);
        }

        if path.is_empty() {
            return Ok(target.to_string());
        }

        if self.cut_from_overview(&resolved, anchor) {
            return Ok(github(&resolved, false) + anchor);
        }

        if let Some(page) = self.pages.get(&resolved) {
            return Ok(page.relative_from(from) + anchor);
        }

        if self.repo.exists(&resolved) {
            return Ok(github(&resolved, self.repo.is_dir(&resolved)) + anchor);
        }

        Err(format!(
            "{source}: link to {target} resolves to {resolved}, which doesn't exist"
        ))
    }

    /// A heading's anchor in the roster resolves to the page now holding it, preferring the
    /// linking page when two pages share one. A page's title links to the page itself.
    fn roster_target(
        &self,
        source: &RepoPath,
        from: &Page,
        target: &str,
        anchor: &str,
    ) -> Result<String, String> {
        let found =
            self.roster.anchors.get(anchor).ok_or_else(|| {
                format!("{source}: link to {target} names no heading in {ROSTER}")
            })?;

        let (page, is_title) = found
            .iter()
            .find(|(page, _)| page == from)
            .unwrap_or(&found[0]);
        let path = if page == from {
            String::new()
        } else {
            page.relative_from(from)
        };
        Ok(match (is_title, path.is_empty()) {
            (true, true) => "#".to_string(),
            (true, false) => path,
            (false, _) => format!("{path}#{anchor}"),
        })
    }

    /// A source ID links to its notes section in the roster, or to the Citable table when it
    /// has nothing to record and so no section, and a house profile links to the house
    /// opinions.
    pub(super) fn source_link(&self, path: &RepoPath, id: &str) -> Result<String, String> {
        let page = &self.pages[path];
        let from = path.parent();
        let link = if house::profile_of(id).is_some() {
            relative(from, HOUSE_OPINIONS)
        } else {
            let anchor = self
                .roster
                .notes_heading(id)
                .unwrap_or_else(|| CITABLE_ANCHOR.to_string());
            format!("{}#{anchor}", relative(from, ROSTER))
        };
        let target = self.target(path, page, &link, SameFileAnchors::OnPage)?;
        Ok(format!("[{id}]({target})"))
    }

    /// A raw copy's relative links made absolute: the file `raw_link` gives, or the GitHub tree
    /// for a directory with no page on the site. A link to a shared convention on GitHub
    /// becomes its copy on the site. In a citation-free copy, a link to an opinion goes to that
    /// opinion's citation-free copy.
    pub(super) fn absolute_links(
        &self,
        source: &RepoPath,
        text: &str,
        profile: Option<&Profile>,
        copy: Copy,
    ) -> String {
        outside_fences(text, |line| {
            MARKDOWN_LINK
                .replace_all(line, |link: &Captures| {
                    self.absolute(source, &link["target"], profile, copy)
                        .map_or_else(|| link[0].to_string(), |url| format!("]({url})"))
                })
                .into_owned()
        })
    }

    /// Whether a link is to a heading in README.md that the overview leaves out.
    fn cut_from_overview(&self, path: &RepoPath, anchor: &str) -> bool {
        path.as_str() == README
            && anchor
                .strip_prefix('#')
                .is_some_and(|name| !self.overview_anchors.contains(name))
    }

    /// The absolute address for one link in a raw copy, or `None` to keep it as written.
    fn absolute(
        &self,
        source: &RepoPath,
        target: &str,
        profile: Option<&Profile>,
        copy: Copy,
    ) -> Option<String> {
        let (path, anchor) = split_anchor(target);
        if let Some(convention) = path
            .strip_prefix(CONVENTION_SOURCE)
            .and_then(|file| file.strip_suffix(".md"))
            && !convention.contains('/')
        {
            return Some(format!("{CONVENTION_COPY}{convention}.md.txt{anchor}"));
        }
        if is_external(target) || target.starts_with('#') {
            return None;
        }

        // A link shown as an example, such as one to opinions/<file>.md, names no file, and
        // stays as written.
        let resolved = source.resolve(path);
        if !self.repo.exists(&resolved) {
            return None;
        }
        let url = if self.cut_from_overview(&resolved, anchor) {
            github(&resolved, false)
        } else if self.repo.is_dir(&resolved) && !self.pages.contains_key(&resolved) {
            github(&resolved, true)
        } else if copy == Copy::CitationFree && is_opinion(&resolved) {
            self.citation_free_link(&resolved, profile)
        } else {
            self.raw_link(&resolved, profile)
        };
        Some(url + anchor)
    }

    /// The profile a copy for `profile` takes, which is the default when none of the file's
    /// house opinions are that profile's.
    fn copy_profile<'p>(
        &self,
        path: &RepoPath,
        profile: Option<&'p Profile>,
    ) -> Option<&'p Profile> {
        profile.filter(|profile| {
            self.copied
                .get(path)
                .is_some_and(|found| found.contains(profile))
        })
    }

    /// The raw file an agent reads for a profile, or for the default with `None`. A file the
    /// site copies is this profile's copy, or the default copy, and a file without house
    /// opinions has only the default. A file with a page on the site and no copy, such as
    /// README.md or a research topic, is that page, so the agent stays on the site. Any other
    /// file is GitHub's raw copy.
    pub(super) fn raw_link(&self, path: &RepoPath, profile: Option<&Profile>) -> String {
        if self.copied.contains_key(path) {
            let page = Page::raw(path, self.copy_profile(path, profile));
            return format!("{SITE_URL}{page}");
        }
        self.pages
            .get(path)
            .map_or_else(|| github_raw(path), Page::url)
    }

    /// The citation-free copy of an opinion an agent reads for a profile, or for the default
    /// with `None`, chosen as `raw_link` chooses.
    pub(super) fn citation_free_link(&self, path: &RepoPath, profile: Option<&Profile>) -> String {
        let page = Page::citation_free(path, self.copy_profile(path, profile));
        format!("{SITE_URL}{page}")
    }
}
