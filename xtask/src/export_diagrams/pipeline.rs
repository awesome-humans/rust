//! The maintenance pipeline: a swimlane per kind of work, a row per skill, from what starts it
//! to where its result lands, and the loop of findings that starts the next run.

use std::fmt::Write as _;

use super::document;
use super::svg::{
    Anchor, Edge, accent_edge, arrow, count, diamond, lines, n, path, path_arrow, rect, text,
};

const TITLE: &str = "Maintenance pipeline";
const DESCRIPTION: &str = "Swimlane diagram of how this repository maintains itself: vet-source, stage-research, resolve-research, harvest-sources, refresh-rust-versions, \
    and weave-house-opinion each work on their own branch, pass the CI checks, get an agent review, pass the maintainer's review, and land in the roster, research, or the opinions and templates; \
    audit-freshness, review-opinions, and review-project only report. Their findings, the release watch, and the harvest reminder start the next run. \
    harvest-sources scans from the last harvest, or from the roster's first vetting on its first run. \
    follow-opinions and research-topic aren't shown, because neither changes this repository.";

/// A swimlane, which groups the skills that do one kind of work.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lane {
    Sources,
    Research,
    Opinions,
    Reports,
}

impl Lane {
    const ALL: [Self; 4] = [Self::Sources, Self::Research, Self::Opinions, Self::Reports];

    /// The design token that colours the lane.
    fn token(self) -> &'static str {
        match self {
            Self::Sources => "sources",
            Self::Research => "research",
            Self::Opinions => "opinions",
            Self::Reports => "reports",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Sources => "Sources",
            Self::Research => "Research",
            Self::Opinions => "Opinions",
            Self::Reports => "Reports",
        }
    }
}

/// Where a skill's result lands: one store spanning the rows that land in it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Store {
    Roster,
    Research,
    Opinions,
    Report,
}

impl Store {
    const ALL: [Self; 4] = [Self::Roster, Self::Research, Self::Opinions, Self::Report];

    /// The store's class, its labels, its subtitle, and its labels' class.
    fn look(
        self,
    ) -> (
        &'static str,
        &'static [&'static str],
        &'static str,
        &'static str,
    ) {
        match self {
            Self::Roster => ("store", &["AWESOME-HUMANS.md"], "the roster", "tm"),
            Self::Research => ("store", &["research/"], "staged, unresolved", "tm"),
            Self::Opinions => (
                "store",
                &["opinions/", "templates/"],
                "distilled guidance",
                "tm",
            ),
            Self::Report => ("ext", &["a report"], "never saved here", "tb"),
        }
    }
}

// One skill: what starts it, the branch it works on, what the maintainer does at the human gate
// and where its result lands. A report-only skill has no branch and opens no pull request, so
// it passes neither gate.
struct Row {
    lane: Lane,
    picks_up: &'static [&'static str],
    skill: &'static str,
    branch: Option<&'static str>,
    human_gate: &'static str,
    lands_in: Store,
}

const ROWS: &[Row] = &[
    Row {
        lane: Lane::Sources,
        picks_up: &["candidate source,", "or a change in standing"],
        skill: "vet-source",
        branch: Some("vet/<source-id>"),
        human_gate: "check evidence",
        lands_in: Store::Roster,
    },
    Row {
        lane: Lane::Research,
        picks_up: &["a question", "about <topic>"],
        skill: "stage-research",
        branch: Some("research/<topic>"),
        human_gate: "review",
        lands_in: Store::Research,
    },
    Row {
        lane: Lane::Research,
        picks_up: &["topic saved in", "research/"],
        skill: "resolve-research",
        branch: Some("resolve/<topic>"),
        human_gate: "approve weave",
        lands_in: Store::Opinions,
    },
    Row {
        lane: Lane::Opinions,
        picks_up: &["monthly reminder; scans", "since the last harvest"],
        skill: "harvest-sources",
        branch: Some("harvest/<date>"),
        human_gate: "review",
        lands_in: Store::Opinions,
    },
    Row {
        lane: Lane::Opinions,
        picks_up: &["release PR, newer pin,", "or shipped feature"],
        skill: "refresh-rust-versions",
        branch: Some("refresh/rust-<version>"),
        human_gate: "review",
        lands_in: Store::Opinions,
    },
    Row {
        lane: Lane::Opinions,
        picks_up: &["HOUSE-OPINIONS.md", "inbox entry"],
        skill: "weave-house-opinion",
        branch: Some("house/<slug>"),
        human_gate: "confirm wording",
        lands_in: Store::Opinions,
    },
    Row {
        lane: Lane::Reports,
        picks_up: &["periodic cadence"],
        skill: "audit-freshness",
        branch: None,
        human_gate: "",
        lands_in: Store::Report,
    },
    Row {
        lane: Lane::Reports,
        picks_up: &["periodic cadence,", "or before an edition"],
        skill: "review-opinions",
        branch: None,
        human_gate: "",
        lands_in: Store::Report,
    },
    Row {
        lane: Lane::Reports,
        picks_up: &["a project path", "or repository URL"],
        skill: "review-project",
        branch: None,
        human_gate: "",
        lands_in: Store::Report,
    },
];

