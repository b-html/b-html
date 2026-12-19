#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Node {
    Comment(String),
    Doctype(String),
    Element {
        name: String,
        attributes: Vec<Attribute>,
        children: Vec<Node>,
    },
    EmptyElement {
        name: String,
        attributes: Vec<Attribute>,
    },
    NewLineText(String),
    Text(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Attribute {
    pub(crate) name: String,
    pub(crate) value: Option<String>,
}

/// The type of a node that must not have a child (used in error messages).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NodeType {
    Comment,
    Doctype,
    EmptyElement,
    NewLineText,
    Text,
}

impl NodeType {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            NodeType::Comment => "comment",
            NodeType::Doctype => "doctype",
            NodeType::EmptyElement => "empty element",
            NodeType::NewLineText => "new line text",
            NodeType::Text => "text",
        }
    }
}
