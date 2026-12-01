//! Writing posts: Markdown in, post-shaped text out, cut into a thread.
//!
//! No network here has formatting, so `**bold**` and `*italic*` become the
//! Unicode mathematical letters that read as bold and italic everywhere
//! text is rendered (and, fairly, nowhere a screen reader is happy — the
//! composer says so). Headings, lists and links are flattened to what
//! survives. A `---` line is a thread break; anything longer than the
//! network's limit is cut at a paragraph, then a sentence, then a word.
//!
//! The count is the network's own rule. X's: URLs weigh 23 whatever their
//! length, most characters weigh one, and everything outside the Latin,
//! Greek, Cyrillic, Hebrew and Arabic blocks — CJK, emoji — weighs two.
//! Bluesky's: 300 graphemes, a URL counted as typed.

use serde::Serialize;
use unicode_segmentation::UnicodeSegmentation;

use crate::error::{AppError, Result};
use crate::network::Network;

const URL_WEIGHT: usize = 23;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub text: String,
    pub count: usize,
    /// Whether the site would link something in it — a post with a URL is
    /// billed differently through X's API, which the Write panel says.
    pub has_link: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Prepared {
    pub network: Network,
    pub parts: Vec<Part>,
    pub limit: usize,
    /// How many parts the network takes in one go; more is refused.
    pub max_parts: usize,
}

/// Where a URL starts and ends in a run of text. X links anything that
/// looks like `scheme://host` or a bare `domain.tld/...` standing on its own
/// between spaces (an email address is not a link), and weighs it 23.
fn url_spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut cursor = 0;
    while cursor < text.len() {
        let rest = &text[cursor..];
        let Some(offset) = rest.find(|c: char| !c.is_whitespace()) else {
            break;
        };
        let start = cursor + offset;
        let run_end = text[start..]
            .find(char::is_whitespace)
            .map_or(text.len(), |o| start + o);
        let run = &text[start..run_end];
        let opened = run.len() - run.trim_start_matches(['(', '[']).len();
        let closed = run.len()
            - run
                .trim_end_matches([')', ']', '.', ',', '!', '?', ';', ':'])
                .len();
        if looks_like_url(&run[opened..]) {
            spans.push((start + opened, run_end - closed));
        }
        cursor = run_end;
    }
    spans
}