// Columns, left to right, and the height of one row.
const X_BAND: f64 = 12.0;
const W_BAND: f64 = 96.0;
const X_BRACKET: f64 = 118.0;
const X_PICKS_UP: f64 = 128.0;
const W_PICKS_UP: f64 = 192.0;
const X_SKILL: f64 = 344.0;
const W_SKILL: f64 = 236.0;
const X_AGENT_GATE: f64 = 604.0;
const W_AGENT_GATE: f64 = 116.0;
const GATE_HALF: f64 = 20.0;
const X_HUMAN_GATE: f64 = 764.0;
const X_LANDS_IN: f64 = 910.0;
const W_LANDS_IN: f64 = 184.0;
const WIDTH: f64 = 1106.0;
const ROW_HEIGHT: f64 = 66.0;

// The box that the loop of findings leads back to.
const START_X: f64 = 460.0;
const START_WIDTH: f64 = 402.0;

pub fn draw() -> String {
    let tops = row_tops();
    let bottom = tops[tops.len() - 1] + ROW_HEIGHT;
    let mut s = column_headings();
    s += &lanes(&tops);
    for (row, &top) in ROWS.iter().zip(&tops) {
        s += &skill_row(row, top);
    }
    s += &stores(&tops);
    let (loop_drawing, loop_y) = findings_loop(&tops, bottom);
    s += &loop_drawing;
    document(WIDTH, loop_y + 50.0, TITLE, DESCRIPTION, &s)
}

/// The top of each row. Rows stack with a gap between lanes.
fn row_tops() -> Vec<f64> {
    let mut tops = Vec::new();
    let mut y = 44.0;
    let mut previous: Option<Lane> = None;
    for row in ROWS {
        if previous.is_some_and(|lane| lane != row.lane) {
            y += 18.0;
        }
        tops.push(y);
        y += ROW_HEIGHT + 8.0;
        previous = Some(row.lane);
    }
    tops
}

/// The top of the first and the bottom of the last of the rows that pass `keep`.
fn span(tops: &[f64], keep: impl Fn(&Row) -> bool) -> (f64, f64) {
    let rows: Vec<f64> = ROWS
        .iter()
        .zip(tops)
        .filter(|(row, _)| keep(row))
        .map(|(_, &top)| top)
        .collect();
    (rows[0], rows[rows.len() - 1] + ROW_HEIGHT)
}

fn column_headings() -> String {
    [
        (X_BAND, "lane"),
        (X_PICKS_UP, "picks up"),
        (X_SKILL, "skill"),
        (X_AGENT_GATE, "agent gate"),
        (X_HUMAN_GATE - GATE_HALF, "human gate"),
        (X_LANDS_IN, "lands in"),
    ]
    .into_iter()
    .map(|(x, label)| text(x, 24.0, label, "th", Anchor::Start))
    .collect()
}

fn lanes(tops: &[f64]) -> String {
    let mut s = String::new();
    for lane in Lane::ALL {
        let (top, bottom) = span(tops, |row| row.lane == lane);
        let key = lane.token();
        let _ = write!(
            s,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"var(--{key})\" opacity=\".14\"/>",
            n(X_BAND),
            n(top),
            n(W_BAND),
            n(bottom - top)
        );
        s += &accent_edge(X_BAND, top, bottom - top, &format!("var(--{key})"));
        s += &text(
            X_BAND + 14.0,
            f64::midpoint(top, bottom) + 6.0,
            lane.name(),
            "tb",
            Anchor::Start,
        );
    }
    s
}

/// One skill's row: what picks it up, the skill and its branch, then its gates.
fn skill_row(row: &Row, top: f64) -> String {
    let cy = top + ROW_HEIGHT / 2.0;
    let mut s = rect(
        X_PICKS_UP,
        top + 6.0,
        W_PICKS_UP,
        ROW_HEIGHT - 12.0,
        6.0,
        "chip",
    );
    s += &lines(X_PICKS_UP + 12.0, cy, row.picks_up);
    s += &arrow(X_PICKS_UP + W_PICKS_UP, cy, X_SKILL - 2.0, cy, Edge::Solid);

    s += &rect(X_SKILL, top + 4.0, W_SKILL, ROW_HEIGHT - 8.0, 6.0, "box");
    s += &accent_edge(
        X_SKILL,
        top + 4.0,
        ROW_HEIGHT - 8.0,
        &format!("var(--{})", row.lane.token()),
    );
    s += &text(X_SKILL + 14.0, cy - 4.0, row.skill, "tm", Anchor::Start);
    s += &text(
        X_SKILL + 14.0,
        cy + 16.0,
        row.branch.unwrap_or("report only"),
        "ts",
        Anchor::Start,
    );

    if row.branch.is_some() {
        s += &gates(row, cy);
    } else {
        s += &arrow(X_SKILL + W_SKILL, cy, X_LANDS_IN - 2.0, cy, Edge::Dashed);
        s += &text(
            f64::midpoint(X_AGENT_GATE, X_LANDS_IN),
            cy - 8.0,
            "no pull request",
            "ts",
            Anchor::Middle,
        );
    }
    s
}

