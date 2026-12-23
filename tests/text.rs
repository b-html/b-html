mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_text() {
    assert_html(">text", "text");
    assert_html(">line1\n>line2", "line1line2");
    assert_html("<p\n  >text", "<p>text</p>");
    assert_html("<p\n  >line1\n  >line2", "<p>line1line2</p>");
    assert_html("<p\n  >line1\n  >\n  >line3", "<p>line1line3</p>");
    // escape attribute
    assert_html(">@text", "@text");
    // escape element
    assert_html("><text", "<text");
    // escape text
    assert_html(">>text", ">text");
}

#[test]
fn test_text_errors() {
    assert_error(">line1\n    >line2", 2, 5, "too deep indentation");
    assert_error(">line1\n  >line2", 2, 3, "text must not have a child");
}
