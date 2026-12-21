//! This repository's own CI checks, and the staging of its awesome-humans.net pages, as one
//! binary with a subcommand each (agents/checks.md: Scripts). Run them from the repository root
//! through `just`, or as `cargo xtask <name>`.
//!
//! Exit codes: 0 clean, 1 findings printed or a failure to read or write a file, 2 not run
//! from the repository root or given arguments it doesn't recognise. A failure to read or write
//! is reported as an error with its cause, as `main` returns it.

mod build_site;
mod build_templates;
mod citations;
mod comment_header;
mod export_diagrams;
mod frontmatter;
mod house;
mod repo;
mod roster;
mod validate_metadata;
mod validate_readme_index;
mod validate_sources;
mod validate_template_order;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context as _, Result};
use clap::{Parser, Subcommand};

use crate::repo::Repo;

#[derive(Parser)]
#[command(about, disable_version_flag = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check the metadata on every opinion, research topic, and template
    ValidateMetadata,
    /// Check the roster, and every source that opinions and templates cite against it
    ValidateSources,
    /// Check that README.md indexes every opinion and skill, in order
    ValidateReadmeIndex,
    /// Check that each template's dependency and lint keys are sorted within their group
    ValidateTemplateOrder,
    /// Draw the SVG diagrams in assets/diagrams/
    ExportDiagrams,
    /// Stage the /rust/ pages of awesome-humans.net in <dir>/rust/
    BuildSite {
        /// The staging directory, as the awesome-humans/website staging contract defines
        #[arg(long, value_name = "dir")]
        out: PathBuf,
    },
    /// Build, test, lint, and format-check the templates, as each profile's copy in <dir>/
    BuildTemplates {
        /// Where the copies go, one directory per profile
        #[arg(long, value_name = "dir")]
        out: PathBuf,
    },
}

/// What a check found: the failure heading and its findings, or the summary when it's clean.
/// A finding is the check's output, so it's a line of text, not an error.
pub struct Report {
    pub failure: &'static str,
    pub errors: Vec<String>,
    pub summary: String,
}

impl Report {
    fn print(&self) -> ExitCode {
        if self.errors.is_empty() {
            println!("{}", self.summary);
            ExitCode::SUCCESS
        } else {
            println!("{}", self.failure);
            for error in &self.errors {
                println!("  - {error}");
            }
            ExitCode::FAILURE
        }
    }
}

fn main() -> Result<ExitCode> {
    let cli = Cli::parse();

    if !Repo::is_root(Path::new(".")) {
        eprintln!(
            "No AGENTS.md and xtask/ here. Run this from the repository root, as `just` does."
        );
        return Ok(ExitCode::from(2));
    }

    let repo = Repo::new(".");
    Ok(match cli.command {
        Command::ValidateMetadata => validate_metadata::run(&repo)?.print(),
        Command::ValidateSources => validate_sources::run(&repo)?.print(),
        Command::ValidateReadmeIndex => validate_readme_index::run(&repo)?.print(),
        Command::ValidateTemplateOrder => validate_template_order::run(&repo)?.print(),
        Command::BuildTemplates { out } => build_templates::run(&repo, &out)?.print(),
        Command::ExportDiagrams => {
            export_diagrams::run(&repo)
                .with_context(|| format!("can't write {}/", export_diagrams::OUTPUT))?;
            println!("Exported to {}/", export_diagrams::OUTPUT);
            ExitCode::SUCCESS
        }
        Command::BuildSite { out } => {
            let findings = build_site::run(&repo, &out)?;
            if findings.is_empty() {
                println!("Staged to {}/", out.join(build_site::ECOSYSTEM).display());
                ExitCode::SUCCESS
            } else {
                for finding in findings {
                    eprintln!("{finding}");
                }
                ExitCode::FAILURE
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use crate::repo::Repo;

    /// A throwaway repository for a test, built file by file.
    pub struct Fixture {
        dir: TempDir,
    }

    impl Fixture {
        pub fn new() -> Self {
            let dir = tempfile::tempdir().expect("temporary directory");
            Self { dir }
        }

        pub fn file(self, path: &str, content: &str) -> Self {
            let full = self.dir.path().join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("fixture directory");
            }
            fs::write(full, content).expect("fixture file");
            self
        }

        pub fn dir(self, path: &str) -> Self {
            fs::create_dir_all(self.dir.path().join(path)).expect("fixture directory");
            self
        }

        pub fn repo(&self) -> Repo {
            Repo::new(self.dir.path())
        }

        pub fn path(&self) -> &std::path::Path {
            self.dir.path()
        }
    }
}
