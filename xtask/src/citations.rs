//! The citation-free copy of an opinion, which `build-site` stages beside its cited copy for an
//! agent that applies the rules rather than checks them, such as `follow-opinions` and
//! `review-project` (awesome-humans/rust#88). Their reports name the opinion, not the source,
//! so the citations are context they carry and never use.
//!
//! A citation is a parenthesised group that opens with a link, at the end of the sentence,
//! bullet, or block it covers (awesome-humans/website: Writing style), such as
//! `([matklad: Title](https://…), [Title](https://…))` or `([Title](https://…), read 2026-11-14)`.
//! A back-reference to a citation earlier in the opinion, such as `(the same post)` or
//! `(Cargo Book: Features, above)`, has no link, but it names a citation the copy no longer
//! holds, so it goes too. Removing each one, with the space before it, and nothing else leaves
//! the prose as it is.
//! A line that held only citations goes, and so does the blank line it leaves doubled. Fenced
//! code blocks and code spans are left alone, and so is a group that only names diagnostics,
//! such as `([E0616](https://…))`, because the ID is part of the rule, not its source.

use std::sync::LazyLock;

use regex::Regex;

// A parenthesised back-reference to an earlier citation: `(the same post)`, or one that ends
// in `, above`.
static BACK_REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A\((?:the same [a-z]+|[^()\[\]]+, above)\)\z").expect("valid pattern")
});

// A parenthesised group of links whose text is each a diagnostic ID, such as E0616 or IDE0032.
static DIAGNOSTICS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A\((?:\[`?[A-Z]+[0-9]{3,}`?\]\([^)\s]+\)(?:, |\)\z))+\z").expect("valid pattern")
});

/// The text with every citation removed.
pub fn strip(text: &str) -> String {
    let mut kept: Vec<String> = Vec::new();
    let mut fence: Option<String> = None;
    // A line that held only citations was dropped, so a blank line next would double the one
    // before it.
    let mut dropped = false;
    for line in text.split('\n') {
        let marker = fence_marker(line);
        if let Some(open) = &fence {
            if marker.is_some_and(|found| closes(open, found, line)) {
                fence = None;
            }
            kept.push(line.to_string());
            dropped = false;
            continue;
        }
        if let Some(found) = marker {
            fence = Some(found.to_string());
            kept.push(line.to_string());
            dropped = false;
            continue;
        }

        let stripped = strip_line(line);
        if stripped.trim().is_empty() && !line.trim().is_empty() {
            dropped = kept.last().is_some_and(|last| last.trim().is_empty());
            continue;
        }
        if dropped && stripped.trim().is_empty() {
            dropped = false;
            continue;
        }
        dropped = false;
        kept.push(stripped);
    }
    kept.join("\n")
}

// The backticks or tildes that open or close a fenced code block on this line, if it's one.
fn fence_marker(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let character = trimmed
        .chars()
        .next()
        .filter(|first| *first == '`' || *first == '~')?;
    let length = trimmed
        .chars()
        .take_while(|next| *next == character)
        .count();
    (length >= 3).then(|| &trimmed[..length])
}

// Whether a marker closes the fence that `open` opened: the same character, at least as many,
// and nothing after it.
fn closes(open: &str, marker: &str, line: &str) -> bool {
    marker.starts_with(&open[..1])
        && marker.len() >= open.len()
        && line.trim_start()[marker.len()..].trim().is_empty()
}

// One line outside a fenced block, with each citation and the space before it removed.
fn strip_line(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'`' {
            let end = code_span_end(line, at);
            out.push_str(&line[at..end]);
            at = end;
        } else if let Some(close) = citation_end(line, at) {
            if out.ends_with(' ') {
                out.pop();
            }
            at = close + 1;
            // A citation that opened the line leaves no space to remove before it.
            if out.is_empty() && line[at..].starts_with(' ') {
                at += 1;
            }
            // A quote that ends its own sentence, cited before the full stop, would end in two.
            if line[at..].starts_with('.')
                && out
                    .trim_end_matches(['"', '\'', '\u{201d}', '*', '_'])
                    .ends_with(['.', '!', '?'])
            {
                at += 1;
            }
        } else {
            let next = line[at..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&line[at..at + next]);
            at += next;
        }
    }
    out
}

