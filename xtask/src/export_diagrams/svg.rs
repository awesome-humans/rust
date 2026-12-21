//! The SVG elements every diagram draws with, written as text.

/// Where a label sits against its position.
#[derive(Clone, Copy)]
pub enum Anchor {
    Start,
    Middle,
    End,
}

impl Anchor {
    fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Middle => "middle",
            Self::End => "end",
        }
    }
}

/// How a connecting line is drawn: solid for the usual path, dashed for a loop back.
#[derive(Clone, Copy)]
pub enum Edge {
    Solid,
    Dashed,
}

impl Edge {
    fn class(self) -> &'static str {
        match self {
            Self::Solid => "edge",
            Self::Dashed => "edge dash",
        }
    }
}

/// A titled box with a subtitle and an optional coloured edge on its left.
pub struct Node<'a> {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub class: &'a str,
    pub title_class: &'a str,
    pub accent: Option<&'a str>,
}

impl Node<'_> {
    pub fn draw(&self) -> String {
        let edge = self.accent.map_or_else(String::new, |fill| {
            accent_edge(self.x, self.y, self.height, fill)
        });
        let cy = self.y + self.height / 2.0;
        rect(self.x, self.y, self.width, self.height, 8.0, self.class)
            + &edge
            + &text(
                self.x + 16.0,
                cy - 4.0,
                self.title,
                self.title_class,
                Anchor::Start,
            )
            + &text(self.x + 16.0, cy + 17.0, self.subtitle, "ts", Anchor::Start)
    }
}

pub fn accent_edge(x: f64, y: f64, height: f64, fill: &str) -> String {
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"4\" height=\"{}\" rx=\"2\" fill=\"{fill}\"/>",
        n(x),
        n(y),
        n(height)
    )
}

pub fn diamond(cx: f64, cy: f64, half: f64, class: &str) -> String {
    format!(
        "<path d=\"M{} {}L{} {}L{} {}L{} {}z\" class=\"{class}\"/>",
        n(cx),
        n(cy - half),
        n(cx + half),
        n(cy),
        n(cx),
        n(cy + half),
        n(cx - half),
        n(cy)
    )
}

pub fn text(x: f64, y: f64, content: &str, class: &str, anchor: Anchor) -> String {
    format!(
        "<text x=\"{}\" y=\"{}\" class=\"{class}\" text-anchor=\"{}\">{}</text>",
        n(x),
        n(y),
        anchor.as_str(),
        escape(content)
    )
}

/// Lines of text, vertically centred on y.
pub fn lines(x: f64, y: f64, items: &[&str]) -> String {
    const STEP: f64 = 19.0;
    let first = y - (count(items) - 1.0) * STEP / 2.0 + 5.0;
    items
        .iter()
        .zip(0_u32..)
        .map(|(item, index)| text(x, first + f64::from(index) * STEP, item, "t", Anchor::Start))
        .collect()
}

/// How many items a list holds, as a coordinate multiplier.
pub fn count<T>(items: &[T]) -> f64 {
    f64::from(u32::try_from(items.len()).unwrap_or(1))
}

pub fn rect(x: f64, y: f64, width: f64, height: f64, radius: f64, class: &str) -> String {
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" class=\"{class}\"/>",
        n(x),
        n(y),
        n(width),
        n(height),
        n(radius)
    )
}

/// A straight line with no arrowhead.
pub fn line(x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" class=\"edge\"/>",
        n(x1),
        n(y1),
        n(x2),
        n(y2)
    )
}

pub fn arrow(x1: f64, y1: f64, x2: f64, y2: f64, edge: Edge) -> String {
    format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" class=\"{}\" marker-end=\"url(#ah)\"/>",
        n(x1),
        n(y1),
        n(x2),
        n(y2),
        edge.class()
    )
}

/// A path with no arrowhead.
pub fn path(d: &str, edge: Edge) -> String {
    format!("<path d=\"{d}\" class=\"{}\"/>", edge.class())
}

pub fn path_arrow(d: &str, edge: Edge) -> String {
    format!(
        "<path d=\"{d}\" class=\"{}\" marker-end=\"url(#ah)\"/>",
        edge.class()
    )
}

/// A coordinate with at most two decimals and no trailing zeros, as the .NET port's `0.##`.
pub fn n(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::n;

    #[test]
    fn n_drops_trailing_zeros() {
        assert_eq!(n(12.0), "12");
        assert_eq!(n(12.5), "12.5");
        assert_eq!(n(1.0 / 3.0), "0.33");
    }
}
