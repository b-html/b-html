//! Parsing of a single line.
//!
//! The rules follow the regular expressions of b-html v0.9.0.
//! `\s` and `\S` in them are emulated by [`is_js_whitespace`].

use crate::error::ErrorKind;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Line {
    Attribute { name: String, value: Option<String> },
    Comment(String),
    Doctype(String),
    Element(String),
    EmptyElement(String),
    NewLineText(String),
    Text(String),
}

/// Splits a line into the indentation level (the number of spaces) and the rest.
///
/// The indentation is counted in units of 2 spaces.
/// The remaining odd space is part of the rest.
pub(crate) fn split_indent(line: &str) -> (usize, &str) {
    let mut rest = line;
    let mut level = 0;
    while let Some(stripped) = rest.strip_prefix("  ") {
        rest = stripped;
        level += 2;
    }
    (level, rest)
}

/// Parses a line without its indentation.
///
/// The prefixes are tried in the following order:
/// `<!doctype`, `<!--`, `</`, `<`, `@`, `>`, `|`, and the others.
pub(crate) fn parse_line(s: &str) -> Result<Line, ErrorKind> {
    match parse_doctype(s) {
        None => {
            // do nothing
        }
        Some(result) => return result.map(Line::Doctype),
    }

    match s.strip_prefix("<!--") {
        None => {
            // do nothing
        }
        Some(value) => return Ok(Line::Comment(value.to_owned())),
    }

    // If the name is invalid, falls through to the element (e.g. `</` is an element named `/`).
    match s.strip_prefix("</").filter(|name| is_name(name)) {
        None => {
            // do nothing
        }
        Some(name) => return Ok(Line::EmptyElement(name.to_owned())),
    }

    match s.strip_prefix('<') {
        None => {
            // do nothing
        }
        Some(name) => {
            return if is_name(name) {
                Ok(Line::Element(name.to_owned()))
            } else {
                Err(ErrorKind::InvalidElement)
            };
        }
    }

    match s.strip_prefix('@') {
        None => {
            // do nothing
        }
        Some(rest) => return parse_attribute(rest),
    }

    match s.strip_prefix('>') {
        None => {
            // do nothing
        }
        Some(value) => return Ok(Line::Text(value.to_owned())),
    }

    match s.strip_prefix('|') {
        None => {
            // do nothing
        }
        Some(value) => return Ok(Line::NewLineText(value.to_owned())),
    }

    Ok(Line::Text(s.to_owned()))
}

/// `/^@(\S+)(?: (.*))?$/`
fn parse_attribute(s: &str) -> Result<Line, ErrorKind> {
    let name_len = s.find(is_js_whitespace).unwrap_or(s.len());
    let (name, rest) = s.split_at(name_len);
    if name.is_empty() {
        return Err(ErrorKind::InvalidAttribute);
    }
    if rest.is_empty() {
        return Ok(Line::Attribute {
            name: name.to_owned(),
            value: None,
        });
    }
    match rest.strip_prefix(' ') {
        None => Err(ErrorKind::InvalidAttribute),
        Some(value) => Ok(Line::Attribute {
            name: name.to_owned(),
            value: Some(value.to_owned()),
        }),
    }
}

/// `/^<!(?:doctype|DOCTYPE)\s+(.+)$/`
///
/// Returns `None` if the line is not a doctype.
fn parse_doctype(s: &str) -> Option<Result<String, ErrorKind>> {
    let rest = s
        .strip_prefix("<!doctype")
        .or_else(|| s.strip_prefix("<!DOCTYPE"))?;
    // `\s+` requires at least one whitespace and `(.+)` requires at least one character.
    let mut chars = rest.chars();
    let starts_with_whitespace = chars.next().is_some_and(is_js_whitespace);
    let has_value = chars.next().is_some();
    if !starts_with_whitespace || !has_value {
        return None;
    }
    // If `rest` consists only of whitespaces, `(.+)` matches its last character (whitespace).
    // In that case, the value is empty here, and it is an invalid doctype anyway.
    let value = rest.trim_start_matches(is_js_whitespace);
    Some(doctype_value(value).ok_or(ErrorKind::InvalidDoctype))
}

