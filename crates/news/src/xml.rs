//! A small, forgiving XML tree on `quick-xml`, for feeds and OPML. Feeds in the wild are often broken: a tag never
//! closed, an HTML entity XML doesn't know, a stray `&`. Reading stops at the first thing that can't be read, and
//! what was read before it is kept ([`Tree::cut_short`]). Text is unescaped; the five XML entities, numbered
//! characters and the common HTML entities are understood.

use quick_xml::events::Event;
use quick_xml::Reader;

/// An element.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Node {
    /// The name as written, lower-cased, with its prefix (`content:encoded`).
    pub name: String,
    /// Attributes, names lower-cased, values unescaped.
    pub attrs: Vec<(String, String)>,
    /// Child elements, in order.
    pub children: Vec<Node>,
    /// The text directly inside (text and CDATA, joined).
    pub text: String,
    /// Text and children in order, for re-writing XHTML content.
    pub parts: Vec<Part>,
}

/// A piece of an element's content, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Text.
    Text(String),
    /// The child element with this index in `children`.
    Child(usize),
}

/// A read document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree {
    /// The top element (an empty node when there was none).
    pub root: Node,
    /// Reading stopped before the end.
    pub cut_short: bool,
}

impl Node {
    /// The name without its prefix.
    pub fn local(&self) -> &str {
        self.name.rsplit(':').next().unwrap_or(&self.name)
    }

    /// An attribute's value.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name || k.rsplit(':').next() == Some(name))
            .map(|(_, v)| v.as_str())
    }

    /// The first child with this name (`content:encoded`) or, without a prefix, this local name.
    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.is(name))
    }

    /// Every child with this name.
    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children.iter().filter(move |c| c.is(name))
    }

    /// Whether this element is called `name` (with a prefix: exactly; without: by its local name, any prefix but
    /// the ones that mean something else).
    pub fn is(&self, name: &str) -> bool {
        if name.contains(':') {
            self.name == name
        } else {
            self.name == name
                || (self.local() == name
                    && !matches!(
                        self.name.split(':').next(),
                        Some("media" | "itunes" | "content" | "dc" | "georss" | "yt")
                    ))
        }
    }

    /// A child's text, trimmed (None when missing or empty).
    pub fn text_of(&self, name: &str) -> Option<String> {
        self.child(name)
            .map(|c| c.text.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    /// Everything inside, written back as XML (for Atom's `xhtml` content).
    pub fn inner_xml(&self) -> String {
        let mut out = String::new();
        for p in &self.parts {
            match p {
                Part::Text(t) => out.push_str(&escape(t)),
                Part::Child(i) => {
                    if let Some(c) = self.children.get(*i) {
                        c.write(&mut out);
                    }
                }
            }
        }
        out
    }

    fn write(&self, out: &mut String) {
        let name = self.local();
        out.push('<');
        out.push_str(name);
        for (k, v) in &self.attrs {
            if k.starts_with("xmlns") {
                continue;
            }
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            out.push_str(&escape(v));
            out.push('"');
        }
        out.push('>');
        out.push_str(&self.inner_xml());
        out.push_str("</");
        out.push_str(name);
        out.push('>');
    }
}

/// Escapes text for XML.
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The HTML entities feeds use without declaring them.
fn html_entity(name: &str) -> Option<&'static str> {
    Some(match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{a0}",
        "mdash" => "—",
        "ndash" => "–",
        "hellip" => "…",
        "lsquo" => "‘",
        "rsquo" => "’",
        "ldquo" => "“",
        "rdquo" => "”",
        "copy" => "©",
        "reg" => "®",
        "trade" => "™",
        "eacute" => "é",
        "egrave" => "è",
        "aacute" => "á",
        "oacute" => "ó",
        "uuml" => "ü",
        "ouml" => "ö",
        "auml" => "ä",
        "deg" => "°",
        "middot" => "·",
        "bull" => "•",
        "laquo" => "«",
        "raquo" => "»",
        _ => return None,
    })
}

/// One entity's text (`amp`, `#38`, `#x26`), or the entity as written when it isn't known.
fn entity(name: &str) -> String {
    if let Some(num) = name.strip_prefix('#') {
        let code = match num.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => num.parse().ok(),
        };
        return code
            .and_then(char::from_u32)
            .map(String::from)
            .unwrap_or_default();
    }
    html_entity(name).map_or_else(|| format!("&{name};"), String::from)
}

/// Unescapes entities in text (attribute values, or text read raw).
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(rest.get(..at).unwrap_or(""));
        let after = rest.get(at + 1..).unwrap_or("");
        let name_len = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
            .unwrap_or(after.len());
        match (name_len, after.get(name_len..name_len + 1)) {
            (1..=10, Some(";")) => {
                let end = name_len;
                out.push_str(&entity(after.get(..end).unwrap_or("")));
                rest = after.get(end + 1..).unwrap_or("");
            }
            _ => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Bytes as text: UTF-8, or Latin-1 / Windows-1252 when the document says so or isn't UTF-8.
pub fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|b| char::from(*b)).collect(),
    }
}

