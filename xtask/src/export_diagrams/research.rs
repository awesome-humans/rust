//! The research lifecycle: stage-research saves a topic, and resolve-research promotes it,
//! discards it, or promotes part of it and leaves the blocked rest staged.

use super::document;
use super::svg::{Anchor, Edge, Node, arrow, diamond, line, n, path_arrow, text};

const TITLE: &str = "Research lifecycle";
const DESCRIPTION: &str = "Flow diagram: stage-research opens a pull request that saves research/<topic>.md; resolve-research then promotes it into the opinions and templates, \
    discards it, or promotes part of it, deleting the topic in the same pull request. A blocked remainder stays staged and goes back through resolve-research \
    once vet-source clears the source it waits on.";

const OUTCOMES: &[(&str, &str)] = &[
    ("Promote", "opinions and templates updated, topic deleted"),
    ("Discard", "nothing woven, topic deleted"),
    (
        "Partial promotion",
        "the rest woven, the blocked remainder stays staged",
    ),
];

// stage-research sits above the topic it saves, so the diagram is narrow enough for its text to
// stay legible in a README.
const CENTRE_Y: f64 = 182.0;
const TOPIC_X: f64 = 20.0;
const TOPIC_Y: f64 = 20.0;
const TOPIC_WIDTH: f64 = 232.0;
const RESOLVE_X: f64 = 340.0;
const RESOLVE_HALF: f64 = 38.0;
const SPINE_X: f64 = 424.0;
const OUT_X: f64 = 448.0;
const OUT_WIDTH: f64 = 386.0;
const OUT_HEIGHT: f64 = 60.0;
const LOOP_Y: f64 = 328.0;

pub fn draw() -> String {
    let s = staging() + &resolving() + &outcomes() + &remainder();
    document(
        OUT_X + OUT_WIDTH + 20.0,
        LOOP_Y + 28.0,
        TITLE,
        DESCRIPTION,
        &s,
    )
}

/// stage-research, and the topic its pull request saves.
fn staging() -> String {
    let centre_x = TOPIC_X + TOPIC_WIDTH / 2.0;
    let node = |y, title, subtitle, class| {
        Node {
            x: TOPIC_X,
            y,
            width: TOPIC_WIDTH,
            height: 64.0,
            title,
            subtitle,
            class,
            title_class: "tm",
            accent: None,
        }
        .draw()
    };
    let mut s = node(
        TOPIC_Y,
        "stage-research",
        "cited, on research/<topic>",
        "box",
    );
    s += &arrow(
        centre_x,
        TOPIC_Y + 64.0,
        centre_x,
        CENTRE_Y - 34.0,
        Edge::Solid,
    );
    s += &text(
        centre_x + 12.0,
        CENTRE_Y - 60.0,
        "PR merges",
        "ts",
        Anchor::Start,
    );
    s + &node(
        CENTRE_Y - 32.0,
        "research/<topic>.md",
        "on record, unresolved",
        "store",
    )
}

/// The resolve-research decision, which the topic goes into.
fn resolving() -> String {
    let mut s = arrow(
        TOPIC_X + TOPIC_WIDTH,
        CENTRE_Y,
        RESOLVE_X - RESOLVE_HALF - 2.0,
        CENTRE_Y,
        Edge::Solid,
    );
    s += &diamond(RESOLVE_X, CENTRE_Y, RESOLVE_HALF, "decision");
    s += &text(
        RESOLVE_X,
        CENTRE_Y - RESOLVE_HALF - 14.0,
        "resolve-research",
        "tm",
        Anchor::Middle,
    );
    s += &text(RESOLVE_X, CENTRE_Y + 4.0, "own PR", "ts", Anchor::Middle);
    s + &line(RESOLVE_X + RESOLVE_HALF, CENTRE_Y, SPINE_X, CENTRE_Y)
}

/// Each outcome, from the spine. Promoting is the outcome the work aims for, so it's marked.
fn outcomes() -> String {
    let mut s = String::new();
    let mut top = CENTRE_Y - OUT_HEIGHT - 16.0 - OUT_HEIGHT / 2.0;
    for (index, (title, subtitle)) in OUTCOMES.iter().enumerate() {
        let cy = top + OUT_HEIGHT / 2.0;
        s += &path_arrow(
            &format!(
                "M{} {}V{}H{}",
                n(SPINE_X),
                n(CENTRE_Y),
                n(cy),
                n(OUT_X - 2.0)
            ),
            Edge::Solid,
        );
        let (class, accent) = if index == 0 {
            ("box", Some("var(--accent)"))
        } else {
            ("ext", None)
        };
        s += &Node {
            x: OUT_X,
            y: top,
            width: OUT_WIDTH,
            height: OUT_HEIGHT,
            title,
            subtitle,
            class,
            title_class: "tb",
            accent,
        }
        .draw();
        top += OUT_HEIGHT + 16.0;
    }
    s
}

/// The remainder waits for vet-source, then goes round again.
fn remainder() -> String {
    let partial_bottom = CENTRE_Y + OUT_HEIGHT + 16.0 + OUT_HEIGHT / 2.0;
    path_arrow(
        &format!(
            "M{} {}V{}H{}V{}",
            n(OUT_X + OUT_WIDTH / 2.0),
            n(partial_bottom),
            n(LOOP_Y),
            n(RESOLVE_X),
            n(CENTRE_Y + RESOLVE_HALF + 2.0)
        ),
        Edge::Dashed,
    ) + &text(
        f64::midpoint(RESOLVE_X, OUT_X + OUT_WIDTH / 2.0),
        LOOP_Y - 8.0,
        "once vet-source clears its source",
        "ts",
        Anchor::Middle,
    )
}
