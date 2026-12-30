//! The pages a reader sees, and the raw copies an agent reads.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;

use anyhow::Result;
use serde_yaml_ng::Value as Yaml;

use super::links::{Copy, SameFileAnchors};
use super::paths::{Page, github, is_opinion, language, skill_path, slug, template_page};
use super::{HEADING, HOUSE_OPINIONS, Output, README, ResearchTopic, ScopeBullet, Site, Skill};
use crate::house;
use crate::repo::{self, RepoPath};
use crate::{citations, frontmatter};

// Days after its last-reviewed date that an opinion counts as stale, from audit-freshness.
const OPINION_TOLERANCE: i32 = 180;

// The heading that README.md turns to the repository at, where the overview ends.
const OVERVIEW_END: &str = "\n## Repository layout";

/// The anchors of the headings in README.md that the overview keeps.
pub fn overview_anchors(readme: &str) -> BTreeSet<String> {
    let overview = readme.split(OVERVIEW_END).next().unwrap_or(readme);
    HEADING
        .captures_iter(overview)
        .filter_map(|heading| heading.name("text").map(|text| slug(text.as_str())))
        .collect()
}

/// Whether a page's metadata strip shows the freshness chip.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// An opinion's, which turns stale past the tolerance.
    Shown,
    /// A research topic's, which is evidence waiting on resolve-research rather than guidance
    /// to keep current.
    Hidden,
}