/// A pull request's two gates: the CI checks and agent review, then the maintainer's review.
fn gates(row: &Row, cy: f64) -> String {
    let middle = X_AGENT_GATE + W_AGENT_GATE / 2.0;
    let mut s = arrow(X_SKILL + W_SKILL, cy, X_AGENT_GATE - 2.0, cy, Edge::Solid);
    s += &rect(
        X_AGENT_GATE,
        cy - GATE_HALF,
        W_AGENT_GATE,
        GATE_HALF * 2.0,
        6.0,
        "check",
    );
    s += &text(middle, cy - 3.0, "CI checks,", "check-t", Anchor::Middle);
    s += &text(middle, cy + 13.0, "agent review", "check-t", Anchor::Middle);
    s += &arrow(
        X_AGENT_GATE + W_AGENT_GATE,
        cy,
        X_HUMAN_GATE - GATE_HALF - 2.0,
        cy,
        Edge::Solid,
    );

    // The human gate is a diamond the height of the agent gate's box.
    s += &diamond(X_HUMAN_GATE, cy, GATE_HALF, "gate");
    s += &arrow(
        X_HUMAN_GATE + GATE_HALF,
        cy,
        X_LANDS_IN - 2.0,
        cy,
        Edge::Solid,
    );
    s += &text(
        X_HUMAN_GATE + GATE_HALF + 8.0,
        cy - 9.0,
        row.human_gate,
        "gate-t",
        Anchor::Start,
    );
    s
}

/// Each destination is one store spanning the rows that land in it.
fn stores(tops: &[f64]) -> String {
    let mut s = String::new();
    for store in Store::ALL {
        let (class, labels, subtitle, label_class) = store.look();
        let (top, bottom) = span(tops, |row| row.lands_in == store);
        let (top, bottom) = (top + 4.0, bottom - 4.0);
        s += &rect(X_LANDS_IN, top, W_LANDS_IN, bottom - top, 6.0, class);
        let first = f64::midpoint(top, bottom) - count(labels) * 11.0 + 5.0;
        let mut y = first;
        for label in labels {
            s += &text(X_LANDS_IN + 14.0, y, label, label_class, Anchor::Start);
            y += 22.0;
        }
        s += &text(X_LANDS_IN + 14.0, y, subtitle, "ts", Anchor::Start);
    }
    s
}

/// The loop: a report's findings, with the scheduled workflows and the maintainer, start the
/// next run in whichever row it belongs to. Returns the drawing and the loop's height.
fn findings_loop(tops: &[f64], rows_bottom: f64) -> (String, f64) {
    let loop_y = rows_bottom + 56.0;
    let mut s = path_arrow(
        &format!(
            "M{} {}V{}H{}",
            n(X_LANDS_IN + W_LANDS_IN / 2.0),
            n(rows_bottom - 4.0),
            n(loop_y),
            n(START_X + START_WIDTH + 2.0)
        ),
        Edge::Solid,
    );
    s += &text(
        X_LANDS_IN + W_LANDS_IN / 2.0 - 8.0,
        loop_y - 8.0,
        "findings",
        "ts",
        Anchor::End,
    );
    s += &rect(START_X, loop_y - 34.0, START_WIDTH, 68.0, 6.0, "box");
    s += &text(
        START_X + 16.0,
        loop_y - 5.0,
        "What starts a run",
        "tb",
        Anchor::Start,
    );
    s += &text(
        START_X + 16.0,
        loop_y + 17.0,
        "findings, the release watch, the harvest reminder, you",
        "ts",
        Anchor::Start,
    );
    s += &path(
        &format!(
            "M{} {}H{}V{}",
            n(START_X),
            n(loop_y),
            n(X_BRACKET),
            n(tops[0] + ROW_HEIGHT / 2.0)
        ),
        Edge::Solid,
    );
    s += &text(
        f64::midpoint(START_X, X_BRACKET),
        loop_y - 8.0,
        "starts the next skill",
        "ts",
        Anchor::Middle,
    );
    for top in tops {
        let cy = top + ROW_HEIGHT / 2.0;
        s += &arrow(X_BRACKET, cy, X_PICKS_UP - 1.0, cy, Edge::Solid);
    }
    (s, loop_y)
}
