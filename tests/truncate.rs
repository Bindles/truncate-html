use truncate_html::{truncate_html, truncate_html_words, truncate_with, TruncateOptions};

#[test]
fn short_input_is_returned_unchanged() {
    let html = "<p>Hello <!-- keep --> <strong>world</strong></p>";
    assert_eq!(truncate_html(html, 12, "..."), html);
    assert_eq!(truncate_html_words(html, 12, "..."), html);
    assert_eq!(truncate_html("", 0, "..."), "");
}

#[test]
fn cuts_inside_element_and_closes_open_tags() {
    assert_eq!(
        truncate_html("<p>Hello <strong>world</strong>!</p>", 8, "..."),
        "<p>Hello <strong>wo...</strong></p>"
    );
    assert_eq!(
        truncate_html("<div><p>one two three</p></div>", 6, "…"),
        "<div><p>one tw…</p></div>"
    );
}

#[test]
fn handles_nested_tags_and_multiple_siblings() {
    assert_eq!(
        truncate_html("<ul><li>one</li><li>two</li></ul>", 4, "..."),
        "<ul><li>one</li><li>t...</li></ul>"
    );
    assert_eq!(
        truncate_html("<p>a<em>b<strong>c</strong>d</em>e</p>", 3, "..."),
        "<p>a<em>b<strong>c...</strong></em></p>"
    );
}

#[test]
fn void_and_self_closing_tags_are_not_closed() {
    assert_eq!(
        truncate_html("<p>Hi<br>there<img src=\"x.png\">!", 4, "..."),
        "<p>Hi<br>th...</p>"
    );
    assert_eq!(
        truncate_html("<p>abc<hr/>def</p>", 4, "..."),
        "<p>abc<hr/>d...</p>"
    );
}

#[test]
fn tags_and_attributes_do_not_count_as_visible_text() {
    let html = r#"<a title="a > b" href='x'>Link text</a>"#;
    assert_eq!(
        truncate_html(html, 4, "..."),
        r#"<a title="a > b" href='x'>Link...</a>"#
    );
}

#[test]
fn entities_count_as_one_character_and_are_not_split() {
    assert_eq!(truncate_html("a&amp;b", 2, "..."), "a&amp;...");
    assert_eq!(truncate_html("a&amp;b", 3, "..."), "a&amp;b");
    assert_eq!(
        truncate_html("&eacute;&eacute;&eacute;", 2, "..."),
        "&eacute;&eacute;..."
    );
    assert_eq!(truncate_html("1 &#x1F600; 2", 3, "..."), "1 &#x1F600;...");
}

#[test]
fn unicode_scalars_count_as_single_characters() {
    assert_eq!(
        truncate_html("<p>café 😀 time</p>", 6, "…"),
        "<p>café 😀…</p>"
    );
    assert_eq!(truncate_html("日本語テスト", 3, "..."), "日本語...");
}

#[test]
fn word_boundary_backs_up_to_last_space() {
    assert_eq!(
        truncate_html_words("<p>Hello world again</p>", 8, "..."),
        "<p>Hello...</p>"
    );
    assert_eq!(
        truncate_html_words("<p>one two three</p>", 8, "…"),
        "<p>one two…</p>"
    );
    assert_eq!(
        truncate_html_words("<p>supercalifragilistic</p>", 5, "..."),
        "<p>super...</p>"
    );
}

#[test]
fn word_boundary_does_not_back_up_when_next_char_is_space() {
    assert_eq!(truncate_html_words("one two three", 7, "..."), "one two...");
}

#[test]
fn zero_limit_returns_only_escaped_ellipsis() {
    assert_eq!(truncate_html("<p>hello</p>", 0, "..."), "...");
    assert_eq!(truncate_html("<p>hello</p>", 0, ""), "");
    assert_eq!(truncate_html("<p>hello</p>", 0, "<…>"), "&lt;…&gt;");
}

#[test]
fn options_builder_supports_custom_ellipsis_and_word_boundary() {
    let options = TruncateOptions::new(8).ellipsis("…").word_boundary(true);
    assert_eq!(options.max_chars(), 8);
    assert_eq!(options.ellipsis_text(), "…");
    assert!(options.uses_word_boundary());
    assert_eq!(
        truncate_with("<p>Hello world again</p>", &options),
        "<p>Hello…</p>"
    );
    assert_eq!(TruncateOptions::default().max_chars(), usize::MAX);
}

#[test]
fn comments_and_script_style_blocks_are_dropped_on_truncation() {
    let html = "<p>Hi<!-- hidden --> <script>alert('x')</script><style>p{}</style>there</p>";
    assert_eq!(truncate_html(html, 4, "..."), "<p>Hi t...</p>");
    assert_eq!(
        truncate_html("<p>Hi<script>var x = 1;</script>!", 2, "..."),
        "<p>Hi...</p>"
    );
    assert_eq!(
        truncate_html("<p>Hi<script>var x = 1;</script>!</p>", 3, "..."),
        "<p>Hi<script>var x = 1;</script>!</p>"
    );
    assert_eq!(
        truncate_html("<script>never closed <p>x", 3, "..."),
        "<script>never closed <p>x"
    );
}

#[test]
fn unbalanced_closing_tags_are_ignored_for_closing_stack() {
    assert_eq!(
        truncate_html("</div><p>hello world</p>", 5, "..."),
        "</div><p>hello...</p>"
    );
    assert_eq!(truncate_html("</div>Hi", 1, "..."), "</div>H...");
}

#[test]
fn doctypes_are_not_counted_or_closed() {
    assert_eq!(
        truncate_html("<!DOCTYPE html><html><body>Hello</body></html>", 3, "..."),
        "<!DOCTYPE html><html><body>Hel...</body></html>"
    );
}

#[test]
fn malformed_unterminated_tag_stays_safe_and_short() {
    assert_eq!(truncate_html("abc <b", 2, "..."), "ab...");
    assert_eq!(truncate_html("abc <b", 10, "..."), "abc <b");
}

#[test]
fn unclosed_comment_is_invisible_and_does_not_crash() {
    let html = "<p>Hi<!-- never closed";
    assert_eq!(truncate_html(html, 4, "..."), html);
    assert_eq!(truncate_html(html, 1, "..."), "<p>H...</p>");
    let leading = "<!-- closed? -->visible";
    assert_eq!(truncate_html(leading, 3, "..."), "vis...");
}

#[test]
fn zero_limit_drops_leading_doctype() {
    assert_eq!(
        truncate_html("<!DOCTYPE html><p>Hello</p>", 0, "..."),
        "..."
    );
}

#[test]
fn word_boundary_handles_entities_and_trailing_whitespace() {
    assert_eq!(
        truncate_html_words("<p>Hello   world</p>", 8, "..."),
        "<p>Hello...</p>"
    );
    assert_eq!(
        truncate_html_words("<p>a&amp;b c</p>", 4, "..."),
        "<p>a&amp;b...</p>"
    );
    assert_eq!(
        truncate_html_words("<p>a&amp;b c</p>", 2, "..."),
        "<p>a&amp;...</p>"
    );
}

#[test]
fn misnested_closing_tag_closes_inner_open_tags() {
    assert_eq!(
        truncate_html("<div><b><i>abc</b>def</div>", 5, "..."),
        "<div><b><i>abc</b>de...</div>"
    );
}