impl Site<'_> {
    /// The diagrams that the generated pages, and the website repository's own pages, show.
    pub(super) fn diagrams(&self, diagrams: &[RepoPath]) -> Result<Output> {
        let mut out = Output::default();
        for diagram in diagrams {
            out.write(self.pages[diagram].clone(), self.repo.read(diagram)?);
        }
        Ok(out)
    }

    /// The overview: README.md up to its layout section, which is about the repository rather
    /// than the opinions. It holds only part of README.md, so a link to one of README.md's own
    /// headings goes to GitHub.
    pub(super) fn overview(&self, readme: &str) -> Output {
        let mut out = Output::default();
        let Some(layout) = readme.find(OVERVIEW_END) else {
            out.findings.push(format!(
                "{README}: no '## Repository layout' section to end the overview at"
            ));
            return out;
        };

        let page = self.page(README);
        let overview = self.rewrite(
            &RepoPath::new(README),
            &format!("{}\n", &readme[..layout]),
            SameFileAnchors::ToGithub,
            page,
            &mut out.findings,
        );
        out.write(page.clone(), overview);
        out
    }

    pub(super) fn house_opinions(&self) -> Result<Output> {
        let path = RepoPath::new(HOUSE_OPINIONS);
        let mut out = Output::default();
        let page = &self.pages[&path];
        let staged = self.rewrite(
            &path,
            &self.repo.read(&path)?,
            SameFileAnchors::OnPage,
            page,
            &mut out.findings,
        );
        out.write(page.clone(), staged);
        Ok(out)
    }

    /// An opinion or research topic, with the design system's `OpinionMeta` strip under its
    /// title, from its frontmatter: a paragraph marked `{ .ah-meta }`, as the staging contract
    /// defines, then the lead, if any. An opinion's freshness chip turns stale past
    /// audit-freshness's 180-day tolerance, counted from the day the site is staged, which the
    /// weekly rebuild keeps current.
    pub(super) fn with_meta(
        &self,
        path: &RepoPath,
        freshness: Freshness,
        lead: &str,
    ) -> Result<Output> {
        let mut out = Output::default();
        let text = self.repo.read(path)?;
        let page = &self.pages[path];
        match self.meta_strip(path, &text, freshness, &mut out.findings) {
            Ok(strip) => {
                let staged = self.rewrite(
                    path,
                    &text,
                    SameFileAnchors::OnPage,
                    page,
                    &mut out.findings,
                );
                match under_title(&staged, &strip, lead) {
                    Some(content) => out.write(page.clone(), content),
                    None => out
                        .findings
                        .push(format!("{path}: no '# ' title to put the metadata under")),
                }
            }
            Err(finding) => out.findings.push(finding),
        }
        Ok(out)
    }

    /// The metadata strip for a file, or the finding that stops it. A source that can't be
    /// linked goes to `findings`, and the strip names it unlinked.
    fn meta_strip(
        &self,
        path: &RepoPath,
        text: &str,
        freshness: Freshness,
        findings: &mut Vec<String>,
    ) -> Result<String, String> {
        let meta = frontmatter::parse(text).map_err(|error| format!("{path}: {error}"))?;
        let reviewed = meta
            .get("last-reviewed")
            .and_then(frontmatter::scalar)
            .and_then(|text| text.parse::<jiff::civil::Date>().ok())
            .ok_or_else(|| format!("{path}: last-reviewed isn't a YYYY-MM-DD date"))?;

        let age = reviewed.until(self.today).map_or(0, |span| span.get_days());
        let chip = match freshness {
            Freshness::Shown => {
                let state = if age > OPINION_TOLERANCE {
                    "stale"
                } else {
                    "fresh"
                };
                format!(" <span class=\"ah-chip ah-chip--{state} ah-chip--dot\">{state}</span>")
            }
            Freshness::Hidden => String::new(),
        };

        let targets = values(meta.get("targets"))
            .iter()
            .map(|target| format!("`{target}`"))
            .collect::<Vec<_>>()
            .join(" ");
        let sources = values(meta.get("sources"))
            .iter()
            .map(|id| {
                let link = self.source_link(path, id).unwrap_or_else(|finding| {
                    findings.push(finding);
                    id.clone()
                });
                format!("{link}{{ .ah-chip{} }}", house_attribute(id))
            })
            .collect::<Vec<_>>()
            .join(" ");
        Ok(format!(
            "{}{}{}\n{{ .ah-meta }}",
            meta_item("Targets", &targets),
            meta_item("Last reviewed", &format!("{reviewed}{chip}")),
            meta_item("Sources", &sources)
        ))
    }

    /// An index of the opinions, in the order and with the summaries of the Scope list.
    pub(super) fn opinion_index(&self, scope: &[ScopeBullet]) -> Output {
        let mut index = String::from(
            "# Opinions\n\nOne topic per page. Each opinion states its recommendation first, then the rationale, then its sources, and targets the latest stable release.\n\n",
        );
        for bullet in scope {
            let _ = writeln!(
                index,
                "- **[{}]({}):**{}",
                bullet.title,
                bullet.path.file_name(),
                bullet.summary
            );
        }
        let mut out = Output::default();
        out.write(self.page(repo::OPINIONS).clone(), index);
        out
    }

    /// A page per template file, and an index of them, grouped by directory.
    pub(super) fn templates(&self, templates: &[RepoPath]) -> Result<Output> {
        let mut out = Output::default();
        let mut index = String::from(
            "# Templates\n\nCopy-paste-ready files that encode the opinions. Copy one, remove its header, and trim it, rather than writing your own from scratch. Each opens with a comment header giving its targets, review date and sources.\n",
        );

        // Sorted ignoring case, a directory's files can sit apart, as templates/projects/ sorts
        // between Cargo.toml and rust-toolchain.toml, so each directory is listed once, in the
        // order it first appears.
        let mut groups: Vec<(&str, Vec<&RepoPath>)> = Vec::new();
        for template in templates {
            match groups
                .iter_mut()
                .find(|(directory, _)| *directory == template.parent())
            {
                Some((_, members)) => members.push(template),
                None => groups.push((template.parent(), vec![template])),
            }
        }

        for (directory, members) in groups {
            let _ = writeln!(index, "\n## `{directory}/`\n");
            for template in members {
                let _ = writeln!(
                    index,
                    "- [`{}`]({})",
                    template.file_name(),
                    template_page(template)
                );
                out.write(self.pages[template].clone(), self.template(template)?);
            }
        }

        out.write(self.page(repo::TEMPLATES).clone(), index);
        Ok(out)
    }

    /// A template's page: its default copy, and each profile's copy in a house block below it.
    fn template(&self, template: &RepoPath) -> Result<String> {
        let text = self.repo.read(template)?;
        let fence = "`".repeat((longest_backtick_run(&text) + 1).max(3));
        let language = language(template);
        let mut variants = String::new();
        for profile in &self.copied[template] {
            let _ = writeln!(
                variants,
                "\n/// house | {profile}\n\n**House:** With this house profile, the file reads:\n\n{fence}{language}\n{}\n{fence}\n\n///",
                house::for_profile(template.as_str(), &text, Some(profile)).trim_end_matches('\n')
            );
        }

        let page = &self.pages[template];
        let raw = Page::raw(template, None).relative_from(page);
        let content = house::for_profile(template.as_str(), &text, None);
        Ok(format!(
            "# `{}`\n\n[View on GitHub]({}) · [Raw]({raw})\n\n{fence}{language}\n{}\n{fence}\n{variants}",
            template.file_name(),
            github(template, false),
            content.trim_end_matches('\n')
        ))
    }

    /// A page per research topic, with the same strip as an opinion but no freshness chip,
    /// and an index of them. llms.txt leaves them out, so agents follow only the opinions.
    pub(super) fn research(&self, research: &[ResearchTopic]) -> Result<Output> {
        let mut out = Output::default();
        let lead = "**Unresolved research.** This topic is evidence that `stage-research` gathered, waiting on `resolve-research`. It isn't an opinion, and it can cite unvetted material. Follow the [opinions](../opinions/index.md) instead.";
        for topic in research {
            out.extend(self.with_meta(&topic.path, Freshness::Hidden, lead)?);
        }

        let mut index = String::from(
            "# Research\n\nTopics under research: the evidence `stage-research` gathered, before `resolve-research` decides what becomes an opinion. Resolving a topic deletes it, so every topic here is still open. None of it is guidance yet.\n\n",
        );
        for topic in research {
            let _ = writeln!(index, "- [{}]({})", topic.title, topic.path.file_name());
        }
        out.write(self.page(repo::RESEARCH).clone(), index);
        Ok(out)
    }

    /// A page per skill, its SKILL.md without the frontmatter, and an index of them in the
    /// order of README.md's table, which validate-readme-index holds to the skills directory.
    pub(super) fn skills(&self, skills: &[Skill]) -> Result<Output> {
        let mut out = Output::default();
        let mut index = format!(
            "# Skills\n\nAgent skills that apply the opinions in a project, check a project against them, and keep them current. They follow the [Agent Skills specification](https://agentskills.io/specification), so any compliant agent can run them. To use `follow-opinions`, `research-topic`, or `review-project` in your own project, install them, as [Usage](../index.md#usage) shows. To run one of the others, clone the repository and ask your agent for the skill by name. If your agent only discovers skills in a directory of its own, see [AGENTS.md: Skills]({}#skills).\n\n`follow-opinions` applies the opinions while your agent writes code in your own project, `review-project` checks that project, and `research-topic` answers a Rust question from the opinions and their sources. The others maintain this repository.\n\n| Skill | Purpose |\n| --- | --- |\n",
            github(&RepoPath::new("AGENTS.md"), false)
        );

        for skill in skills {
            let path = skill_path(&skill.name);
            if !self.repo.is_file(&path) {
                out.findings.push(format!(
                    "{README}: the skills table lists {}, but {path} doesn't exist",
                    skill.name
                ));
                continue;
            }

            let _ = writeln!(
                index,
                "| [`{0}`]({0}.md) | {1} |",
                skill.name, skill.purpose
            );
            out.extend(self.skill(&path)?);
        }

        out.write(self.page(repo::SKILLS).clone(), index);
        Ok(out)
    }

    fn skill(&self, path: &RepoPath) -> Result<Output> {
        let mut out = Output::default();
        let text = self.repo.read(path)?;
        let Some(body) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .map(|(_, body)| body)
        else {
            out.findings
                .push(format!("{path}: no frontmatter block to strip"));
            return Ok(out);
        };

        let page = &self.pages[path];
        let body = self.rewrite(
            path,
            body.trim_start_matches('\n'),
            SameFileAnchors::OnPage,
            page,
            &mut out.findings,
        );
        let title_end = body.find('\n').unwrap_or(body.len());
        out.write(
            page.clone(),
            format!(
                "{}\n\n[View on GitHub]({}) · [Raw]({}){}",
                &body[..title_end],
                github(path, false),
                Page::raw(path, None).relative_from(page),
                &body[title_end..]
            ),
        );
        Ok(out)
    }

    /// Copies of each opinion, template, and skill, the roster, HOUSE-OPINIONS.md, and the
    /// agent instructions, for agents that can fetch the site but not GitHub. An opinion or
    /// template gets one with every house block or region removed, under raw/none/, and one
    /// per profile it holds, with only that profile's. Any other file gets the one copy,
    /// unchanged. A Markdown file's copy ends in .md.txt, because the site renders every
    /// .md file as a page, and its relative links point at the other copies. Each copy of
    /// an opinion has a citation-free copy beside it, which llms.txt links for applying
    /// the rules, and whose links to other opinions go to their citation-free copies.
    pub(super) fn raw_copies(&self) -> Result<Output> {
        let mut out = Output::default();
        let mut taken: HashMap<Page, &RepoPath> = HashMap::new();
        for (path, found) in &self.copied {
            let text = self.repo.read(path)?;
            for profile in std::iter::once(None).chain(found.iter().map(Some)) {
                // Two names that differ only by a leading dot share a copy, and the second
                // would replace the first without a word.
                let page = Page::raw(path, profile);
                if let Some(other) = taken.insert(page.clone(), path) {
                    out.findings.push(format!(
                        "{path}: its raw copy lands on {page}, as the copy of {other} does; rename one of them"
                    ));
                    continue;
                }

                let copy = if self.verbatim.contains(path) {
                    text.clone()
                } else {
                    house::for_profile(path.as_str(), &text, profile)
                };
                // An opinion also gets a citation-free copy beside each one, for an agent that
                // applies the rules rather than checks them.
                if is_opinion(path) {
                    let free = citations::strip(&copy);
                    let free = self.absolute_links(path, &free, profile, Copy::CitationFree);
                    out.write(Page::citation_free(path, profile), free);
                }
                let copy = if path.has_extension("md") {
                    self.absolute_links(path, &copy, profile, Copy::Cited)
                } else {
                    copy
                };
                out.write(page, copy);
            }
        }
        Ok(out)
    }
}

