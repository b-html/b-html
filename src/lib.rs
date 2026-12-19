//! b-html: An easy HTML syntax sugar.
//!
//! ```
//! assert_eq!(b_html::convert("<p\n  @class foo\n  Hello").unwrap(), r#"<p class="foo">Hello</p>"#);
//! ```

mod error;
mod html;
mod line;
mod node;
mod tree;

pub use self::error::Error;

/// Converts a b-html source to HTML.
pub fn convert(source: &str) -> Result<String, Error> {
    let nodes = tree::parse(source)?;
    Ok(html::format(&nodes))
}
