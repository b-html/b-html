mod common;

use common::assert_html;

#[test]
fn test_index() {
    let source = r#"<!doctype html
<html
  <head
    </meta
      @charset UTF-8
    <title
      b-html example
  <body
    <!--comment example
    <p
      Hello, b-html!
      <a
        @href https://github.com/bouzuya
        >@bouzuya
"#;
    assert_html(
        source,
        r#"<!DOCTYPE html><html><head><meta charset="UTF-8" /><title>b-html example</title></head><body><!--comment example--><p>Hello, b-html!<a href="https://github.com/bouzuya">@bouzuya</a></p></body></html>"#,
    );
}
