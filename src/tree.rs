//! Building the node tree from lines using the off-side rule.

use crate::error::Error;
use crate::error::ErrorKind;
use crate::line;
use crate::line::Line;
use crate::node::Attribute;
use crate::node::Node;
use crate::node::NodeType;

/// Parses a b-html source into the top-level nodes.
pub(crate) fn parse(source: &str) -> Result<Vec<Node>, Error> {
    let mut builder = Builder::default();
    for (index, line) in source.split('\n').enumerate() {
        if line.is_empty() {
            continue;
        }
        let (level, rest) = line::split_indent(line);
        line::parse_line(rest)
            .and_then(|parsed| builder.append(level, parsed))
            .map_err(|kind| Error::new(index + 1, level + 1, kind))?;
    }
    Ok(builder.finish())
}

/// A node whose following lines may become its children.
struct Open {
    level: usize,
    node: Node,
}

/// Holds the path from the root to the previous node as a stack.
///
/// The root is not in the stack. Its level is 0.
#[derive(Default)]
struct Builder {
    roots: Vec<Node>,
    stack: Vec<Open>,
}

impl Builder {
    fn append(&mut self, level: usize, line: Line) -> Result<(), ErrorKind> {
        let prev_level = self.prev_level();
        let node = match line {
            Line::Attribute { name, value } => {
                return self.append_attribute(level, Attribute { name, value });
            }
            Line::Comment(value) => Node::Comment(value),
            Line::Doctype(value) => Node::Doctype(value),
            Line::Element(name) => Node::Element {
                name,
                attributes: vec![],
                children: vec![],
            },
            Line::EmptyElement(name) => Node::EmptyElement {
                name,
                attributes: vec![],
            },
            Line::NewLineText(value) => Node::NewLineText(value),
            Line::Text(value) => Node::Text(value),
        };

        if level > prev_level + 2 {
            return Err(ErrorKind::TooDeepIndentation);
        }
        match level.cmp(&prev_level) {
            std::cmp::Ordering::Greater => {
                self.check_prev_can_have_child()?;
            }
            std::cmp::Ordering::Equal => {
                self.close_prev();
            }
            std::cmp::Ordering::Less => {
                while let Some(open) = self.stack.last() {
                    if open.level == level {
                        break;
                    }
                    self.close_prev();
                }
                self.close_prev();
            }
        }
        self.stack.push(Open { level, node });
        Ok(())
    }

    fn append_attribute(&mut self, level: usize, attribute: Attribute) -> Result<(), ErrorKind> {
        let prev_level = self.prev_level();
        if level > prev_level + 2 {
            return Err(ErrorKind::TooDeepIndentation);
        }
        if level < prev_level + 2 {
            return Err(ErrorKind::AttributeMustHaveParent);
        }
        match self.stack.last_mut() {
            None => {
                // do nothing (an attribute of the root is ignored as in v0.9.0)
            }
            Some(open) => match &mut open.node {
                Node::Element { attributes, .. } | Node::EmptyElement { attributes, .. } => {
                    attributes.push(attribute);
                }
                Node::Comment(_) | Node::Doctype(_) | Node::NewLineText(_) | Node::Text(_) => {
                    // do nothing (an attribute of these nodes is ignored as in v0.9.0)
                }
            },
        }
        Ok(())
    }

    fn check_prev_can_have_child(&self) -> Result<(), ErrorKind> {
        match self.stack.last() {
            None => Ok(()),
            Some(open) => match open.node {
                Node::Comment(_) => Err(ErrorKind::MustNotHaveChild(NodeType::Comment)),
                Node::Doctype(_) => Err(ErrorKind::MustNotHaveChild(NodeType::Doctype)),
                Node::Element { .. } => Ok(()),
                Node::EmptyElement { .. } => {
                    Err(ErrorKind::MustNotHaveChild(NodeType::EmptyElement))
                }
                Node::NewLineText(_) => Err(ErrorKind::MustNotHaveChild(NodeType::NewLineText)),
                Node::Text(_) => Err(ErrorKind::MustNotHaveChild(NodeType::Text)),
            },
        }
    }

    /// Pops the previous node and appends it to its parent.
    ///
    /// Does nothing if the previous node is the root.
    fn close_prev(&mut self) {
        let closed = match self.stack.pop() {
            None => return,
            Some(open) => open.node,
        };
        match self.stack.last_mut() {
            None => self.roots.push(closed),
            Some(parent) => match &mut parent.node {
                Node::Element { children, .. } => children.push(closed),
                Node::Comment(_)
                | Node::Doctype(_)
                | Node::EmptyElement { .. }
                | Node::NewLineText(_)
                | Node::Text(_) => {
                    unreachable!("a node that cannot have a child is not pushed as a parent")
                }
            },
        }
    }

    fn finish(mut self) -> Vec<Node> {
        while !self.stack.is_empty() {
            self.close_prev();
        }
        self.roots
    }

    fn prev_level(&self) -> usize {
        self.stack.last().map(|open| open.level).unwrap_or(0)
    }
}
