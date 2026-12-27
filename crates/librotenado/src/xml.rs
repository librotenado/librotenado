// SPDX-License-Identifier: MIT
//! XML as a small tree: elements with their attributes, children and text, read with the strict reader of
//! `kernoid-markup`. Invoices and bank statements come from strangers, so what XML can be abused with stays refused –
//! document type declarations and with them all entities but the predefined ones – and nesting has a limit.

use std::borrow::Cow;

use kernoid_markup::xml::{Error, ErrorKind, Event, Limits, Reader, Tag};

/// Invoices and statements nest about 10 elements, and one more for each line within a line: 64 leaves room and is
/// little enough for what walks the tree by recursion, also on the small stack of a thread. A document is held in memory
/// as a whole already, so its size has no limit of its own here.
const LIMITS: Limits = Limits { size: usize::MAX, depth: 64, attributes: 256, name: 1024 };

/// An element of a document.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Element {
    /// The local name.
    pub(crate) name: String,
    /// The namespace, empty for none.
    pub(crate) namespace: String,
    /// The attributes without a namespace.
    attributes: Vec<(String, String)>,
    /// The elements directly in it.
    pub(crate) children: Vec<Element>,
    text: Option<String>,
}

/// An element of a document that is read.
pub(crate) type Node<'a> = &'a Element;

impl Element {
    fn new(tag: Tag<'_>) -> Self {
        let own = tag.attributes.into_iter().filter(|a| a.namespace.is_empty());
        Self {
            name: tag.local.to_owned(),
            namespace: tag.namespace,
            attributes: own.map(|a| (a.local.to_owned(), a.value)).collect(),
            children: Vec::new(),
            text: None,
        }
    }

    /// The value of the attribute `name` without a namespace.
    pub(crate) fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(own, _)| own == name).map(|(_, value)| value.as_str())
    }

    /// The text of the element up to its first child, whole: comments, processing instructions and CDATA sections do not
    /// part it, so `1<!-- -->00` is 100 and never 1.
    pub(crate) fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }
}

/// The first descendant along a path of local names.
pub(crate) fn at<'a>(node: Node<'a>, path: &[&str]) -> Option<Node<'a>> {
    path.iter().try_fold(node, |node, name| node.children.iter().find(|c| c.name == *name))
}

/// All children with this local name.
pub(crate) fn all<'a>(node: Node<'a>, name: &'a str) -> impl Iterator<Item = Node<'a>> + 'a {
    node.children.iter().filter(move |c| c.name == name)
}

/// The trimmed text along a path, if present and not empty.
pub(crate) fn text(node: Node, path: &[&str]) -> Option<String> {
    at(node, path).and_then(|n| n.text()).map(str::trim).filter(|t| !t.is_empty()).map(str::to_owned)
}

/// Reads a document and gives its root element.
pub(crate) fn parse(input: &str) -> Result<Element, Error> {
    let input = readable(input);
    let mut reader = Reader::new(&input, LIMITS)?;
    let mut open: Vec<Element> = Vec::new();
    let mut root = None;
    loop {
        let closed = match reader.next_event()? {
            Event::Start(tag) => {
                open.push(Element::new(tag));
                continue;
            }
            Event::Empty(tag) => Some(Element::new(tag)),
            Event::End(_) => open.pop(),
            Event::Text(run) => {
                if let Some(element) = open.last_mut().filter(|e| e.children.is_empty()) {
                    element.text.get_or_insert_default().push_str(&run.text);
                }
                continue;
            }
            Event::Comment(_) => continue,
            // The reader ends only after the root element was closed.
            Event::Eof => return root.ok_or(Error { kind: ErrorKind::Empty, position: 0 }),
        };
        match (open.last_mut(), closed) {
            (Some(parent), Some(element)) => parent.children.push(element),
            (None, element) => root = element,
            (Some(_), None) => {}
        }
    }
}