// The index of the parenthesis that closes the citation or back-reference opening at `at`, if
// one does.
fn citation_end(line: &str, at: usize) -> Option<usize> {
    if !line[at..].starts_with('(') {
        return None;
    }
    let close = group_end(line, at)?;
    let group = &line[at..=close];
    let cites = group.starts_with("([") && !DIAGNOSTICS.is_match(group);
    (cites || BACK_REFERENCE.is_match(group)).then_some(close)
}

// The end of the code span that opens at `start`: past the closing run of as many backticks,
// or the end of the line when it has none, which leaves the rest as written.
fn code_span_end(line: &str, start: usize) -> usize {
    let run = line[start..]
        .bytes()
        .take_while(|byte| *byte == b'`')
        .count();
    let mut at = start + run;
    while let Some(found) = line[at..].find('`') {
        let from = at + found;
        let length = line[from..]
            .bytes()
            .take_while(|byte| *byte == b'`')
            .count();
        if length == run {
            return from + length;
        }
        at = from + length;
    }
    line.len()
}

// The index of the parenthesis that closes the group opening at `start`, skipping code spans,
// or None when the line doesn't close it.
fn group_end(line: &str, start: usize) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut depth = 0;
    let mut at = start;
    while at < bytes.len() {
        match bytes[at] {
            b'`' => {
                at = code_span_end(line, at);
                continue;
            }
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
        at += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_citation_goes_with_the_space_before_it() {
        assert_eq!(
            strip("Use edition 2024 ([matklad: Title](../AWESOME-HUMANS.md#matklad))."),
            "Use edition 2024."
        );
    }

    #[test]
    fn every_link_in_a_group_goes_and_a_note_with_them() {
        assert_eq!(
            strip(
                "It's fine ([A: B](https://a.example/), [C](https://c.example/)), and so is this ([D: E (F)](https://d.example/), read 2026-11-14; editor's probe)."
            ),
            "It's fine, and so is this."
        );
    }

    #[test]
    fn a_quote_that_ends_its_sentence_keeps_one_full_stop() {
        assert_eq!(
            strip("It says \"spawn a thread.\" ([A: B](https://a.example/)). Next."),
            "It says \"spawn a thread.\" Next."
        );
    }

    #[test]
    fn a_group_that_only_names_diagnostics_stays() {
        let text = "Auto-implemented properties ([IDE0032](https://a.example/)) and indices ([`E0616`](https://b.example/), [E0603](https://c.example/)).";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn a_back_reference_to_an_earlier_citation_goes() {
        assert_eq!(
            strip(
                "It's \"the pragmatic choice\" (the same post). It fails (Cargo Book: SemVer Compatibility, above), and so does this (`ralf-jung`, 2025-12-22, above)."
            ),
            "It's \"the pragmatic choice\". It fails, and so does this."
        );
    }

    #[test]
    fn other_parentheses_without_a_link_stay() {
        let text =
            "Use `Foo(..)` (E0603), as shown above (in the table), or the same way (see below).";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn a_link_in_the_prose_stays() {
        let text = "Read [project-structure.md](project-structure.md#layout), as [Tokio: Bridging](https://tokio.rs/) shows (see [this](https://a.example/)).";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn a_line_of_citations_goes_without_doubling_the_blank_line() {
        assert_eq!(
            strip("| a | b |\n\n([A: B](https://a.example/))\n\nNext."),
            "| a | b |\n\nNext."
        );
    }

    #[test]
    fn code_is_left_alone() {
        let text = "Write `f([x](y))` here.\n\n```rust\nlet a = g([b](c));\n```\n";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn a_group_the_line_never_closes_stays() {
        let text = "Unclosed ([A: B](https://a.example/), and more";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn a_house_block_loses_its_citations_too() {
        assert_eq!(
            strip(
                "/// house | simon-mckenna\n\n**House:** Deny warnings ([A: B](https://a.example/)).\n\n///\n"
            ),
            "/// house | simon-mckenna\n\n**House:** Deny warnings.\n\n///\n"
        );
    }
}