fn doctype_value(s: &str) -> Option<String> {
    match doctype_shorthand(s) {
        None => {
            // do nothing
        }
        Some(value) => return Some(value.to_owned()),
    }
    if is_custom_doctype(s) {
        Some(s.to_owned())
    } else {
        None
    }
}

fn doctype_shorthand(s: &str) -> Option<&'static str> {
    // The patterns of v0.9.0 are case-insensitive (ASCII only).
    let value = match s.to_ascii_lowercase().as_str() {
        "html" | "html 5" => "html",
        "html 4.01 strict" | "html strict" => {
            r#"HTML PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd""#
        }
        "html 4.01 transitional" | "html transitional" => {
            r#"HTML PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN" "http://www.w3.org/TR/html4/loose.dtd""#
        }
        "html 4.01 frameset" | "html frameset" => {
            r#"HTML PUBLIC "-//W3C//DTD HTML 4.01 Frameset//EN" "http://www.w3.org/TR/html4/frameset.dtd""#
        }
        "xhtml 1.0 strict" | "xhtml strict" => {
            r#"html PUBLIC "-//W3C//DTD XHTML 1.0 Strict//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-strict.dtd""#
        }
        "xhtml 1.0 transitional" | "xhtml transitional" => {
            r#"html PUBLIC "-//W3C//DTD XHTML 1.0 Transitional//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd""#
        }
        "xhtml 1.0 frameset" | "xhtml frameset" => {
            r#"html PUBLIC "-//W3C//DTD XHTML 1.0 Frameset//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-frameset.dtd""#
        }
        "xhtml 1.1" => {
            r#"html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd""#
        }
        "xhtml basic 1.0" => {
            r#"html PUBLIC "-//W3C//DTD XHTML Basic 1.0//EN" "http://www.w3.org/TR/xhtml-basic/DTD/xhtml-basic10.dtd""#
        }
        "xhtml basic" | "xhtml basic 1.1" => {
            r#"html PUBLIC "-//W3C//DTD XHTML Basic 1.1//EN" "http://www.w3.org/TR/xhtml-basic/DTD/xhtml-basic11.dtd""#
        }
        "xhtml mobile 1.0" => {
            r#"html PUBLIC "-//WAPFORUM//DTD XHTML Mobile 1.0//EN" "http://www.openmobilealliance.org/tech/DTD/xhtml-mobile10.dtd""#
        }
        "xhtml mobile 1.1" => {
            r#"html PUBLIC "-//WAPFORUM//DTD XHTML Mobile 1.1//EN" "http://www.openmobilealliance.org/tech/DTD/xhtml-mobile11.dtd""#
        }
        "xhtml mobile" | "xhtml mobile 1.2" => {
            r#"html PUBLIC "-//WAPFORUM//DTD XHTML Mobile 1.2//EN" "http://www.openmobilealliance.org/tech/DTD/xhtml-mobile12.dtd""#
        }
        _ => return None,
    };
    Some(value)
}

/// `/^(?:html|HTML)\s+(?:PUBLIC|SYSTEM)\s+.*$/`
fn is_custom_doctype(s: &str) -> bool {
    let rest = match s.strip_prefix("html").or_else(|| s.strip_prefix("HTML")) {
        None => return false,
        Some(rest) => rest,
    };
    let rest = match strip_js_whitespace(rest) {
        None => return false,
        Some(rest) => rest,
    };
    let rest = match rest
        .strip_prefix("PUBLIC")
        .or_else(|| rest.strip_prefix("SYSTEM"))
    {
        None => return false,
        Some(rest) => rest,
    };
    strip_js_whitespace(rest).is_some()
}

/// Strips one or more leading whitespaces (`\s+`).
fn strip_js_whitespace(s: &str) -> Option<&str> {
    let rest = s.trim_start_matches(is_js_whitespace);
    if rest.len() == s.len() {
        None
    } else {
        Some(rest)
    }
}

/// `\S+` (a non-empty string without whitespaces)
fn is_name(s: &str) -> bool {
    !s.is_empty() && !s.contains(is_js_whitespace)
}

