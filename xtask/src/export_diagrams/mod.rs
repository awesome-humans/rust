//! `export-diagrams`: draws this repository's diagrams as SVG into `assets/diagrams/`: the
//! maintenance pipeline, which shows each skill except follow-opinions and research-topic from what starts it to
//! where its result lands, source standing, which shows how vet-source sorts a candidate, and
//! the research lifecycle.
//! The output is committed, so rerun this after changing a diagram here, and never edit the
//! SVG by hand. CI reruns it and fails when the committed SVGs differ from what it draws.
//!
//! Each diagram is a module: data at the top, rows or nodes with their labels, and layout code
//! below, one function per part of the drawing. Colours and fonts come from the Awesome Humans design system, so these
//! match the diagrams on awesome-humans.net. Text names IBM Plex where the reader has it
//! installed and falls back to system fonts, so a diagram makes no third-party requests.
//! Colours follow the reader's light or dark preference through prefers-color-scheme. Every
//! diagram paints its own background, because GitHub can show a README in a theme other than
//! the operating system's, and a transparent diagram would then put light text on a light page.

mod pipeline;
mod research;
mod standing;
mod svg;

use std::fs;

use anyhow::Result;

use self::svg::{escape, n};
use crate::repo::Repo;

pub const OUTPUT: &str = "assets/diagrams";

pub fn run(repo: &Repo) -> Result<()> {
    let directory = repo.path(OUTPUT);
    fs::create_dir_all(&directory)?;
    for (name, svg) in [
        ("maintenance-pipeline.svg", pipeline::draw()),
        ("source-standing.svg", standing::draw()),
        ("research-lifecycle.svg", research::draw()),
    ] {
        fs::write(directory.join(name), svg)?;
    }
    Ok(())
}

// The design system's tokens: bg, surface, raised, line, ink, muted, brand, house, and the
// three lane-* tokens. The website repository's DESIGN.md sets the rules for them:
// https://github.com/awesome-humans/website/blob/main/DESIGN.md. Copy a changed value from its
// pages/stylesheets/awesome-humans.css, which holds every one. The Rust accent stays out: the
// design system shows an ecosystem's accent only in four places on the site, and a diagram
// isn't one. Brand marks the CI gate and the outcome the agents work towards, and house what the
// maintainer decides. Each lane takes its lane-* token, chosen to stay apart from those and from
// stale.
const TOKENS_LIGHT: &str = "--bg: #ffffff; --surface: #f6f7f8; --band: #eef0f2; --fg: #0d1117; --muted: #5b6572; --line: #e3e6ea;
  --accent: #087d4e; --human: #9a6100; --auto: #087d4e;
  --sources: #017b80; --research: #6d7123; --opinions: #955080; --reports: #8253ac;";

const TOKENS_DARK: &str = "--bg: #0d1117; --surface: #151a21; --band: #1c232c; --fg: #e8ecf0; --muted: #8b95a1; --line: #2a323c;
  --accent: #3dd392; --human: #f2c14e; --auto: #3dd392;
  --sources: #6ac9ce; --research: #b9be71; --opinions: #e79bce; --reports: #c9a5e9;";

// Font families are literal rather than custom properties, and set apart from size and weight
// rather than through the font shorthand: a browser that rejects either form drops the whole
// declaration and draws every label in its default font, which is wider than the layout allows
// for. system-ui is left out because privacy-hardened browsers restrict it. Each stack names
// the design system's IBM Plex first, then a common font per platform before the generic
// family. An SVG shown as an image can't load a web font, so most readers see a fallback.
const FONTS: &str = r#".t, .tb, .ts, .gate-t, .check-t { font-family: "IBM Plex Sans", "Segoe UI", "Noto Sans", "DejaVu Sans", "Helvetica Neue", Arial, sans-serif; }
.tm, .th { font-family: "IBM Plex Mono", "Cascadia Mono", Consolas, "Noto Sans Mono", "DejaVu Sans Mono", Menlo, monospace; }
"#;

const CLASSES: &str = ".bg { fill: var(--bg); }
.box { fill: var(--surface); stroke: var(--line); stroke-width: 1.2; }
.chip { fill: var(--band); stroke: none; }
.ext { fill: var(--band); stroke: var(--muted); stroke-width: 1.2; }
.store { fill: var(--band); stroke: var(--line); stroke-width: 1.2; }
.t { fill: var(--fg); font-weight: 500; font-size: 16px; }
.tb { fill: var(--fg); font-weight: 600; font-size: 16px; }
.tm { fill: var(--fg); font-weight: 600; font-size: 15px; }
.ts { fill: var(--muted); font-weight: 400; font-size: 14px; }
.th { fill: var(--muted); font-weight: 600; font-size: 13px; letter-spacing: .08em; text-transform: uppercase; }
.edge { stroke: var(--muted); stroke-width: 1.4; fill: none; }
.edge.dash { stroke-dasharray: 4 4; }
.arrowhead { fill: var(--muted); }
.gate { fill: var(--surface); stroke: var(--human); stroke-width: 2; }
.gate-t { fill: var(--human); font-weight: 600; font-size: 14px; }
.check { fill: var(--surface); stroke: var(--auto); stroke-width: 2; }
.check-t { fill: var(--auto); font-weight: 600; font-size: 14px; }
.decision { fill: var(--surface); stroke: var(--accent); stroke-width: 2; }";

const MARKER: &str = r#"<defs><marker id="ah" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path class="arrowhead" d="M0 0L10 5L0 10z"/></marker></defs>"#;

// Wraps the drawing in a standalone, accessible SVG document with its styles and background.
pub fn document(width: f64, height: f64, title: &str, description: &str, body: &str) -> String {
    let (width, height) = (n(width), n(height));
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg role=\"img\" aria-labelledby=\"title desc\" xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\"><title id=\"title\">{}</title><desc id=\"desc\">{}</desc><style>\nsvg {{ {TOKENS_LIGHT} }}\n@media (prefers-color-scheme: dark) {{ svg {{ {TOKENS_DARK} }} }}\n\n{FONTS}{CLASSES}\n\n</style>{MARKER}<rect width=\"{width}\" height=\"{height}\" rx=\"10\" class=\"bg\"/>{body}</svg>\n",
        escape(title),
        escape(description)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_diagram_is_a_titled_svg_document() {
        for (svg, title) in [
            (pipeline::draw(), "Maintenance pipeline"),
            (standing::draw(), "Source standing"),
            (research::draw(), "Research lifecycle"),
        ] {
            assert!(svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg "));
            assert!(svg.contains(&format!("<title id=\"title\">{title}</title>")));
            assert!(svg.ends_with("</svg>\n"));
        }
    }

    #[test]
    fn the_pipeline_names_the_rust_refresh() {
        let svg = pipeline::draw();
        assert!(svg.contains("refresh-rust-versions"));
        assert!(svg.contains("refresh/rust-&lt;version&gt;"));
        assert!(!svg.contains("dotnet"));
    }
}
