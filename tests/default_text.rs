mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_default_text() {
    assert_html("\n", "");
    assert_html("text", "text");
    assert_html("line1\nline2", "line1line2");
    assert_html("<p\n  text", "<p>text</p>");
    assert_html("<p\n  line1\n  line2", "<p>line1line2</p>");
    assert_html("<p\n  line1\n  \n  line3", "<p>line1line3</p>");
}

#[test]
fn test_default_text_errors() {
    assert_error("line1\n    line2", 2, 5, "too deep indentation");
    assert_error("line1\n  line2", 2, 3, "text must not have a child");
}
