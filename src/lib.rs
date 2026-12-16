#![forbid(unsafe_code)]
//! HTML-aware truncation shaped like the
//! [`truncate_html`](https://github.com/ianheggie/truncate_html) gem.
//!
//! [`truncate_html`] keeps markup and cuts only visible text. Tags are never
//! split, HTML entities count as one visible character, and every tag left
//! open at the cut point is closed in reverse order. [`truncate_html_words`]
//! moves the cut back to the last whitespace so it does not leave a partial
//! word. [`truncate_with`] takes a [`TruncateOptions`] builder when you need
//! both controls or a custom ellipsis.
//!
//! ```
//! use truncate_html::{truncate_html, truncate_html_words};
//!
//! assert_eq!(
//!     truncate_html("<p>Hello <strong>world</strong>!</p>", 8, "..."),
//!     "<p>Hello <strong>wo...</strong></p>"
//! );
//! assert_eq!(
//!     truncate_html_words("<p>Hello world again</p>", 8, "..."),
//!     "<p>Hello...</p>"
//! );
//! ```
//!
//! # Limits
//!
//! - The tokenizer expects well-formed HTML. It handles quoted tag attributes,
//!   comments, void elements and self-closing tags, but it does not build a DOM
//!   and does not repair malformed nesting or optional end tags.
//! - Comments and `<script>` / `<style>` blocks are dropped when truncation
//!   happens. If the whole input fits, it is returned unchanged.
//! - Visible length counts Unicode scalar values after entities are kept
//!   together as one unit. The ellipsis is added after the limit, so the result
//!   can be longer than `max_chars` visible characters.
//! - Word-boundary truncation backs up to the last whitespace in the kept text
//!   and drops that whitespace. If no whitespace exists, it keeps the hard cut.
//! - No CSS, DOM serialization or HTML entity validation is performed.

/// Options for [`truncate_with`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TruncateOptions {
    max_chars: usize,
    ellipsis: String,
    word_boundary: bool,
}

impl TruncateOptions {
    /// Create options with a visible-character limit and `...` ellipsis.
    pub fn new(max_chars: usize) -> Self {
        Self {
            max_chars,
            ellipsis: "...".to_string(),
            word_boundary: false,
        }
    }

    /// Set the text appended when the input is cut.
    ///
    /// The ellipsis is treated as text and escaped before it is inserted, so
    /// characters such as `<` cannot break the markup. An empty ellipsis adds
    /// nothing.
    pub fn ellipsis(mut self, ellipsis: impl Into<String>) -> Self {
        self.ellipsis = ellipsis.into();
        self
    }

    /// Enable or disable backing up to the last whitespace before the cut.
    pub fn word_boundary(mut self, enabled: bool) -> Self {
        self.word_boundary = enabled;
        self
    }

    /// The configured visible-character limit.
    pub fn max_chars(&self) -> usize {
        self.max_chars
    }

    /// The configured ellipsis text.
    pub fn ellipsis_text(&self) -> &str {
        &self.ellipsis
    }

    /// Whether word-boundary truncation is enabled.
    pub fn uses_word_boundary(&self) -> bool {
        self.word_boundary
    }
}

impl Default for TruncateOptions {
    fn default() -> Self {
        Self::new(usize::MAX)
    }
}

/// Truncate HTML at `max_chars` visible characters and append `ellipsis`.
///
/// Tags and comments do not count; entities count as one character. Open tags
/// at the cut are closed in reverse order.
///
/// ```
/// assert_eq!(
///     truncate_html::truncate_html("<p>Hi <em>there</em>!</p>", 4, "…"),
///     "<p>Hi <em>t…</em></p>"
/// );
/// ```
pub fn truncate_html(input: &str, max_chars: usize, ellipsis: &str) -> String {
    truncate_with(
        input,
        &TruncateOptions::new(max_chars).ellipsis(ellipsis.to_string()),
    )
}

/// Truncate HTML at a word boundary within `max_chars` visible characters.
///
/// When the cut lands inside a word, the text backs up to the last whitespace
/// in the kept text. If there is no whitespace, the hard cut is kept.
///
/// ```
/// assert_eq!(
///     truncate_html::truncate_html_words("<p>one two three</p>", 8, "…"),
///     "<p>one two…</p>"
/// );
/// ```
pub fn truncate_html_words(input: &str, max_chars: usize, ellipsis: &str) -> String {
    truncate_with(
        input,
        &TruncateOptions::new(max_chars)
            .ellipsis(ellipsis.to_string())
            .word_boundary(true),
    )
}

