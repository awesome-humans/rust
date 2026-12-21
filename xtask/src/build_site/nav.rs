//! The navigation. This ecosystem's section goes to `nav.json`, with its paths relative to
//! `rust/`, and the website repository places it.

use serde_json::{Map, Value, json};

use super::paths::{Page, skill_path};
use super::roster::{RosterPage, SCHEMA_BASE, to_json};
use super::{
    ECOSYSTEM_NAME, HOUSE_OPINIONS, Output, README, ResearchTopic, ScopeBullet, Site, Skill,
};
use crate::repo::{self, RepoPath};
use crate::roster::ROSTER;

impl Site<'_> {
    pub(super) fn nav(
        &self,
        scope: &[ScopeBullet],
        opinions: &[RepoPath],
        templates: &[RepoPath],
        research: &[ResearchTopic],
        skills: &[Skill],
    ) -> Output {
        let mut out = Output::default();
        let mut opinion_entries = Vec::new();
        for bullet in scope {
            match self.pages.get(&bullet.path) {
                Some(page) => opinion_entries.push(entry(&bullet.title, page)),
                None => out.findings.push(format!(
                    "{README}: Scope links {}, which isn't an opinion; run just validate-readme-index",
                    bullet.path
                )),
            }
        }
        if opinion_entries.len() != opinions.len() {
            out.findings.push(format!(
                "{README}: Scope lists {} opinions but opinions/ holds {}; run just validate-readme-index",
                opinion_entries.len(),
                opinions.len()
            ));
        }

        let roster = section(
            "Awesome humans",
            vec![
                entry("Overview", self.page(ROSTER)),
                entry("Citable", &RosterPage::Citable.page()),
                entry("Watch list", &RosterPage::WatchList.page()),
                entry("Decision log", &RosterPage::DecisionLog.page()),
            ],
        );
        let opinions = self.section_with_overview("Opinions", repo::OPINIONS, opinion_entries);
        let templates = self.section_with_overview(
            "Templates",
            repo::TEMPLATES,
            templates
                .iter()
                .map(|template| entry(template.file_name(), &self.pages[template]))
                .collect(),
        );
        // With no open topics, research has no page and no section.
        let research = (!research.is_empty()).then(|| {
            self.section_with_overview(
                "Research",
                repo::RESEARCH,
                research
                    .iter()
                    .map(|topic| entry(&nav_title(&topic.title), &self.pages[&topic.path]))
                    .collect(),
            )
        });
        let skills = self.section_with_overview(
            "Skills",
            repo::SKILLS,
            skills
                .iter()
                .filter_map(|skill| {
                    self.pages
                        .get(&skill_path(&skill.name))
                        .map(|page| entry(&skill.name, page))
                })
                .collect(),
        );

        let nav: Vec<Value> = [
            entry("Overview", self.page(README)),
            roster,
            opinions,
            templates,
        ]
        .into_iter()
        .chain(research)
        .chain([skills, entry("House opinions", self.page(HOUSE_OPINIONS))])
        .collect();
        let document = json!({
            "$schema": format!("{SCHEMA_BASE}/nav.schema.json"),
            "version": 1,
            "nav": nav,
        });
        out.write(Page::new("nav.json"), to_json(&document));
        out
    }

    /// A section that opens with the overview page of `path`, then lists `items`.
    fn section_with_overview(&self, title: &str, path: &str, items: Vec<Value>) -> Value {
        let overview = entry("Overview", self.page(path));
        section(title, std::iter::once(overview).chain(items).collect())
    }
}

/// A navigation entry, with its page relative to `rust/`.
fn entry(title: &str, page: &Page) -> Value {
    let mut item = Map::new();
    item.insert(title.into(), page.in_ecosystem().into());
    Value::Object(item)
}

fn section(title: &str, items: Vec<Value>) -> Value {
    let mut item = Map::new();
    item.insert(title.into(), Value::Array(items));
    Value::Object(item)
}

/// A research topic's sidebar label: its title up to any ": ", which names the topic, without
/// the ecosystem the section already sets, such as "in Rust code", or the backticks a label
/// can't render.
fn nav_title(title: &str) -> String {
    let mut topic = title.split(": ").next().unwrap_or(title);
    for context in [
        format!(" in {ECOSYSTEM_NAME}"),
        format!(" for {ECOSYSTEM_NAME}"),
    ] {
        topic = topic.split(context.as_str()).next().unwrap_or(topic);
    }
    topic.replace('`', "")
}

#[cfg(test)]
mod tests {
    use super::nav_title;

    #[test]
    fn a_research_label_names_the_topic() {
        assert_eq!(nav_title("Unsafe: soundness and Miri"), "Unsafe");
        assert_eq!(nav_title("`unsafe` code in Rust"), "unsafe code");
        assert_eq!(
            nav_title("`std::sync::Mutex` in Rust: lock poisoning"),
            "std::sync::Mutex"
        );
    }
}