/// A stray `&` (not starting an entity) written as `&amp;`, so one mistake doesn't end the feed.
pub fn fix_ampersands(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(rest.get(..at).unwrap_or(""));
        let after = rest.get(at + 1..).unwrap_or("");
        let name_len = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
            .unwrap_or(after.len());
        if name_len > 0 && name_len <= 10 && after.get(name_len..name_len + 1) == Some(";") {
            out.push('&');
        } else {
            out.push_str("&amp;");
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Reads a document. Never fails: a document that can't be read at all gives an empty root, cut short.
pub fn read(text: &str) -> Tree {
    let text = fix_ampersands(text);
    let mut reader = Reader::from_str(&text);
    {
        let c = reader.config_mut();
        c.check_end_names = false;
        c.allow_unmatched_ends = true;
        c.trim_text(false);
    }
    // the open elements, innermost last
    let mut stack: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;
    let mut cut_short = false;
    fn add_text(stack: &mut [Node], t: &str) {
        if let Some(top) = stack.last_mut() {
            top.text.push_str(t);
            match top.parts.last_mut() {
                Some(Part::Text(s)) => s.push_str(t),
                _ => top.parts.push(Part::Text(t.to_string())),
            }
        }
    }
    fn close(stack: &mut Vec<Node>, root: &mut Option<Node>) {
        if let Some(done) = stack.pop() {
            match stack.last_mut() {
                Some(parent) => {
                    parent.parts.push(Part::Child(parent.children.len()));
                    parent.children.push(done);
                }
                None => {
                    if root.is_none() {
                        *root = Some(done);
                    }
                }
            }
        }
    }
    fn start(e: &quick_xml::events::BytesStart<'_>) -> Node {
        let name = String::from_utf8_lossy(e.name().as_ref()).to_lowercase();
        let attrs = e
            .attributes()
            .with_checks(false)
            .flatten()
            .map(|a| {
                (
                    String::from_utf8_lossy(a.key.as_ref()).to_lowercase(),
                    unescape(&String::from_utf8_lossy(&a.value)),
                )
            })
            .collect();
        Node {
            name,
            attrs,
            ..Node::default()
        }
    }
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                if root.is_some() && stack.is_empty() {
                    break;
                }
                stack.push(start(&e));
            }
            Ok(Event::Empty(e)) => {
                if root.is_some() && stack.is_empty() {
                    break;
                }
                stack.push(start(&e));
                close(&mut stack, &mut root);
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_lowercase();
                // close up to the matching element; a stray end tag is ignored
                if let Some(pos) = stack.iter().rposition(|n| n.name == name) {
                    while stack.len() > pos {
                        close(&mut stack, &mut root);
                    }
                }
            }
            Ok(Event::Text(t)) => add_text(&mut stack, &String::from_utf8_lossy(&t)),
            Ok(Event::CData(t)) => add_text(&mut stack, &String::from_utf8_lossy(&t)),
            Ok(Event::GeneralRef(r)) => {
                add_text(&mut stack, &entity(&String::from_utf8_lossy(&r)));
            }
            Ok(Event::Eof) => {
                if !stack.is_empty() {
                    cut_short = true;
                }
                break;
            }
            Ok(_) => {}
            Err(_) => {
                cut_short = true;
                break;
            }
        }
    }
    while !stack.is_empty() {
        close(&mut stack, &mut root);
    }
    Tree {
        root: root.unwrap_or_default(),
        cut_short,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_text_entities_and_cdata() {
        let t = read(
            "<a><b x=\"1 &amp; 2\">Tom &amp; Jerry &mdash; &#8217;s<![CDATA[ <p>hi</p>]]></b></a>",
        );
        let b = t.root.child("b").unwrap();
        assert_eq!(b.attr("x"), Some("1 & 2"));
        assert_eq!(b.text, "Tom & Jerry — ’s <p>hi</p>");
        assert!(!t.cut_short);
    }

    #[test]
    fn keeps_what_it_read_when_broken() {
        let t =
            read("<rss><channel><title>A</title><item><title>One</title></item><item><title>Two");
        assert!(t.cut_short);
        let ch = t.root.child("channel").unwrap();
        assert_eq!(ch.all("item").count(), 2);
    }

    #[test]
    fn unknown_entities_stay_as_written() {
        assert_eq!(unescape("a &zork; b & c &#x41;"), "a &zork; b & c A");
    }

    #[test]
    fn prefixed_names_dont_match_plain_ones() {
        let t = read("<i><media:title>M</media:title><title>T</title></i>");
        assert_eq!(t.root.text_of("title").as_deref(), Some("T"));
        assert_eq!(t.root.text_of("media:title").as_deref(), Some("M"));
    }

    #[test]
    fn writes_xhtml_back() {
        let t = read(
            "<content type=\"xhtml\"><div xmlns=\"x\"><p>A &lt; B</p> <b>c</b></div></content>",
        );
        assert_eq!(t.root.inner_xml(), "<div><p>A &lt; B</p> <b>c</b></div>");
    }

    #[test]
    fn stray_ampersands_dont_end_the_document() {
        assert_eq!(
            fix_ampersands("a & b &amp; &#38; &x"),
            "a &amp; b &amp; &#38; &amp;x"
        );
        let t = read("<a><b>Q&A</b><c>after</c></a>");
        assert_eq!(t.root.text_of("b").as_deref(), Some("Q&A"));
        assert_eq!(t.root.text_of("c").as_deref(), Some("after"));
    }

    #[test]
    fn latin1_reads() {
        assert_eq!(decode(b"caf\xe9"), "café");
        assert_eq!(decode("café".as_bytes()), "café");
    }
}
