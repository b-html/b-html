mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_attribute() {
    assert_html("<p\n  @class foo", r#"<p class="foo"></p>"#);
    assert_html(
        "<p\n  @class foo\n  @id bar",
        r#"<p class="foo" id="bar"></p>"#,
    );
    // with trailing space
    assert_html("<p\n  @class ", r#"<p class=""></p>"#);
    assert_html(
        "</input\n  @type checkbox\n  @checked",
        r#"<input type="checkbox" checked />"#,
    );
    assert_html("<p\n  @data-foo", "<p data-foo></p>");
}

#[test]
fn test_attribute_errors() {
    assert_error("<p\n    @class foo", 2, 5, "too deep indentation");
    // attribute doesn't have a child
    assert_error(
        "<p\n  @class foo\n    @id bar",
        3,
        5,
        "too deep indentation",
    );
    assert_error("<p\n@class foo", 2, 1, "attribute must have a parent");
    assert_error("<p\n  @ invalid", 2, 3, "invalid attribute");
}
