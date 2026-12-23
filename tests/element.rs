mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_element() {
    assert_html("<p", "<p></p>");
    assert_html("<p\n<p", "<p></p><p></p>");
    assert_html("<p\n  <p", "<p><p></p></p>");
    assert_html("<p\n  <p\n  <p", "<p><p></p><p></p></p>");
}

#[test]
fn test_element_errors() {
    assert_error("<p\n    <p", 2, 5, "too deep indentation");
    assert_error("<p\n  < p", 2, 3, "invalid element");
}
