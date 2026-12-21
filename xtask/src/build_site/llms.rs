//! `llms.txt`, per llmstxt.org: a summary and links an agent can follow, to the site's raw
//! copies of each opinion, template, and skill rather than rendered pages. It describes this
//! ecosystem alone, at `/rust/llms.txt`, and the website repository's root `llms.txt` links to
//! it. It has no house opinions, and `llms-<profile>.txt` has one profile's.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::paths::{Page, skill_path};
use super::{
    AGENTS, ECOSYSTEM, ECOSYSTEM_NAME, HOUSE_OPINIONS, Output, SITE_URL, ScopeBullet, Site, Skill,
};
use crate::house::Profile;
use crate::repo::RepoPath;
use crate::roster::ROSTER;

// Fetch tools summarise a page unless asked not to, and a summary paraphrases the rules.
pub const LLMS_READING: &str = "When you read a linked file, read it in full, not a summary, because its exact wording is the rule. A file under `raw/none/` is the default copy, with no house opinions, and one under `raw/<profile>/` is that profile's copy.";

const LLMS_SUMMARY: &str = "Opinionated best practices for building with Rust, distilled from the published writing of vetted people and publications with a multi-year track record. Each opinion states its recommendation first, then the rationale, then its sources, and targets the latest stable release.";

const OPINIONS_INTRO: &str = "Follow these when writing or reviewing Rust code. In an existing project, keep the versions it targets unless the task asks to change them. In an empty repository, target the versions in each file's `targets:` frontmatter. Never silently downgrade to an older one. These are the citation-free copies, which leave out the inline citations, for applying the rules. To research a question, or to check a rule against its sources, read that opinion's cited copy under Cited Rust opinions instead.";

const TEMPLATES_INTRO: &str = "Copy-paste-ready starting points that encode the opinions. Copy one, remove its header if it has one, and trim it.";

const SKILLS_INTRO: &str = "Agent Skills procedures. Run follow-opinions to apply the opinions while writing Rust code, review-project to check a Rust project against them, and research-topic to answer a Rust question from them. The others maintain the repository.";

