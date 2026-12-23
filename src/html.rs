//! Formatting the node tree as HTML (the `html` formatter of v0.9.0).

use crate::node::Attribute;
use crate::node::Node;

pub(crate) fn format(nodes: &[Node]) -> String {
    let mut html = String::new();
    for node in nodes {
        write_node(&mut html, node);
    }
    html
}

fn write_node(html: &mut String, node: &Node) {
    match node {
        Node::Comment(value) => {
            html.push_str("<!--");
            html.push_str(value);
            html.push_str("-->");
        }
        Node::Doctype(value) => {
            html.push_str("<!DOCTYPE ");
            html.push_str(value);
            html.push('>');
        }
        Node::Element {
            name,
            attributes,
            children,
        } => {
            html.push('<');
            html.push_str(name);
            write_attributes(html, attributes);
            html.push('>');
            for child in children {
                write_node(html, child);
            }
            html.push_str("</");
            html.push_str(name);
            html.push('>');
        }
        Node::EmptyElement { name, attributes } => {
            html.push('<');
            html.push_str(name);
            write_attributes(html, attributes);
            html.push_str(" />");
        }
        Node::NewLineText(value) => {
            html.push('\n');
            html.push_str(value);
        }
        Node::Text(value) => {
            html.push_str(value);
        }
    }
}

fn write_attributes(html: &mut String, attributes: &[Attribute]) {
    for attribute in attributes {
        html.push(' ');
        html.push_str(&attribute.name);
        match &attribute.value {
            None => {
                // do nothing
            }
            Some(value) => {
                html.push_str("=\"");
                html.push_str(value);
                html.push('"');
            }
        }
    }
}
