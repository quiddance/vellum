use vellum::{parse, render};

#[test]
fn blocks_active_content_and_remote_resources() {
    let hostile = r#"<script>alert(1)</script><img src="https://tracker.test/pixel"><svg onload="x()"></svg><iframe src="file:///etc/passwd"></iframe><form action="https://evil.test"><input></form><p style="background:URL('https://tracker.test')" onclick="x()">Hello</p><a href="javascript:alert(1)">bad</a><a href="/relative">relative</a><a href="https://example.com">good</a>"#;
    let output = render(hostile, "", false).unwrap();
    for forbidden in [
        "<script",
        "<img",
        "<iframe",
        "<form",
        "onclick",
        "onload",
        "javascript:",
        "tracker.test",
        "file:///",
        "href=\"/relative",
    ] {
        assert!(!output.contains(forbidden), "retained {forbidden}");
    }
    assert!(output.contains("https://example.com"));
    assert!(output.contains("default-src 'none'"));
}

#[test]
fn parses_mime_and_escapes_plain_text() {
    let m = parse(b"From: Alex <alex@example.com>\r\nSubject: Hello\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n<hello> & welcome").unwrap();
    assert_eq!(m.sender, "Alex");
    assert_eq!(m.subject, "Hello");
    assert!(
        render("", &m.text, false)
            .unwrap()
            .contains("&lt;hello&gt; &amp; welcome")
    );
}

#[test]
fn bounds_rendering_work() {
    assert!(render(&"x".repeat(vellum::MAX_BODY_BYTES + 1), "", false).is_err());
}
#[test]
fn bounds_headers_before_they_reach_inbox_rows() {
    let raw = format!(
        "Subject: {}\r\n\r\nHello",
        "x".repeat(vellum::MAX_HEADER_BYTES + 1)
    );
    assert!(vellum::parse(raw.as_bytes()).is_err());
}
