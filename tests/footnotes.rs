#![cfg(feature = "html")]

use ironmark::{Block, ParseOptions, parse_markdown, render_html, render_markdown, render_text};

fn options() -> ParseOptions {
    ParseOptions {
        enable_footnotes: true,
        ..Default::default()
    }
}

#[test]
fn opt_in_and_reference_order() {
    let input = "[^B] [^a] [^b] [^missing]\n\n[^a]: First definition.\n[^b]: Second definition.\n[^unused]: Unused definition.";
    let default = render_html(input, &ParseOptions::default());
    assert!(default.contains("[^B] [^a] [^b] [^missing]"));
    assert!(!default.contains("data-footnotes"));

    let html = render_html(input, &options());
    assert!(html.contains("href=\"#fn-1\" id=\"fnref-1\""));
    assert!(html.contains("href=\"#fn-2\" id=\"fnref-2\""));
    assert!(html.contains("href=\"#fn-1\" id=\"fnref-1-2\""));
    assert!(html.contains(" [^missing]</p>"));
    assert!(html.contains("<li id=\"fn-1\">\n<p>Second definition."));
    assert!(html.contains("<li id=\"fn-2\">\n<p>First definition."));
    assert!(html.contains("href=\"#fnref-1-2\" class=\"footnote-backref\""));
    assert!(!html.contains("Unused definition."));
}

#[test]
fn multiline_blocks_and_markdown_roundtrip() {
    let input = "A note.[^details]\n\n> Background.\n>\n> [^details]: A **paragraph**.\n>\n>     - A list\n>     - [a link][ref]\n>\n>     ```rust\n>     code();\n>     ```\n\n[ref]: /details\n\nBack to the body.";
    let ast = parse_markdown(input, &options());
    let Block::Document { children } = &ast else {
        panic!("expected a document");
    };
    assert!(matches!(
        children.last(),
        Some(Block::FootnoteDefinition { label, children })
            if label == "details" && children.len() == 3
    ));
    let html = render_html(input, &options());
    assert!(html.contains("Back to the body.</p>\n<section"));
    assert!(html.contains("<p>A <strong>paragraph</strong>.</p>\n<ul>"));
    assert!(html.contains("<li><a href=\"/details\">a link</a></li>"));
    assert!(html.contains("<pre><code class=\"language-rust\">code();\n</code></pre>"));
    assert_eq!(parse_markdown(&render_markdown(&ast), &options()), ast);
}

#[test]
fn notes_can_reference_other_notes_without_looping() {
    let input = "Start[^first]\n\n[^first]: Goes forward[^second]\n[^second]: Goes back[^first]";
    let html = render_html(input, &options());
    assert_eq!(html.matches("<li id=\"fn-").count(), 2);
    assert!(html.contains("href=\"#fn-1\" id=\"fnref-1-2\""));
    assert!(html.contains("href=\"#fnref-1-2\" class=\"footnote-backref\""));
    assert_eq!(
        render_text(input, &options()),
        "Start[1]\n\n[1] Goes forward[2]\n\n[2] Goes back[1]"
    );
}

#[test]
fn literal_contexts_and_first_definition_win() {
    let input = "`[^note]` \\[^note] [nested [^note]](/link) ![alt [^note]](/image)\n\n```\n[^not-a-definition]: code\n```\n\n[^NOTE]: First **note**.\n[^note]: Duplicate note.\n\nReal[^note] [^not-a-definition].";
    let html = render_html(input, &options());
    assert!(html.contains("<code>[^note]</code> [^note]"));
    assert!(html.contains("<a href=\"/link\">nested [^note]</a>"));
    assert!(html.contains("alt=\"alt [^note]\""));
    assert!(html.contains("Real<sup>"));
    assert!(html.contains(" [^not-a-definition].</p>"));
    assert!(html.contains("First <strong>note</strong>."));
    assert!(!html.contains("Duplicate note."));
    assert_eq!(html.matches("data-footnote-ref=").count(), 1);
}

#[test]
fn footnote_content_inherits_safe_options() {
    let opts = ParseOptions {
        disable_raw_html: true,
        ..options()
    };
    let html = render_html("See[^<id>]\n\n[^<id>]: <b>raw</b>", &opts);
    assert!(html.contains("href=\"#fn-1\""));
    assert!(html.contains("&lt;b&gt;raw&lt;/b&gt;"));
    assert!(!html.contains("<id>"));
}

#[cfg(feature = "ansi")]
#[test]
fn ansi_renders_notes_and_numbered_references() {
    let ansi = ironmark::render_ansi_terminal(
        "Text[^note]\n\n[^note]: A **note**.",
        &options(),
        Some(&ironmark::AnsiOptions {
            color: false,
            ..Default::default()
        }),
    );
    assert!(ansi.contains("Text[1]"));
    assert!(ansi.contains("[1]\nA note."));
}