/// Truncate HTML with explicit options.
///
/// ```
/// use truncate_html::{truncate_with, TruncateOptions};
///
/// let options = TruncateOptions::new(8)
///     .ellipsis("…")
///     .word_boundary(true);
/// assert_eq!(
///     truncate_with("<p>Hello world again</p>", &options),
///     "<p>Hello…</p>"
/// );
/// ```
pub fn truncate_with(input: &str, options: &TruncateOptions) -> String {
    let pieces = tokenize(input);
    let units: Vec<bool> = pieces
        .iter()
        .filter_map(|piece| match piece {
            Piece::Text { whitespace, .. } => Some(*whitespace),
            Piece::Tag { .. } => None,
        })
        .collect();

    if units.len() <= options.max_chars {
        return input.to_string();
    }

    let mut cut = options.max_chars;
    if options.word_boundary {
        if cut > 0 && cut < units.len() && !units[cut - 1] && !units[cut] {
            if let Some(position) = units[..cut].iter().rposition(|whitespace| *whitespace) {
                cut = position;
            }
        }
        while cut > 0 && units[cut - 1] {
            cut -= 1;
        }
    }

    let mut out = String::new();
    let mut stack: Vec<String> = Vec::new();
    let mut used = 0;

    for piece in &pieces {
        if used >= cut {
            break;
        }
        match piece {
            Piece::Tag {
                raw,
                name,
                closing,
                void,
            } => {
                out.push_str(raw);
                if !name.is_empty() {
                    if *closing {
                        if let Some(position) = stack.iter().rposition(|open| open == name) {
                            stack.truncate(position);
                        }
                    } else if !*void {
                        stack.push(name.clone());
                    }
                }
            }
            Piece::Text { raw, .. } => {
                out.push_str(raw);
                used += 1;
            }
        }
    }

    out.push_str(&escape_text(&options.ellipsis));
    for name in stack.iter().rev() {
        out.push_str("</");
        out.push_str(name);
        out.push('>');
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text {
        raw: String,
        whitespace: bool,
    },
    Tag {
        raw: String,
        name: String,
        closing: bool,
        void: bool,
    },
}

fn tokenize(input: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let bytes = input.as_bytes();
    let mut index = 0;

    while index < input.len() {
        if bytes[index] == b'<' {
            if input[index..].starts_with("<!--") {
                if let Some(end) = input[index + 4..].find("-->") {
                    index += 4 + end + 3;
                } else {
                    index = input.len();
                }
                continue;
            }
            if let Some((end, raw)) = scan_tag(input, index) {
                let inner = &raw[1..raw.len() - 1];
                let trimmed = inner.trim();
                if trimmed.starts_with('!') || trimmed.starts_with('?') {
                    pieces.push(Piece::Tag {
                        raw,
                        name: String::new(),
                        closing: false,
                        void: true,
                    });
                    index = end;
                    continue;
                }
                let closing = trimmed.starts_with('/');
                let after_slash = if closing {
                    trimmed[1..].trim_start()
                } else {
                    trimmed
                };
                let name_len = after_slash
                    .bytes()
                    .take_while(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b':' | b'_')
                    })
                    .count();
                if name_len == 0 {
                    push_text_char(&mut pieces, '<');
                    index += 1;
                    continue;
                }
                let name = after_slash[..name_len].to_ascii_lowercase();
                let self_closing = trimmed.ends_with('/');
                if !closing && !self_closing && matches!(name.as_str(), "script" | "style") {
                    if let Some(relative) = find_closing_tag(&input[end..], &name) {
                        let close_start = end + relative;
                        if let Some((close_end, _)) = scan_tag(input, close_start) {
                            index = close_end;
                        } else {
                            index = input.len();
                        }
                    } else {
                        index = input.len();
                    }
                    continue;
                }
                let void = self_closing || is_void(&name);
                pieces.push(Piece::Tag {
                    raw,
                    name,
                    closing,
                    void,
                });
                index = end;
                continue;
            }
            push_text_char(&mut pieces, '<');
            index += 1;
            continue;
        }

        if bytes[index] == b'&' {
            if let Some(length) = entity_len(&input[index..]) {
                pieces.push(Piece::Text {
                    raw: input[index..index + length].to_string(),
                    whitespace: false,
                });
                index += length;
                continue;
            }
        }

        if let Some(ch) = input[index..].chars().next() {
            pieces.push(Piece::Text {
                raw: ch.to_string(),
                whitespace: ch.is_whitespace(),
            });
            index += ch.len_utf8();
        } else {
            break;
        }
    }
    pieces
}

fn push_text_char(pieces: &mut Vec<Piece>, ch: char) {
    pieces.push(Piece::Text {
        raw: ch.to_string(),
        whitespace: ch.is_whitespace(),
    });
}

fn scan_tag(input: &str, start: usize) -> Option<(usize, String)> {
    let bytes = input.as_bytes();
    let mut index = start + 1;
    let mut quote: Option<u8> = None;
    while index < bytes.len() {
        let byte = bytes[index];
        match quote {
            Some(active) => {
                if byte == active {
                    quote = None;
                }
            }
            None => match byte {
                b'\'' | b'"' => quote = Some(byte),
                b'>' => return Some((index + 1, input[start..=index].to_string())),
                _ => {}
            },
        }
        index += 1;
    }
    None
}

fn find_closing_tag(tail: &str, name: &str) -> Option<usize> {
    let lower = tail.to_ascii_lowercase();
    let needle = format!("</{name}");
    let mut from = 0;
    while let Some(found) = lower[from..].find(&needle) {
        let absolute = from + found;
        let after = absolute + needle.len();
        if let Some(byte) = lower.as_bytes().get(after) {
            if matches!(byte, b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r') {
                return Some(absolute);
            }
        }
        from = absolute + 2;
    }
    None
}

fn entity_len(input: &str) -> Option<usize> {
    let bytes = input.as_bytes();
    if bytes.first() != Some(&b'&') {
        return None;
    }
    let mut cursor = 1;
    if bytes.get(1) == Some(&b'#') {
        cursor = 2;
        let hex = matches!(bytes.get(cursor), Some(b'x' | b'X'));
        if hex {
            cursor += 1;
        }
        let start = cursor;
        while cursor < 40 {
            let Some(byte) = bytes.get(cursor) else {
                break;
            };
            let valid = if hex {
                byte.is_ascii_hexdigit()
            } else {
                byte.is_ascii_digit()
            };
            if !valid {
                break;
            }
            cursor += 1;
        }
        if cursor == start || bytes.get(cursor) != Some(&b';') {
            return None;
        }
        return Some(cursor + 1);
    }
    while cursor < 40 {
        match bytes.get(cursor) {
            Some(byte) if byte.is_ascii_alphanumeric() => cursor += 1,
            _ => break,
        }
    }
    if cursor > 1 && bytes.get(cursor) == Some(&b';') {
        Some(cursor + 1)
    } else {
        None
    }
}

fn is_void(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn escape_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
    out
}
