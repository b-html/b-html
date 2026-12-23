mod common;

use common::assert_error;
use common::assert_html;

#[test]
fn test_empty_element() {
    assert_html("</img", "<img />");
    assert_html(
        "</img\n  @src /images/sample.png",
        r#"<img src="/images/sample.png" />"#,
    );
    assert_html(
        "</img\n  @alt sample\n  @src /images/sample.png",
        r#"<img alt="sample" src="/images/sample.png" />"#,
    );
}

#[test]
fn test_empty_element_errors() {
    assert_error("</img\n    </img", 2, 5, "too deep indentation");
    assert_error(
        "</img\n  </img",
        2,
        3,
        "empty element must not have a child",
    );
}