/// The staged page with the strip and the lead under its `# ` title, or `None` without one.
fn under_title(staged: &str, strip: &str, lead: &str) -> Option<String> {
    let title = staged.find("\n# ")?;
    let title_end = staged[title + 1..]
        .find('\n')
        .map_or(staged.len(), |offset| title + 1 + offset);
    let lead = if lead.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", lead.trim_end_matches('\n'))
    };
    Some(format!(
        "{}\n\n{strip}{lead}{}",
        &staged[..title_end],
        &staged[title_end..]
    ))
}

// One labelled group in an opinion's metadata strip. Markdown inside the span still renders.
fn meta_item(label: &str, values: &str) -> String {
    format!("<span class=\"ah-meta__item\"><span class=\"ah-label\">{label}</span> {values}</span>")
}

// A house profile's chip names the profile, so the site shows it only with its blocks.
fn house_attribute(id: &str) -> String {
    house::profile_of(id).map_or_else(String::new, |profile| format!(" data-house=\"{profile}\""))
}

// A metadata value as its items: a list's entries, or a single scalar.
fn values(value: Option<&Yaml>) -> Vec<String> {
    match value {
        Some(Yaml::Sequence(items)) => items.iter().filter_map(frontmatter::scalar).collect(),
        Some(value) => frontmatter::scalar(value).into_iter().collect(),
        None => Vec::new(),
    }
}

fn longest_backtick_run(text: &str) -> usize {
    text.split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or(0)
}
