//! Where things land: staged pages, raw copies, and the addresses on the site and GitHub that
//! a link can point at.

use std::fmt;
use std::sync::LazyLock;

use regex::Regex;

use super::{ECOSYSTEM, REPOSITORY, SITE_URL};
use crate::house::Profile;
use crate::repo::{self, RepoPath};

/// The default profile's directory under `raw/`, for the copies with no house opinions.
const NO_PROFILE: &str = "none";

static NOT_SLUG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^\p{L}\p{Nd}\p{Pc} -]").expect("valid pattern"));

/// A file staged under the output directory, such as `rust/opinions/rust.md`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Page(String);

impl Page {
    /// A page under this ecosystem's directory, from its path relative to `rust/`.
    pub fn new(relative: &str) -> Self {
        Self(format!("{ECOSYSTEM}/{relative}"))
    }

    /// The page's path relative to `rust/`, as `nav.json` gives it.
    pub fn in_ecosystem(&self) -> &str {
        self.0
            .strip_prefix(ECOSYSTEM)
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or(&self.0)
    }

    /// The directory the page is served from, which its relative links start at.
    pub fn directory(&self) -> &str {
        self.0.rsplit_once('/').map_or("", |(parent, _)| parent)
    }

    /// The path to this page from the directory another page is served from.
    pub fn relative_from(&self, other: &Self) -> String {
        relative(other.directory(), &self.0)
    }

    /// The address the site serves the page at: a directory per page, and the directory
    /// itself for an index.
    pub fn url(&self) -> String {
        match self.0.strip_suffix(".md") {
            None => format!("{SITE_URL}{}", self.0),
            Some(stem) => format!("{SITE_URL}{}/", stem.strip_suffix("/index").unwrap_or(stem)),
        }
    }

    /// Where a file's copy for a profile, or the default, lands under `raw/`. Zensical skips
    /// dotfiles, so a leading dot is dropped from each part of the path, as on a template's
    /// page. A Markdown file's copy ends in `.md.txt`.
    pub fn raw(path: &RepoPath, profile: Option<&Profile>) -> Self {
        let name = path.as_str().replace("/.", "/");
        let suffix = if path.has_extension("md") { ".txt" } else { "" };
        Self::new(&format!(
            "raw/{}/{name}{suffix}",
            profile_directory(profile)
        ))
    }

    /// Where an opinion's citation-free copy for a profile, or the default, lands: beside its
    /// cited copy, as `<name>.citation-free.md.txt`.
    pub fn citation_free(path: &RepoPath, profile: Option<&Profile>) -> Self {
        let stem = path.as_str().strip_suffix(".md").unwrap_or(path.as_str());
        Self::new(&format!(
            "raw/{}/{stem}.citation-free.md.txt",
            profile_directory(profile)
        ))
    }
}

impl fmt::Display for Page {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn profile_directory(profile: Option<&Profile>) -> &str {
    profile.map_or(NO_PROFILE, Profile::as_str)
}

/// Whether a repository path is an opinion, which alone has a citation-free copy.
pub fn is_opinion(path: &RepoPath) -> bool {
    path.is_in(repo::OPINIONS) && path.has_extension("md")
}

/// A template's page, relative to `templates/`. Zensical skips dotfiles, so `.editorconfig`'s
/// page drops the leading dot, as does `.cargo/`'s.
pub fn template_page(template: &RepoPath) -> String {
    let relative = template
        .as_str()
        .strip_prefix("templates/")
        .unwrap_or(template.as_str());
    format!("{}.md", relative.replace("/.", "/").trim_start_matches('.'))
}

pub fn skill_path(name: &str) -> RepoPath {
    RepoPath::new(&format!("{}/{name}/SKILL.md", repo::SKILLS))
}

pub fn github(path: &RepoPath, is_directory: bool) -> String {
    let kind = if is_directory { "tree" } else { "blob" };
    format!("https://github.com/{REPOSITORY}/{kind}/main/{path}")
}

/// GitHub's raw copy of a file.
pub fn github_raw(path: &RepoPath) -> String {
    format!("https://raw.githubusercontent.com/{REPOSITORY}/main/{path}")
}

/// GitHub's heading anchors, which the rest of the repository already links by: lower case,
/// punctuation dropped, spaces to hyphens.
pub fn slug(heading: &str) -> String {
    NOT_SLUG
        .replace_all(&heading.to_lowercase(), "")
        .replace(' ', "-")
}

/// The path to `to` from the directory `from`, both relative to the same root.
pub fn relative(from: &str, to: &str) -> String {
    let (from, to) = (RepoPath::new(from), RepoPath::new(to));
    let from: Vec<&str> = from
        .as_str()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let to: Vec<&str> = to
        .as_str()
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let parts: Vec<&str> = std::iter::repeat_n("..", from.len() - common)
        .chain(to[common..].iter().copied())
        .collect();
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

/// A link target's path and its anchor, which keeps the `#`.
pub fn split_anchor(target: &str) -> (&str, &str) {
    target
        .find('#')
        .map_or((target, ""), |hash| target.split_at(hash))
}

/// A Markdown code block's language for a template's file.
pub fn language(path: &RepoPath) -> &'static str {
    match path
        .file_name()
        .rsplit_once('.')
        .map_or("", |(_, extension)| extension)
    {
        "toml" => "toml",
        "rs" => "rust",
        "json" => "json",
        "editorconfig" => "ini",
        _ => "text",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_paths_climb_and_descend() {
        assert_eq!(
            relative("rust/opinions", "rust/house-opinions.md"),
            "../house-opinions.md"
        );
        assert_eq!(relative("rust", "rust/index.md"), "index.md");
        assert_eq!(relative("", "AWESOME-HUMANS.md"), "AWESOME-HUMANS.md");
        assert_eq!(
            RepoPath::new("skills/vet-source/SKILL.md").resolve("../../AWESOME-HUMANS.md"),
            RepoPath::new("AWESOME-HUMANS.md")
        );
    }

    #[test]
    fn slug_matches_github_anchors() {
        assert_eq!(
            slug("`matklad`: Citable, **Corroborate.**"),
            "matklad-citable-corroborate"
        );
        assert_eq!(
            slug("Citable: quotable in opinions and templates"),
            "citable-quotable-in-opinions-and-templates"
        );
    }

    #[test]
    fn a_page_is_served_from_its_own_directory() {
        assert_eq!(
            Page::new("index.md").url(),
            "https://awesome-humans.net/rust/"
        );
        assert_eq!(
            Page::new("research/unsafe.md").url(),
            "https://awesome-humans.net/rust/research/unsafe/"
        );
        assert_eq!(
            Page::new("assets/diagrams/pipeline.svg").url(),
            "https://awesome-humans.net/rust/assets/diagrams/pipeline.svg"
        );
    }

    #[test]
    fn a_raw_copy_drops_each_leading_dot() {
        assert_eq!(
            Page::raw(
                &RepoPath::new("templates/.github/PULL_REQUEST_TEMPLATE.md"),
                None
            )
            .to_string(),
            "rust/raw/none/templates/github/PULL_REQUEST_TEMPLATE.md.txt"
        );
        let profile = Profile::new("simon-mckenna").expect("valid profile");
        assert_eq!(
            Page::raw(
                &RepoPath::new("templates/.cargo/config.toml"),
                Some(&profile)
            )
            .to_string(),
            "rust/raw/simon-mckenna/templates/cargo/config.toml"
        );
    }
}
