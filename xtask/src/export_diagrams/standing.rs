//! Source standing: how vet-source sorts a candidate source, what each marking lets a
//! citation rest on, and the path back for a source whose standing changes.

use super::document;
use super::svg::{
    Anchor, Edge, Node, accent_edge, arrow, diamond, line, n, path, path_arrow, rect, text,
};

const TITLE: &str = "Source standing";
const DESCRIPTION: &str = "Flow diagram: vet-source sorts a candidate source into citable, with two years of writing and all four criteria; the watch list, under two years or dormant; \
    or declined. A citable source is unmarked, marked Corroborate and never the only citation on a claim, or marked Discovery-only and never cited. \
    Citable and watch-listed sources go back through vet-source when they go dormant, drop in quality, or clear a blocker.";

// Each marking a citable source can have, and what it lets a citation rest on.
const MARKINGS: &[(&str, &str)] = &[
    ("unmarked", "may support a claim alone"),
    (
        "**Corroborate.**",
        "cited, never as the only source on a claim",
    ),
    (
        "**Discovery-only.**",
        "never cited, only followed to its primary source",
    ),
];

// The candidate sits above vet-source, and each marking's rule sits under it, so the diagram is
// narrow enough for its text to stay legible in a README. Boxes leave room for DejaVu Sans, the
// widest fallback a reader without IBM Plex sees.
const CANDIDATE_X: f64 = 20.0;
const CANDIDATE_Y: f64 = 20.0;
const CANDIDATE_WIDTH: f64 = 232.0;
const VET_X: f64 = 136.0;
const VET_Y: f64 = 196.0;
const VET_HALF: f64 = 38.0;
const SPINE_X: f64 = 276.0;
const OUT_X: f64 = 508.0;
const OUT_WIDTH: f64 = 416.0;
const LOOP_X: f64 = 1066.0;
const CHIP_HEIGHT: f64 = 52.0;
const CITABLE_Y: f64 = 20.0;
const CITABLE_HEIGHT: f64 = 64.0 + 3.0 * (CHIP_HEIGHT + 8.0) + 8.0;
const WATCH_Y: f64 = CITABLE_Y + CITABLE_HEIGHT + 24.0;
const DECLINED_Y: f64 = WATCH_Y + 84.0;
const LOOP_Y: f64 = DECLINED_Y + 60.0 + 36.0;

pub fn draw() -> String {
    let s = vetting() + &citable() + &others() + &branches() + &re_vetting();
    document(LOOP_X + 20.0, LOOP_Y + 28.0, TITLE, DESCRIPTION, &s)
}

/// The candidate, and the vet-source decision it goes into.
fn vetting() -> String {
    let mut s = Node {
        x: CANDIDATE_X,
        y: CANDIDATE_Y,
        width: CANDIDATE_WIDTH,
        height: 64.0,
        title: "Candidate source",
        subtitle: "blog, docs, book, newsletter",
        class: "box",
        title_class: "tb",
        accent: None,
    }
    .draw();
    s += &arrow(
        VET_X,
        CANDIDATE_Y + 64.0,
        VET_X,
        VET_Y - VET_HALF - 2.0,
        Edge::Solid,
    );
    s += &diamond(VET_X, VET_Y, VET_HALF, "decision");
    s += &text(
        VET_X + 12.0,
        CANDIDATE_Y + 64.0 + 40.0,
        "vet-source",
        "tm",
        Anchor::Start,
    );
    s += &text(VET_X, VET_Y + 4.0, "criteria", "ts", Anchor::Middle);
    s + &line(VET_X + VET_HALF, VET_Y, SPINE_X, VET_Y)
}

/// Citable, with its markings inside.
fn citable() -> String {
    let mut s = rect(OUT_X, CITABLE_Y, OUT_WIDTH, CITABLE_HEIGHT, 8.0, "box");
    s += &accent_edge(OUT_X, CITABLE_Y, CITABLE_HEIGHT, "var(--accent)");
    s += &text(
        OUT_X + 16.0,
        CITABLE_Y + 27.0,
        "Citable",
        "tb",
        Anchor::Start,
    );
    s += &text(
        OUT_X + 16.0,
        CITABLE_Y + 48.0,
        "quotable in opinions and templates, within its marking",
        "ts",
        Anchor::Start,
    );
    let mut top = CITABLE_Y + 64.0;
    for (marking, rule) in MARKINGS {
        s += &rect(
            OUT_X + 16.0,
            top,
            OUT_WIDTH - 32.0,
            CHIP_HEIGHT,
            6.0,
            "chip",
        );
        s += &text(OUT_X + 28.0, top + 22.0, marking, "tm", Anchor::Start);
        s += &text(OUT_X + 28.0, top + 42.0, rule, "ts", Anchor::Start);
        top += CHIP_HEIGHT + 8.0;
    }
    s
}

/// The watch list and the declined, below Citable.
fn others() -> String {
    [
        (WATCH_Y, "Watch list", "leads only, never cited"),
        (
            DECLINED_Y,
            "Declined",
            "off the roster, the decision logged",
        ),
    ]
    .into_iter()
    .map(|(y, title, subtitle)| {
        Node {
            x: OUT_X,
            y,
            width: OUT_WIDTH,
            height: 60.0,
            title,
            subtitle,
            class: "ext",
            title_class: "tb",
            accent: None,
        }
        .draw()
    })
    .collect()
}

/// The spine from vet-source to each outcome, labelled with what sends a source there.
fn branches() -> String {
    [
        (CITABLE_Y + 32.0, "two years and all four criteria"),
        (WATCH_Y + 30.0, "under two years, or dormant"),
        (DECLINED_Y + 30.0, "otherwise"),
    ]
    .into_iter()
    .map(|(y, label)| {
        path_arrow(
            &format!("M{} {}V{}H{}", n(SPINE_X), n(VET_Y), n(y), n(OUT_X - 2.0)),
            Edge::Solid,
        ) + &text(SPINE_X + 12.0, y - 8.0, label, "ts", Anchor::Start)
    })
    .collect()
}

/// Standing is never permanent: citable and watch-listed sources share one path back.
fn re_vetting() -> String {
    let right = OUT_X + OUT_WIDTH;
    let mut s = path(
        &format!(
            "M{} {}H{}V{}",
            n(right),
            n(CITABLE_Y + 32.0),
            n(LOOP_X),
            n(LOOP_Y)
        ),
        Edge::Dashed,
    );
    s += &path(
        &format!("M{} {}H{}", n(right), n(WATCH_Y + 30.0), n(LOOP_X)),
        Edge::Dashed,
    );
    s += &path_arrow(
        &format!(
            "M{} {}H{}V{}",
            n(LOOP_X),
            n(LOOP_Y),
            n(VET_X),
            n(VET_Y + VET_HALF + 2.0)
        ),
        Edge::Dashed,
    );
    s += &text(
        right + 10.0,
        CITABLE_Y + 24.0,
        "dormant, weaker",
        "ts",
        Anchor::Start,
    );
    s += &text(
        right + 10.0,
        WATCH_Y + 22.0,
        "blocker clears",
        "ts",
        Anchor::Start,
    );
    s + &text(
        f64::midpoint(VET_X, LOOP_X),
        LOOP_Y - 8.0,
        "re-vetted: standing is never permanent",
        "ts",
        Anchor::Middle,
    )
}
