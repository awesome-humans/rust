//! Reads the repository the checks run against. Every path a check reports is a [`RepoPath`]:
//! relative to the repository root, with forward slashes, so a finding reads the same on any
//! platform.
//!
//! The root is recognised by `AGENTS.md` and `xtask/`. Every directory the checks read has to
//! exist, apart from `research/`: `resolve-research` deletes each topic it finishes, and git
//! keeps no empty directory, so an absent `research/` means no open topics.

use std::borrow::Borrow;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use walkdir::WalkDir;

pub const OPINIONS: &str = "opinions";
pub const RESEARCH: &str = "research";
pub const TEMPLATES: &str = "templates";
pub const SKILLS: &str = "skills";

/// Build output that `just verify` leaves under `templates/`, gitignored and never a resource.
const BUILD_OUTPUT: &[&str] = &["target"];

/// A path relative to the repository root, with forward slashes and no `.` or `..` parts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RepoPath(String);

impl RepoPath {
    /// The path, with `.` and `..` resolved and any trailing slash dropped.
    pub fn new(path: &str) -> Self {
        let mut parts: Vec<&str> = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." if parts.last().is_some_and(|last| *last != "..") => {
                    parts.pop();
                }
                _ => parts.push(part),
            }
        }
        Self(parts.join("/"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The directory holding the path, or `""` at the root.
    pub fn parent(&self) -> &str {
        self.0.rsplit_once('/').map_or("", |(parent, _)| parent)
    }

    pub fn file_name(&self) -> &str {
        self.0.rsplit_once('/').map_or(&self.0, |(_, name)| name)
    }

    /// Whether the path has the extension, in any case.
    pub fn has_extension(&self, extension: &str) -> bool {
        has_extension(&self.0, extension)
    }

    /// Whether the path is a file directly in `directory`.
    pub fn is_in(&self, directory: &str) -> bool {
        self.parent() == directory
    }

    /// A link target, written relative to this file, as a path from the root.
    pub fn resolve(&self, target: &str) -> Self {
        match self.parent() {
            "" => Self::new(target),
            parent => Self::new(&format!("{parent}/{target}")),
        }
    }
}

impl fmt::Display for RepoPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl AsRef<str> for RepoPath {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for RepoPath {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl From<&str> for RepoPath {
    fn from(path: &str) -> Self {
        Self::new(path)
    }
}

/// Whether a path has the extension, in any case.
pub fn has_extension(path: &str, extension: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}

pub struct Repo {
    root: PathBuf,
}

impl Repo {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Whether `root` is this repository's root, which holds `AGENTS.md` and the `xtask` crate.
    pub fn is_root(root: &Path) -> bool {
        root.join("AGENTS.md").is_file() && root.join("xtask/Cargo.toml").is_file()
    }

    pub fn path(&self, relative: impl AsRef<str>) -> PathBuf {
        self.root.join(relative.as_ref())
    }

    pub fn is_dir(&self, relative: impl AsRef<str>) -> bool {
        self.path(relative).is_dir()
    }

    pub fn is_file(&self, relative: impl AsRef<str>) -> bool {
        self.path(relative).is_file()
    }

    pub fn exists(&self, relative: impl AsRef<str>) -> bool {
        self.path(relative).exists()
    }

    /// A text file with its line endings normalised to LF, as every check reads it.
    pub fn read(&self, relative: impl AsRef<str>) -> Result<String> {
        let relative = relative.as_ref();
        let text = fs::read_to_string(self.path(relative))
            .with_context(|| format!("can't read {relative}"))?;
        Ok(text.replace("\r\n", "\n"))
    }

    /// The names of the entries directly in `directory` that pass `keep`, sorted.
    fn names_in(&self, directory: &str, keep: impl Fn(&Path) -> bool) -> Result<Vec<String>> {
        let entries = fs::read_dir(self.path(directory))
            .with_context(|| format!("can't list {directory}/"))?;
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.with_context(|| format!("can't list {directory}/"))?;
            if let Ok(name) = entry.file_name().into_string()
                && keep(&entry.path())
            {
                names.push(name);
            }
        }
        names.sort();
        Ok(names)
    }

    /// The files directly in `directory` with the extension, sorted.
    pub fn files_in(&self, directory: &str, extension: &str) -> Result<Vec<RepoPath>> {
        let names = self.names_in(directory, |path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|found| found.eq_ignore_ascii_case(extension))
        })?;
        Ok(names
            .into_iter()
            .map(|name| RepoPath::new(&format!("{directory}/{name}")))
            .collect())
    }

    /// The `.md` files directly in `directory`, sorted.
    pub fn markdown_in(&self, directory: &str) -> Result<Vec<RepoPath>> {
        self.files_in(directory, "md")
    }

    /// The opinion files, as `opinions/<name>.md`, sorted.
    pub fn opinions(&self) -> Result<Vec<RepoPath>> {
        self.markdown_in(OPINIONS)
    }

    /// The open research topics, sorted, or none when `research/` is absent.
    pub fn research(&self) -> Result<Vec<RepoPath>> {
        if self.exists(RESEARCH) {
            self.markdown_in(RESEARCH)
        } else {
            Ok(Vec::new())
        }
    }

    /// The names of the directories under `skills/`, sorted.
    pub fn skills(&self) -> Result<Vec<String>> {
        self.names_in(SKILLS, Path::is_dir)
    }

    /// Every file under `templates/`, build output aside, in ordinal order.
    pub fn template_files(&self) -> Result<Vec<RepoPath>> {
        let base = self.path(TEMPLATES);
        let mut paths = Vec::new();
        let walk = WalkDir::new(&base).into_iter().filter_entry(|entry| {
            entry.depth() == 0
                || !(entry.file_type().is_dir()
                    && BUILD_OUTPUT.iter().any(|name| entry.file_name() == *name))
        });
        for entry in walk {
            let entry = entry.with_context(|| format!("can't list {TEMPLATES}/"))?;
            if !entry.file_type().is_file() {
                continue;
            }
            let relative = entry
                .path()
                .strip_prefix(&base)
                .expect("walkdir yields paths under its root");
            let parts: Option<Vec<&str>> = relative
                .components()
                .map(|part| part.as_os_str().to_str())
                .collect();
            if let Some(parts) = parts {
                paths.push(RepoPath::new(&format!("{TEMPLATES}/{}", parts.join("/"))));
            }
        }
        paths.sort();
        Ok(paths)
    }

    /// The `templates/` files that have a comment header: every one but JSON, which has no
    /// comment syntax (agents/metadata.md).
    pub fn header_templates(&self) -> Result<Vec<RepoPath>> {
        let mut templates = self.template_files()?;
        templates.retain(|path| !path.has_extension("json"));
        Ok(templates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    #[test]
    fn a_path_resolves_dots_and_trailing_slashes() {
        assert_eq!(
            RepoPath::new("./opinions/../skills/x/").as_str(),
            "skills/x"
        );
        assert_eq!(RepoPath::new("../a").as_str(), "../a");
        assert_eq!(
            RepoPath::new("opinions/rust.md").resolve("../AGENTS.md"),
            RepoPath::new("AGENTS.md")
        );
        assert_eq!(
            RepoPath::new("README.md").resolve("opinions/"),
            "opinions".into()
        );
    }

    #[test]
    fn a_missing_directory_is_an_error_but_research_may_be_absent() {
        let fixture = Fixture::new().file("AGENTS.md", "");
        let repo = fixture.repo();
        assert!(repo.opinions().is_err());
        assert!(repo.skills().is_err());
        assert!(repo.template_files().is_err());
        assert_eq!(repo.research().expect("absent research"), Vec::new());
    }
}