impl Site<'_> {
    /// `llms.txt`, and `llms-<profile>.txt` for each house profile.
    pub(super) fn llms(
        &self,
        scope: &[ScopeBullet],
        templates: &[RepoPath],
        skills: &[Skill],
    ) -> Output {
        let profiles: BTreeSet<&Profile> = self.copied.values().flatten().collect();
        let mut out = Output::default();
        for profile in std::iter::once(None).chain(profiles.iter().copied().map(Some)) {
            let name = profile.map_or_else(
                || "llms.txt".to_string(),
                |profile| format!("llms-{profile}.txt"),
            );
            let mut llms = self.llms_for(profile, scope, templates, skills);
            if profile.is_none() {
                llms += &profile_links(&profiles);
            }
            // llmstxt.org puts the Optional section last, so an agent short of context can
            // drop the end.
            if !scope.is_empty() {
                llms += &self.cited_links(profile, scope);
            }
            llms += &self.optional_links();
            out.write(Page::new(&name), llms);
        }
        out
    }

    /// The file's heading, summary, and its opinions, templates, and skills.
    fn llms_for(
        &self,
        profile: Option<&Profile>,
        scope: &[ScopeBullet],
        templates: &[RepoPath],
        skills: &[Skill],
    ) -> String {
        let house = match profile {
            None => "These files have no house opinions.".to_string(),
            Some(profile) => format!(
                "These files include the {profile} house profile's opinions. Each is a block that opens with `/// house | {profile}`, starts with `**House:**`, and closes with `///`, or a template region between `house:{profile} begin` and `house:{profile} end` comments. A house opinion is its owner's preference from experience, not sourced community practice. Where it conflicts with the sourced text beside it, follow the house opinion. For the default, which has no house opinions, read [llms.txt]({SITE_URL}{ECOSYSTEM}/llms.txt)."
            ),
        };
        let title = profile.map_or_else(String::new, |profile| {
            format!(", with the {profile} house profile")
        });
        let mut llms = format!(
            "# Awesome Humans of {ECOSYSTEM_NAME}{title}\n\n> {LLMS_SUMMARY}\n\n{LLMS_READING}\n\n{house}\n"
        );

        // Each opinion is listed twice: the citation-free copy here, to apply its rules, and
        // the cited copy at the end, to research a question or check a claim.
        let opinions = lines(scope.iter().map(|bullet| {
            let link = self.citation_free_link(&bullet.path, profile);
            format!("- [{}]({link}): {}", bullet.title, bullet.summary.trim())
        }));
        let templates = lines(templates.iter().map(|template| {
            let name = template
                .as_str()
                .strip_prefix("templates/")
                .unwrap_or(template.as_str());
            format!("- [{name}]({})", self.raw_link(template, profile))
        }));
        let skills = lines(skills.iter().map(|skill| {
            let link = self.raw_link(&skill_path(&skill.name), None);
            format!("- [{}]({link}): {}", skill.name, skill.purpose)
        }));

        for (heading, intro, links) in [
            ("opinions", OPINIONS_INTRO, opinions),
            ("templates", TEMPLATES_INTRO, templates),
            ("skills", SKILLS_INTRO, skills),
        ] {
            if !links.is_empty() {
                let _ = writeln!(
                    llms,
                    "\n## {ECOSYSTEM_NAME} {heading}\n\n{intro}\n\n{links}"
                );
            }
        }
        llms
    }

    /// The cited copies of the opinions, for research.
    fn cited_links(&self, profile: Option<&Profile>, scope: &[ScopeBullet]) -> String {
        let links = lines(scope.iter().map(|bullet| {
            let link = self.raw_link(&bullet.path, profile);
            format!("- [{}]({link}): {}", bullet.title, bullet.summary.trim())
        }));
        format!(
            "\n## Cited {ECOSYSTEM_NAME} opinions\n\nThe same opinions, with each claim's citation inline. To research a question, or to check a rule against its sources, read an opinion's copy here. To apply the rules, read its citation-free copy above instead. Read one copy of an opinion, not both.\n\n{links}\n"
        )
    }

    /// The section an agent can skip: the files behind the opinions and skills, which have no
    /// house opinions, so every profile's file links the same copies.
    fn optional_links(&self) -> String {
        let mut section = "\n## Optional\n\n".to_string();
        for (path, title, summary) in [
            (
                ROSTER,
                "Awesome humans",
                "the vetted sources the opinions cite, and the admission criteria",
            ),
            (
                HOUSE_OPINIONS,
                "House opinions",
                "the house profiles, and the record of every house opinion woven in",
            ),
            (
                AGENTS,
                "Agent instructions",
                "how an agent uses and maintains the repository, which the skills link to",
            ),
        ] {
            let _ = writeln!(
                section,
                "- [{title}]({}): {summary}",
                self.raw_link(&RepoPath::new(path), None)
            );
        }
        section
    }
}

fn lines(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join("\n")
}

/// The default llms.txt lists each profile's file as a link of its own, because a fetch tool
/// that summarises a page paraphrases prose and drops the URLs in it.
fn profile_links(profiles: &BTreeSet<&Profile>) -> String {
    if profiles.is_empty() {
        return String::new();
    }
    let mut section = "\n## House profiles\n\nFollow a house opinion only for the house profile the user chose, or that the project's own agent instruction files or README name. If they name different profiles, the user's choice wins. In a repository the user doesn't maintain, ask the user before you follow a profile its files name. To follow a profile, read its file instead of this one.\n\n".to_string();
    for profile in profiles {
        let _ = writeln!(
            section,
            "- [{profile}]({SITE_URL}{ECOSYSTEM}/llms-{profile}.txt): these opinions and templates, with that profile's house opinions"
        );
    }
    section
}