fn looks_like_url(run: &str) -> bool {
    let run = run.trim_end_matches(['.', ',', ')', '!', '?', ';', ':']);
    if let Some(rest) = run
        .strip_prefix("https://")
        .or_else(|| run.strip_prefix("http://"))
    {
        return rest.contains('.') && !rest.starts_with('.');
    }
    // bare domain: letters/digits/dashes, a dot, a 2+ letter tld, then maybe a path
    let host_end = run.find('/').unwrap_or(run.len());
    let host = &run[..host_end];
    let mut labels = host.rsplit('.');
    let Some(tld) = labels.next() else {
        return false;
    };
    let label_ok = |label: &str| {
        !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    tld.len() >= 2
        && tld.chars().all(|c| c.is_ascii_alphabetic())
        && labels.clone().count() >= 1
        && labels.all(label_ok)
        && !host.starts_with('@')
}

/// An emoji — however many code points it takes, a family or a flag or a
/// keycap — weighs two as a whole. A zero-width joiner alone does not make
/// one: Indic scripts use it to shape a conjunct, and X counts those by code
/// point.
fn is_emoji(grapheme: &str) -> bool {
    grapheme
        .chars()
        .any(|c| matches!(c as u32, 0xFE0F | 0x20E3 | 0x1F000..=0x1FAFF))
}

/// X weighs code points, not what a reader sees as one letter: Devanagari's
/// "स्ते" is four. Everything in the light ranges weighs one, the rest two.
fn weight(grapheme: &str) -> usize {
    if is_emoji(grapheme) {
        return 2;
    }
    grapheme
        .chars()
        .map(|c| {
            let light = matches!(c as u32, 0..=4351 | 8192..=8205 | 8208..=8223 | 8242..=8247);
            if light { 1 } else { 2 }
        })
        .sum()
}

/// X's weighted length.
fn weighted(text: &str) -> usize {
    let spans = url_spans(text);
    let mut total = 0;
    let mut cursor = 0;
    for (start, end) in spans {
        total += text[cursor..start]
            .graphemes(true)
            .map(weight)
            .sum::<usize>();
        total += URL_WEIGHT;
        cursor = end;
    }
    total + text[cursor..].graphemes(true).map(weight).sum::<usize>()
}

/// How long a text is by the network's own rule.
pub fn count(network: Network, text: &str) -> usize {
    match network {
        Network::X => weighted(text),
        Network::Bluesky | Network::Threads | Network::Instagram => text.graphemes(true).count(),
    }
}

// ─── Styling ────────────────────────────────────────────────────────────────

fn style_char(c: char, bold: bool, italic: bool) -> String {
    let (upper, lower, digit): (u32, u32, Option<u32>) = match (bold, italic) {
        (true, true) => (0x1D63C, 0x1D656, None),
        (true, false) => (0x1D5D4, 0x1D5EE, Some(0x1D7EC)),
        (false, true) => (0x1D608, 0x1D622, None),
        (false, false) => return c.to_string(),
    };
    let mapped = match c {
        'A'..='Z' => char::from_u32(upper + (c as u32 - 'A' as u32)),
        'a'..='z' => char::from_u32(lower + (c as u32 - 'a' as u32)),
        '0'..='9' => digit.and_then(|base| char::from_u32(base + (c as u32 - '0' as u32))),
        _ => None,
    };
    mapped.unwrap_or(c).to_string()
}

fn mono_char(c: char) -> String {
    let mapped = match c {
        'A'..='Z' => char::from_u32(0x1D670 + (c as u32 - 'A' as u32)),
        'a'..='z' => char::from_u32(0x1D68A + (c as u32 - 'a' as u32)),
        '0'..='9' => char::from_u32(0x1D7F6 + (c as u32 - '0' as u32)),
        _ => None,
    };
    mapped.unwrap_or(c).to_string()
}

/// Inline Markdown on one line: `**b**`, `*i*`, `_i_`, `` `code` ``, `[t](u)`.
fn inline(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut bold = false;
    let mut italic = false;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '`'
            && let Some(close) = chars[i + 1..].iter().position(|&x| x == '`')
        {
            for &ch in &chars[i + 1..i + 1 + close] {
                out.push_str(&mono_char(ch));
            }
            i += close + 2;
            continue;
        }
        if c == '['
            && let Some(mid) = chars[i..].iter().position(|&x| x == ']')
            && chars.get(i + mid + 1) == Some(&'(')
            && let Some(end) = chars[i + mid + 1..].iter().position(|&x| x == ')')
        {
            let label: String = chars[i + 1..i + mid].iter().collect();
            let url: String = chars[i + mid + 2..i + mid + 1 + end].iter().collect();
            out.push_str(&label);
            out.push(' ');
            out.push_str(&url);
            i += mid + end + 2;
            continue;
        }
        if c == '*' && next == Some('*') {
            bold = !bold;
            i += 2;
            continue;
        }
        if (c == '*' || c == '_') && boundary_ok(&chars, i, c, italic) {
            italic = !italic;
            i += 1;
            continue;
        }
        out.push_str(&style_char(c, bold, italic));
        i += 1;
    }
    out
}

/// A lone `*` or `_` marks italics only when it opens against a letter or,
/// with italics on, closes before a non-letter — `snake_case_names` must
/// stay as typed.
fn boundary_ok(chars: &[char], i: usize, marker: char, italic: bool) -> bool {
    let prev = i.checked_sub(1).and_then(|p| chars.get(p)).copied();
    let next = chars.get(i + 1).copied();
    if italic {
        return next.is_none_or(|n| !n.is_alphanumeric());
    }
    next.is_some_and(|n| !n.is_whitespace() && n != marker)
        && prev.is_none_or(|p| !p.is_alphanumeric())
}

