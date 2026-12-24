//! b-html: An easy HTML syntax sugar.
//!
//! ```
//! let html = b_html::convert("<p\n  @class foo\n  Hello")?;
//! assert_eq!(html, r#"<p class="foo">Hello</p>"#);
//! # Ok::<(), anyhow::Error>(())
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
