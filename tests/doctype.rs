mod common;

use common::assert_error;
use common::assert_html;

// NOTE: The expected values in the original tests are written as multi-line strings,
// but b-html v0.9.0 actually joins the parts with a space. The actual output is used here.

const HTML_4_01_STRICT: &str =
    r#"<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd">"#;
const HTML_4_01_TRANSITIONAL: &str = r#"<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd">"#;
const HTML_4_01_FRAMESET: &str = r#"<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01 Frameset//EN" "http://www.w3.org/TR/html4/frameset.dtd">"#;
const XHTML_1_0_STRICT: &str = r#"<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Strict//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-strict.dtd">"#;
const XHTML_1_0_TRANSITIONAL: &str = r#"<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Transitional//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd">"#;
const XHTML_1_0_FRAMESET: &str = r#"<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Frameset//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-frameset.dtd">"#;
const XHTML_1_1: &str = r#"<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd">"#;
const XHTML_BASIC_1_0: &str = r#"<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML Basic 1.0//EN" "http://www.w3.org/TR/xhtml-basic/DTD/xhtml-basic10.dtd">"#;
const XHTML_BASIC_1_1: &str = r#"<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML Basic 1.1//EN" "http://www.w3.org/TR/xhtml-basic/DTD/xhtml-basic11.dtd">"#;
const XHTML_MOBILE_1_0: &str = r#"<!DOCTYPE html PUBLIC "-//WAPFORUM//DTD XHTML Mobile 1.0//EN" "http://www.openmobilealliance.org/tech/DTD/xhtml-mobile10.dtd">"#;
const XHTML_MOBILE_1_1: &str = r#"<!DOCTYPE html PUBLIC "-//WAPFORUM//DTD XHTML Mobile 1.1//EN" "http://www.openmobilealliance.org/tech/DTD/xhtml-mobile11.dtd">"#;
const XHTML_MOBILE_1_2: &str = r#"<!DOCTYPE html PUBLIC "-//WAPFORUM//DTD XHTML Mobile 1.2//EN" "http://www.openmobilealliance.org/tech/DTD/xhtml-mobile12.dtd">"#;

#[test]
fn test_doctype() {
    assert_html("<!doctype html", "<!DOCTYPE html>");
    assert_html("<!DOCTYPE html", "<!DOCTYPE html>");
    assert_html("<!doctype html 5", "<!DOCTYPE html>");
    assert_html("<!doctype html 4.01 strict", HTML_4_01_STRICT);
    assert_html("<!doctype html 4.01 transitional", HTML_4_01_TRANSITIONAL);
    assert_html("<!doctype html 4.01 frameset", HTML_4_01_FRAMESET);
    assert_html("<!doctype html strict", HTML_4_01_STRICT);
    assert_html("<!doctype html transitional", HTML_4_01_TRANSITIONAL);
    assert_html("<!doctype html frameset", HTML_4_01_FRAMESET);
    assert_html("<!doctype xhtml 1.0 strict", XHTML_1_0_STRICT);
    assert_html("<!doctype xhtml 1.0 transitional", XHTML_1_0_TRANSITIONAL);
    assert_html("<!doctype xhtml 1.0 frameset", XHTML_1_0_FRAMESET);
    assert_html("<!doctype xhtml strict", XHTML_1_0_STRICT);
    assert_html("<!doctype xhtml transitional", XHTML_1_0_TRANSITIONAL);
    assert_html("<!doctype xhtml frameset", XHTML_1_0_FRAMESET);
    assert_html("<!doctype xhtml 1.1", XHTML_1_1);
    assert_html("<!doctype xhtml basic 1.0", XHTML_BASIC_1_0);
    assert_html("<!doctype xhtml basic 1.1", XHTML_BASIC_1_1);
    assert_html("<!doctype xhtml basic", XHTML_BASIC_1_1);
    assert_html("<!doctype xhtml mobile 1.0", XHTML_MOBILE_1_0);
    assert_html("<!doctype xhtml mobile 1.1", XHTML_MOBILE_1_1);
    assert_html("<!doctype xhtml mobile 1.2", XHTML_MOBILE_1_2);
    assert_html("<!doctype xhtml mobile", XHTML_MOBILE_1_2);
    assert_html("<!doctype html PUBLIC hoge", "<!DOCTYPE html PUBLIC hoge>");
    assert_html("<!doctype html SYSTEM fuga", "<!DOCTYPE html SYSTEM fuga>");
}

#[test]
fn test_doctype_errors() {
    assert_error(
        "<!doctype html\n    <!doctype html",
        2,
        5,
        "too deep indentation",
    );
    assert_error(
        "<!doctype html\n  <!doctype html",
        2,
        3,
        "doctype must not have a child",
    );
    assert_error("<!doctype foo", 1, 1, "invalid doctype");
    assert_error("<!doctype html bar", 1, 1, "invalid doctype");
    assert_error("<!doctype xhtml baz", 1, 1, "invalid doctype");
}