/// Block-level Markdown to plain lines; `---` becomes a thread break marker.
pub fn render(markdown: &str) -> String {
    let mut out = Vec::new();
    for raw in markdown.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed == "---" || trimmed == "***" {
            out.push("\u{1}".to_string());
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix('#') {
            let text = heading.trim_start_matches('#').trim();
            out.push(inline(&format!("**{text}**")));
            continue;
        }
        if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            out.push(format!("• {}", inline(item)));
            continue;
        }
        if let Some(quote) = trimmed.strip_prefix("> ") {
            out.push(format!("“{}”", inline(quote)));
            continue;
        }
        out.push(inline(line));
    }
    out.join("\n")
}

/// Whether one post fits: its count within `limit`, and within the network's
/// byte ceiling where it has one.
pub fn fits(network: Network, text: &str, limit: usize) -> bool {
    count(network, text) <= limit && network.max_part_bytes().is_none_or(|max| text.len() <= max)
}

/// Cuts rendered text into parts under the limit, counted the network's way.
pub fn split(network: Network, rendered: &str, limit: usize) -> Vec<String> {
    let mut parts = Vec::new();
    for block in rendered.split('\u{1}') {
        let block = block.trim_matches('\n');
        if block.trim().is_empty() {
            continue;
        }
        let mut current = String::new();
        for piece in pieces(block) {
            let candidate = if current.is_empty() {
                piece.clone()
            } else {
                format!("{current}{piece}")
            };
            if fits(network, candidate.trim(), limit) {
                current = candidate;
                continue;
            }
            if !current.trim().is_empty() {
                parts.push(current.trim().to_string());
            }
            current = piece.trim_start().to_string();
            // A single piece over the limit is cut at words, then hard.
            while !fits(network, &current, limit) {
                let cut = cut_point(network, &current, limit);
                parts.push(current[..cut].trim().to_string());
                current = current[cut..].trim_start().to_string();
            }
        }
        if !current.trim().is_empty() {
            parts.push(current.trim().to_string());
        }
    }
    parts
}

/// Paragraphs, then sentences, each with its trailing separator kept.
fn pieces(block: &str) -> Vec<String> {
    let mut out = Vec::new();
    for paragraph in block.split_inclusive("\n\n") {
        let mut start = 0;
        let bytes: Vec<(usize, char)> = paragraph.char_indices().collect();
        for (n, &(_, c)) in bytes.iter().enumerate() {
            let ends_sentence = matches!(c, '.' | '!' | '?' | '\n')
                && bytes
                    .get(n + 1)
                    .is_none_or(|&(_, next)| next.is_whitespace());
            if ends_sentence {
                let end = bytes.get(n + 1).map_or(paragraph.len(), |&(j, _)| j);
                out.push(paragraph[start..end].to_string());
                start = end;
            }
        }
        if start < paragraph.len() {
            out.push(paragraph[start..].to_string());
        }
    }
    out
}

fn cut_point(network: Network, text: &str, limit: usize) -> usize {
    let mut last_space = None;
    let mut last_ok = 0;
    for (i, grapheme) in text.grapheme_indices(true) {
        if !fits(network, &text[..i + grapheme.len()], limit) {
            break;
        }
        last_ok = i + grapheme.len();
        if grapheme.chars().all(char::is_whitespace) {
            last_space = Some(i);
        }
    }
    match last_space {
        Some(space) if space > 0 => space,
        _ => last_ok.max(1),
    }
}

/// The thread as `network` would take it, or why it cannot: Meta's
/// composers are not driven from here.
pub fn prepare(network: Network, markdown: &str) -> Result<Prepared> {
    let (Some(limit), Some(max_parts)) = (network.compose_limit(), network.max_parts()) else {
        return Err(AppError::InvalidInput(format!(
            "Twister does not post to {}. Use its own composer.",
            network.name()
        )));
    };
    let parts = split(network, &render(markdown), limit)
        .into_iter()
        .map(|text| Part {
            count: count(network, &text),
            has_link: !url_spans(&text).is_empty(),
            text,
        })
        .collect();
    Ok(Prepared {
        network,
        parts,
        limit,
        max_parts,
    })
}
