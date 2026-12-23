//! Edge cases not covered by the original tests.
//!
//! The expected values are the actual output of b-html v0.9.0.

mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_attribute_of_non_element_is_ignored() {
    assert_html("<p\n  text\n    @class foo", "<p>text</p>");
    assert_html("<!--x\n  @class foo", "<!--x-->");
    // an attribute of the root
    assert_html("  @class foo\n<p", "<p></p>");
}

#[test]
fn test_attribute_after_child() {
    assert_html(
        "<p\n  <a\n    @class foo\n  <b",
        r#"<p><a class="foo"></a><b></b></p>"#,
    );
    assert_error(
        "<p\n  <a\n  @class foo",
        3,
        3,
        "attribute must have a parent",
    );
}

#[test]
fn test_dedent() {
    assert_html("  <p\n<a", "<p></p><a></a>");
    assert_html("<p\n  <a\n    <b\n<c", "<p><a><b></b></a></p><c></c>");
}

#[test]
fn test_odd_indentation_is_text() {
    assert_html(" <p", " <p");
}

#[test]
fn test_fall_through_to_element() {
    assert_html("</", "</><//>");
    assert_html("<!doctype", "<!doctype></!doctype>");
}
