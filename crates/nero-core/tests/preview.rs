//! The preview of a step's instructions: Markdown rendered to HTML that is safe to show inside the
//! cockpit. Raw HTML is shown as text, scripts and unsafe links never run, and images come only
//! from files next to the runbook, through the caller.

use nero_core::markdown::render_html;

fn no_images(_: &str) -> Option<String> {
    None
}

#[test]
fn lists_tables_and_code_are_rendered() {
    let html = render_html(
        "Check **both**:\n\n- queue\n- disk\n\n| Check | Expected |\n|---|---|\n| Queue | < 100 |\n\n```sql\nSELECT 1;\n```\n\n- [x] done\n- [ ] not yet\n",
        &no_images,
    );
    assert!(html.contains("<strong>both</strong>"), "{html}");
    assert!(html.contains("<li>queue</li>"), "{html}");
    assert!(
        html.contains("<table>") && html.contains("<td>&lt; 100</td>"),
        "{html}"
    );
    assert!(html.contains("SELECT 1;"), "{html}");
    assert!(html.contains("checkbox"), "{html}");
}

#[test]
fn raw_html_is_shown_as_text_never_run() {
    let html = render_html(
        "<script>alert(1)</script>\n\nok <img src=x onerror=alert(2)> <b>bold</b>\n",
        &no_images,
    );
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("<img"), "{html}");
    assert!(!html.contains("<b>"), "{html}");
    assert!(html.contains("&lt;script&gt;"), "{html}");
}

#[test]
fn only_web_and_mail_links_are_kept() {
    let html = render_html(
        "[wiki](https://wiki.example.invalid/x) [bad](javascript:alert(1)) [file](file:///c/x) [mail](mailto:ops@example.invalid)",
        &no_images,
    );
    assert!(
        html.contains("href=\"https://wiki.example.invalid/x\""),
        "{html}"
    );
    assert!(
        html.contains("href=\"mailto:ops@example.invalid\""),
        "{html}"
    );
    assert!(
        !html.contains("javascript:") && !html.contains("file:"),
        "{html}"
    );
    assert!(
        html.contains("bad") && html.contains("file"),
        "the text of a dropped link stays: {html}"
    );
}

#[test]
fn images_come_only_through_the_caller() {
    let resolve =
        |src: &str| (src == "assets/diagram.png").then(|| "data:image/png;base64,AAAA".to_owned());
    let html = render_html(
        "![the diagram](assets/diagram.png) ![remote](https://example.invalid/x.png) ![missing](assets/none.png)",
        &resolve,
    );
    assert!(
        html.contains("<img src=\"data:image/png;base64,AAAA\" alt=\"the diagram\""),
        "{html}"
    );
    assert!(
        !html.contains("example.invalid/x.png"),
        "remote images are not fetched: {html}"
    );
    assert!(
        html.contains("remote") && html.contains("missing"),
        "alt text stays: {html}"
    );
}