/// `\s` in JavaScript regular expressions.
fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_indent() {
        assert_eq!(split_indent("<p"), (0, "<p"));
        assert_eq!(split_indent("  <p"), (2, "<p"));
        assert_eq!(split_indent("    <p"), (4, "<p"));
        assert_eq!(split_indent("   <p"), (2, " <p"));
        assert_eq!(split_indent("  "), (2, ""));
    }

    #[test]
    fn test_parse_line() {
        fn text(s: &str) -> Line {
            Line::Text(s.to_owned())
        }

        assert_eq!(
            parse_line("<!doctype html"),
            Ok(Line::Doctype("html".to_owned()))
        );
        assert_eq!(
            parse_line("<!DOCTYPE  HTML 5"),
            Ok(Line::Doctype("html".to_owned()))
        );
        assert_eq!(
            parse_line("<!doctype"),
            Ok(Line::Element("!doctype".to_owned()))
        );
        assert_eq!(parse_line("<!doctype "), Err(ErrorKind::InvalidElement));
        assert_eq!(parse_line("<!doctype  "), Err(ErrorKind::InvalidDoctype));
        assert_eq!(parse_line("<!Doctype html"), Err(ErrorKind::InvalidElement));
        assert_eq!(parse_line("<!--"), Ok(Line::Comment("".to_owned())));
        assert_eq!(parse_line("<!-- x "), Ok(Line::Comment(" x ".to_owned())));
        assert_eq!(
            parse_line("</img"),
            Ok(Line::EmptyElement("img".to_owned()))
        );
        assert_eq!(parse_line("</"), Ok(Line::Element("/".to_owned())));
        assert_eq!(parse_line("</ img"), Err(ErrorKind::InvalidElement));
        assert_eq!(parse_line("<p"), Ok(Line::Element("p".to_owned())));
        assert_eq!(parse_line("<"), Err(ErrorKind::InvalidElement));
        assert_eq!(parse_line("<p "), Err(ErrorKind::InvalidElement));
        assert_eq!(
            parse_line("@class foo"),
            Ok(Line::Attribute {
                name: "class".to_owned(),
                value: Some("foo".to_owned())
            })
        );
        assert_eq!(
            parse_line("@class  foo "),
            Ok(Line::Attribute {
                name: "class".to_owned(),
                value: Some(" foo ".to_owned())
            })
        );
        assert_eq!(
            parse_line("@class "),
            Ok(Line::Attribute {
                name: "class".to_owned(),
                value: Some("".to_owned())
            })
        );
        assert_eq!(
            parse_line("@checked"),
            Ok(Line::Attribute {
                name: "checked".to_owned(),
                value: None
            })
        );
        assert_eq!(parse_line("@"), Err(ErrorKind::InvalidAttribute));
        assert_eq!(parse_line("@ x"), Err(ErrorKind::InvalidAttribute));
        assert_eq!(parse_line("@class\tfoo"), Err(ErrorKind::InvalidAttribute));
        assert_eq!(parse_line(">"), Ok(text("")));
        assert_eq!(parse_line(">>x"), Ok(text(">x")));
        assert_eq!(parse_line("|x"), Ok(Line::NewLineText("x".to_owned())));
        assert_eq!(parse_line("||x"), Ok(Line::NewLineText("|x".to_owned())));
        assert_eq!(parse_line(""), Ok(text("")));
        assert_eq!(parse_line(" <p"), Ok(text(" <p")));
        assert_eq!(parse_line("x"), Ok(text("x")));
    }

    #[test]
    fn test_parse_doctype_custom() {
        assert_eq!(
            parse_line("<!doctype html PUBLIC x"),
            Ok(Line::Doctype("html PUBLIC x".to_owned()))
        );
        assert_eq!(
            parse_line("<!doctype HTML\tSYSTEM "),
            Ok(Line::Doctype("HTML\tSYSTEM ".to_owned()))
        );
        assert_eq!(
            parse_line("<!doctype Html PUBLIC x"),
            Err(ErrorKind::InvalidDoctype)
        );
        assert_eq!(
            parse_line("<!doctype html public x"),
            Err(ErrorKind::InvalidDoctype)
        );
        assert_eq!(
            parse_line("<!doctype html PUBLIC"),
            Err(ErrorKind::InvalidDoctype)
        );
    }
}
