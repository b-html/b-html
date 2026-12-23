mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_new_line_text() {
    assert_html("|text", "\ntext");
    assert_html("|line1\n|line2", "\nline1\nline2");
    assert_html("<p\n  |text", "<p>\ntext</p>");
    assert_html("<p\n  |line1\n  |line2", "<p>\nline1\nline2</p>");
    assert_html("<p\n  |line1\n  |\n  |line3", "<p>\nline1\n\nline3</p>");
    // escape attribute
    assert_html("|@text", "\n@text");
    // escape element
    assert_html("|<text", "\n<text");
    // escape text
    assert_html("|>text", "\n>text");
}

#[test]
fn test_new_line_text_errors() {
    assert_error("|line1\n    |line2", 2, 5, "too deep indentation");
    assert_error(
        "|line1\n  |line2",
        2,
        3,
        "new line text must not have a child",
    );
}