/// `input` without what the reader refuses but invoices and statements carry:
///
/// - Processing instructions, such as `<?xml-stylesheet …?>`, become empty comments, which are passed over. They
///   say nothing about the content.
/// - The XML declaration goes, unchecked: the bytes were decoded as UTF-8 before, and some files name another encoding
///   (`ISO-8859-1`) without holding anything that would differ in it.
fn readable(input: &str) -> Cow<'_, str> {
    const COMMENT: &str = "<!---->";
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let declared = input.strip_prefix("<?xml").filter(|rest| rest.starts_with([' ', '\t', '\r', '\n']));
    let input = declared.and_then(|rest| rest.split_once("?>")).map_or(input, |(_, document)| document);
    if !input.contains("<?") {
        return Cow::Borrowed(input);
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        // What looks like an instruction inside a comment or a CDATA section is none.
        let end = if rest.starts_with("<!--") {
            "-->"
        } else if rest.starts_with("<![CDATA[") {
            "]]>"
        } else if is_instruction(rest) {
            "?>"
        } else {
            out.push('<');
            rest = &rest[1..];
            continue;
        };
        // Not closed: the reader says so.
        let Some(len) = rest.find(end).map(|at| at + end.len()) else { break };
        out.push_str(if end == "?>" { COMMENT } else { &rest[..len] });
        rest = &rest[len..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// Whether `text` starts with a processing instruction. One named `xml` is a declaration in the wrong place, which the
/// reader refuses.
fn is_instruction(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("<?") else { return false };
    let target = rest.split([' ', '\t', '\r', '\n', '?']).next().unwrap_or_default();
    target.starts_with(|c: char| c.is_alphabetic() || c == '_') && target != "xml"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root_text(xml: &str) -> Option<String> {
        parse(xml).unwrap().text().map(str::to_owned)
    }

    fn refused(xml: &str) -> ErrorKind {
        parse(xml).unwrap_err().kind
    }

    #[test]
    fn a_tree_of_local_names() {
        let root =
            parse("<a:r xmlns:a=\"urn:a\" xmlns=\"urn:b\"><x i=\"1\" a:i=\"2\">one</x><y><x>two</x></y><x/></a:r>")
                .unwrap();
        assert_eq!((root.namespace.as_str(), root.name.as_str()), ("urn:a", "r"));
        assert_eq!(root.text(), None);
        let texts: Vec<_> = all(&root, "x").map(Element::text).collect();
        assert_eq!(texts, [Some("one"), None]);
        let first = at(&root, &["x"]).unwrap();
        assert_eq!(
            (first.namespace.as_str(), first.attribute("i"), first.attribute("a:i")),
            ("urn:b", Some("1"), None)
        );
        assert_eq!(text(&root, &["y", "x"]).as_deref(), Some("two"));
        assert_eq!(at(&root, &["y", "z"]), None);
        // The namespace is what counts, not its prefix, and a declaration ends with its element.
        assert_eq!(parse("<r xmlns=\"urn:a\"/>").unwrap().namespace, "urn:a");
        assert!(matches!(refused("<r><b xmlns:p=\"urn:p\"/><p:c/></r>"), ErrorKind::UndeclaredPrefix(_)));
        assert!(matches!(refused("<p:r/>"), ErrorKind::UndeclaredPrefix(_)));
    }

    #[test]
    fn references_and_line_ends_in_text_and_attributes() {
        let root =
            parse("<a b=\"&#x20AC;&amp;&quot;&#10;x\ny\">M&#252;ller &amp; S&#xF6;hne &lt;&gt;\r\nzwei</a>").unwrap();
        assert_eq!(root.text(), Some("Müller & Söhne <>\nzwei"));
        assert_eq!(root.attribute("b"), Some("€&\"\nx y"));
    }

    #[test]
    fn text_is_read_whole_up_to_the_first_child() {
        assert_eq!(root_text("<a>1<![CDATA[<2>&amp;]]>3</a>").as_deref(), Some("1<2>&amp;3"));
        assert_eq!(root_text("<a>1<b/>2</a>").as_deref(), Some("1"));
        assert_eq!(root_text("<a>1<b/><!-- x -->2</a>").as_deref(), Some("1"));
        for xml in [
            "<a>1<!-- x -->00</a>",
            "<a>1<!-- --><!-- -->00</a>",
            "<a>1<?x y?>00</a>",
            "<a><!-- x -->100</a>",
            "<a><?x y?>100<!-- x --></a>",
            "<a><![CDATA[1]]>00</a>",
            "<a>1<![CDATA[00]]></a>",
            "<a>1<!-- x --><![CDATA[0]]><?x y?>&#48;</a>",
            "<a><![CDATA[1]]><!-- x --><![CDATA[00]]></a>",
        ] {
            assert_eq!(root_text(xml).as_deref(), Some("100"), "{xml}");
        }
        // Only what is no text is left out: the inside of a CDATA section is text, the inside of a comment is not.
        assert_eq!(root_text("<a>1<![CDATA[<!-- 2 -->]]>3</a>").as_deref(), Some("1<!-- 2 -->3"));
        assert_eq!(root_text("<a>1<!-- <![CDATA[2]]> -->3</a>").as_deref(), Some("13"));
        assert_eq!(root_text("<a><!-- x --></a>"), None);
        assert_eq!(root_text("<a></a>"), None);
    }

    #[test]
    fn processing_instructions_are_passed_over() {
        let xml = "\u{feff}<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<?xml-stylesheet type=\"text/xsl\" href=\"x.xsl\"?>\n\
                   <a><?p <b> -- ?><b>1</b><?q?></a><?r?>\n";
        let root = parse(xml).unwrap();
        assert_eq!(root.children.len(), 1);
        assert_eq!(text(&root, &["b"]).as_deref(), Some("1"));
        // Only where they are some.
        assert_eq!(root_text("<a><![CDATA[<?p?>]]><?p?></a>").as_deref(), Some("<?p?>"));
        assert_eq!(root_text("<a><!-- <?p --><b/><!-- ?> --></a>"), None);
        assert_eq!(refused("<a b=\"<?p?>\"/>"), ErrorKind::Syntax("< in an attribute value"));
        for bad in
            ["<a><?p </a>", "<a/><?xml version=\"1.0\"?>", " <?xml version=\"1.0\"?><a/>", "<??><a/>", "<? p?><a/>"]
        {
            parse(bad).unwrap_err();
        }
    }

    #[test]
    fn the_encoding_a_declaration_names_does_not_matter() {
        for encoding in ["utf-8", "ISO-8859-1", "windows-1252", "US-ASCII"] {
            let xml = format!("<?xml version='1.0' encoding='{encoding}' standalone='no'?><a>1</a>");
            assert_eq!(root_text(&xml).as_deref(), Some("1"));
        }
    }

    #[test]
    fn what_xml_can_be_abused_with_is_refused() {
        let laughs = "<!DOCTYPE a [<!ENTITY l \"ha\"><!ENTITY m \"&l;&l;&l;\">]><a>&m;</a>";
        assert_eq!(refused(laughs), ErrorKind::Dtd);
        assert_eq!(refused("<!DOCTYPE a [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><a>&x;</a>"), ErrorKind::Dtd);
        assert_eq!(refused("<?p?><!DOCTYPE a><a/>"), ErrorKind::Dtd);
        assert_eq!(refused("<a>&x;</a>"), ErrorKind::Entity("x".into()));
        assert_eq!(refused("<a>&#0;</a>"), ErrorKind::Character(0));
        let nested = |depth: usize| format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth));
        parse(&nested(LIMITS.depth)).unwrap();
        assert_eq!(refused(&nested(LIMITS.depth + 1)), ErrorKind::TooDeep);
        assert_eq!(refused(&"<a>".repeat(1_000_000)), ErrorKind::TooDeep);
        // Many instructions and unclosed ones take no more than the time to pass over them once.
        parse(&format!("<a>{}</a>", "<?p?>".repeat(200_000))).unwrap();
        parse(&format!("<a>{}", "<?p ".repeat(200_000))).unwrap_err();
    }
}
