mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_comment() {
    assert_html("<!--xyz", "<!--xyz-->");
}

#[test]
fn test_comment_errors() {
    assert_error("<!--xyz\n    <!--xyz", 2, 5, "too deep indentation");
    assert_error("<!--xyz\n  <!--xyz", 2, 3, "comment must not have a child");
}
