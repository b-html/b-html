use crate::node::NodeType;

/// An error that occurred while converting b-html to HTML.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error {
    line_number: usize,
    column_number: usize,
    kind: ErrorKind,
}

impl Error {
    pub(crate) fn new(line_number: usize, column_number: usize, kind: ErrorKind) -> Self {
        Self {
            line_number,
            column_number,
            kind,
        }
    }

    /// The 1-based line number where the error occurred.
    pub fn line_number(&self) -> usize {
        self.line_number
    }

    /// The 1-based column number where the error occurred.
    pub fn column_number(&self) -> usize {
        self.column_number
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            ErrorKind::AttributeMustHaveParent => write!(f, "attribute must have a parent"),
            ErrorKind::InvalidAttribute => write!(f, "invalid attribute"),
            ErrorKind::InvalidDoctype => write!(f, "invalid doctype"),
            ErrorKind::InvalidElement => write!(f, "invalid element"),
            ErrorKind::MustNotHaveChild(node_type) => {
                write!(f, "{} must not have a child", node_type.as_str())
            }
            ErrorKind::TooDeepIndentation => write!(f, "too deep indentation"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ErrorKind {
    AttributeMustHaveParent,
    InvalidAttribute,
    InvalidDoctype,
    InvalidElement,
    MustNotHaveChild(NodeType),
    TooDeepIndentation,
}
