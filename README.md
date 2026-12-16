# truncate-html

[![CI](https://github.com/Bindles/truncate-html/actions/workflows/ci.yml/badge.svg)](https://github.com/Bindles/truncate-html/actions/workflows/ci.yml)

HTML-aware text truncation for Rust, shaped like the [`truncate_html`](https://github.com/ianheggie/truncate_html) gem. Cut only visible text, never split a tag or entity, and close every open tag at the cut point.

**Ports:** the `truncate_html` gem.

Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

[port-repo]: https://github.com/Bindles/truncate-html
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/truncate-html
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/truncate-html-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports

## Install

Not on crates.io yet. Use a git dependency:

```toml
[dependencies]
truncate-html = { git = "https://github.com/Bindles/truncate-html" }
```

Dependencies: none.

## Quick start

```rust
use truncate_html::{truncate_html, truncate_html_words, truncate_with, TruncateOptions};

// Hard cut after 8 visible characters; open tags are closed.
assert_eq!(
    truncate_html("<p>Hello <strong>world</strong>!</p>", 8, "..."),
    "<p>Hello <strong>wo...</strong></p>"
);

// Back up to the last whitespace so no partial word is left.
assert_eq!(
    truncate_html_words("<p>Hello world again</p>", 8, "..."),
    "<p>Hello...</p>"
);

// Configure both controls with a builder.
let options = TruncateOptions::new(8).ellipsis("…").word_boundary(true);
assert_eq!(truncate_with("<p>Hello world again</p>", &options), "<p>Hello…</p>");
```

## API

| Item | Behaviour |
|---|---|
| `truncate_html(input, max_chars, ellipsis)` | Keep up to `max_chars` visible characters, append `ellipsis`, close open tags. |
| `truncate_html_words(input, max_chars, ellipsis)` | Same, but back up to the last whitespace when the cut lands inside a word. |
| `truncate_with(input, &options)` | Apply a `TruncateOptions` value. |
| `TruncateOptions::new(n)` | Options with `...` ellipsis and word boundary off. |
| `.ellipsis(text)` / `.word_boundary(bool)` | Builder setters. Getters: `max_chars`, `ellipsis_text`, `uses_word_boundary`. |
| `TruncateOptions::default()` | Limit `usize::MAX`, `...` ellipsis, no word boundary. |

## Behaviour notes

- **Visible characters** are Unicode scalar values in text nodes. Tags, comments, declarations and tag attributes do not count. Anything shaped like an entity (`&name;`, `&#123;` or `&#x1F600;`) counts as one unit and is copied whole, never split; entity names and code points are not validated or decoded.
- **Tags are never split.** The tokenizer scans quoted attributes, so `>` inside a quoted attribute does not end a tag. Text inside `<script>` and `<style>` blocks is skipped with the block.
- **Balanced output.** Every non-void opening tag still open at the cut is closed in reverse order, using lowercase names. A closing tag closes its matching open tag and any unclosed tags above it. Void elements (`area`, `base`, `br`, `col`, `embed`, `hr`, `img`, `input`, `link`, `meta`, `param`, `source`, `track`, `wbr`) and self-closing tags such as `<hr/>` are never closed again.
- **Comments and raw blocks.** HTML comments are removed, and `<script>` / `<style>` blocks are removed, but only when truncation happens. If the input fits within `max_chars`, it is returned unchanged, comments included. An unterminated comment or raw block swallows the rest of the input and contributes no visible characters; an unclosed raw block therefore leaves the whole input unchanged.
- **Word boundary.** When the next kept character is inside a word, the cut moves back to the last whitespace in the kept text. Kept trailing whitespace is dropped. If no whitespace exists before the cut, the hard cut is kept. Punctuation is treated like any non-whitespace character.
- **Ellipsis.** The ellipsis is appended after the visible limit and is not counted toward `max_chars`. It is escaped as text (`&`, `<`, `>` become entities) so an ellipsis cannot inject tags. An empty ellipsis adds nothing.
- **Zero limit.** `max_chars = 0` returns only the escaped ellipsis, with no wrapper tags. The cut happens before every piece, so even a leading doctype or processing instruction is dropped.
- **Doctype and processing instructions** before a non-zero cut are preserved, count zero visible characters, and never go on the closing stack.
- **Allocation behaviour.** Tokenization borrows slices from the input, so text units, entities and tag names do not allocate. The public wrappers call one internal truncation routine and do not build an options value. Closing tags are found with a case-insensitive byte scan instead of lowercasing the remaining input.

## Divergences and limits

- The tokenizer assumes well-formed HTML. It does not build a DOM, repair misnested tags, infer optional end tags (`<li>`, `<p>`) or decode entities. A malformed/unterminated tag is treated as text characters, and a stray closing tag is copied without changing the stack.
- Script and style blocks are dropped when truncation happens, not rendered or serialized. If you need scripts preserved, extract them before calling this crate.
- Limits count Unicode scalar values, not user-perceived grapheme clusters. Combining marks and ZWJ emoji count as separate characters, and the crate does not measure rendered width.
- No byte-size limit, no CSS-aware truncation, no HTML sanitization and no DOM serializer. Do not use it as a sanitizer for untrusted HTML.
- The ellipsis length is not included in `max_chars`; subtract its length yourself when the result must fit a fixed column.
- Only the listed controls exist; the Ruby gem's Rails helper, view integration and extra configuration options are not ported.

## Tests

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

The suite covers short inputs, nested tags, siblings, void and self-closing tags, quoted attributes, entities, Unicode, word boundaries and trailing whitespace, zero limits with doctypes, custom ellipsis escaping, comments and unterminated comments, script/style blocks, doctypes, malformed tags and stray closing tags.

## License

MIT. See [LICENSE](LICENSE).
