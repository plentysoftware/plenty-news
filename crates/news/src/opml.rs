//! OPML both ways (design handover §9.3). In: folders become folders, one level only (deeper ones are flattened
//! into "Parent › Child"), `xmlUrl` is required, `title` or `text` gives the name, duplicates aren't added. Out:
//! every feed, in its folder.

use crate::xml::{self, escape, Node};

/// A feed from an OPML file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpmlFeed {
    /// The feed's address.
    pub url: String,
    /// Its name (may be empty: the feed's own name is used).
    pub name: String,
    /// Its website.
    pub site: Option<String>,
    /// Its folder's name (None: not in a folder).
    pub folder: Option<String>,
}

/// Reads an OPML file. None when it isn't OPML.
pub fn read(bytes: &[u8]) -> Option<Vec<OpmlFeed>> {
    let tree = xml::read(&xml::decode(bytes));
    if tree.root.local() != "opml" {
        return None;
    }
    let body = tree.root.child("body")?;
    let mut out = Vec::new();
    for o in body.all("outline") {
        walk(o, None, &mut out);
    }
    Some(out)
}

fn name_of(o: &Node) -> String {
    o.attr("title")
        .filter(|t| !t.trim().is_empty())
        .or_else(|| o.attr("text"))
        .unwrap_or("")
        .trim()
        .to_string()
}

fn walk(o: &Node, folder: Option<&str>, out: &mut Vec<OpmlFeed>) {
    // `xmlurl`: attribute names are read lower-cased
    if let Some(url) = o.attr("xmlurl").map(str::trim).filter(|u| !u.is_empty()) {
        out.push(OpmlFeed {
            url: url.to_string(),
            name: name_of(o),
            site: o
                .attr("htmlurl")
                .map(str::trim)
                .filter(|u| !u.is_empty())
                .map(String::from),
            folder: folder.map(String::from),
        });
    }
    let here = name_of(o);
    let inner = match (folder, here.is_empty()) {
        (Some(f), false) => format!("{f} › {here}"),
        (Some(f), true) => f.to_string(),
        (None, _) => here,
    };
    for c in o.all("outline") {
        walk(c, (!inner.is_empty()).then_some(inner.as_str()), out);
    }
}

/// What bringing feeds in did, for the message.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Brought {
    /// Feeds added.
    pub added: usize,
    /// Folders they went into.
    pub folders: usize,
    /// Feeds that were already here.
    pub already: usize,
}

impl Brought {
    /// "Added 42 feeds in 5 folders. 3 were already here."
    pub fn words(&self) -> String {
        let feeds = if self.added == 1 {
            "1 feed".to_string()
        } else {
            format!("{} feeds", self.added)
        };
        let mut s = match self.folders {
            0 => format!("Added {feeds}."),
            1 => format!("Added {feeds} in 1 folder."),
            n => format!("Added {feeds} in {n} folders."),
        };
        match self.already {
            0 => {}
            1 => s.push_str(" 1 was already here."),
            n => s.push_str(&format!(" {n} were already here.")),
        }
        s
    }
}

/// The feeds to add, leaving out ones already here (`have`: their [`crate::story::feed_key`]s) and repeats in the
/// file, with the count for the message.
pub fn to_add(feeds: Vec<OpmlFeed>, have: &[String]) -> (Vec<OpmlFeed>, Brought) {
    let mut seen: Vec<String> = have.to_vec();
    let mut add = Vec::new();
    let mut b = Brought::default();
    let mut folders: Vec<String> = Vec::new();
    for f in feeds {
        let k = crate::story::feed_key(&f.url);
        if seen.contains(&k) {
            b.already += 1;
            continue;
        }
        seen.push(k);
        if let Some(name) = &f.folder {
            if !folders.contains(name) {
                folders.push(name.clone());
            }
        }
        add.push(f);
    }
    b.added = add.len();
    b.folders = folders.len();
    (add, b)
}

/// Writes OPML 2.0: feeds not in a folder first, then each folder with its feeds, in the order given.
pub fn write(title: &str, feeds: &[OpmlFeed]) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n  <head>\n",
    );
    s.push_str(&format!(
        "    <title>{}</title>\n  </head>\n  <body>\n",
        escape(title)
    ));
    let line = |f: &OpmlFeed, indent: &str| {
        let name = escape(&f.name);
        let site = f
            .site
            .as_deref()
            .map(|h| format!(" htmlUrl=\"{}\"", escape(h)))
            .unwrap_or_default();
        format!(
            "{indent}<outline type=\"rss\" text=\"{name}\" title=\"{name}\" xmlUrl=\"{}\"{site}/>\n",
            escape(&f.url)
        )
    };
    for f in feeds.iter().filter(|f| f.folder.is_none()) {
        s.push_str(&line(f, "    "));
    }
    let mut folders: Vec<&str> = Vec::new();
    for f in feeds {
        if let Some(n) = f.folder.as_deref() {
            if !folders.contains(&n) {
                folders.push(n);
            }
        }
    }
    for folder in folders {
        let n = escape(folder);
        s.push_str(&format!("    <outline text=\"{n}\" title=\"{n}\">\n"));
        for f in feeds.iter().filter(|f| f.folder.as_deref() == Some(folder)) {
            s.push_str(&line(f, "      "));
        }
        s.push_str("    </outline>\n");
    }
    s.push_str("  </body>\n</opml>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> Vec<u8> {
        std::fs::read(format!("{}/tests/opml/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    #[test]
    fn feedly() {
        let f = read(&file("feedly.opml")).unwrap();
        assert_eq!(f.len(), 3);
        assert_eq!(f[0].folder.as_deref(), Some("Australia"));
        assert_eq!(f[0].name, "ABC News");
        assert_eq!(f[0].url, "https://www.abc.net.au/news/feed/51120/rss.xml");
        assert_eq!(f[2].folder.as_deref(), Some("Tech"));
    }

    #[test]
    fn inoreader_with_a_deeper_level() {
        let f = read(&file("inoreader.opml")).unwrap();
        assert_eq!(f.len(), 3);
        assert_eq!(f[0].folder, None);
        assert_eq!(f[1].folder.as_deref(), Some("Tech › Linux"));
        assert_eq!(f[1].site.as_deref(), Some("https://lwn.net"));
        assert_eq!(f[2].name, "F-Droid");
    }

    #[test]
    fn nextcloud_news() {
        let f = read(&file("nextcloud.opml")).unwrap();
        assert_eq!(f.len(), 2);
        assert_eq!(f[0].name, "selfh.st");
        assert_eq!(f[0].folder.as_deref(), Some("Self-hosting"));
        // an outline without xmlUrl isn't a feed
        assert!(f.iter().all(|x| !x.url.is_empty()));
    }

    #[test]
    fn not_opml() {
        assert_eq!(read(b"<rss></rss>"), None);
        assert_eq!(read(b""), None);
    }

    #[test]
    fn duplicates_and_the_message() {
        let f = read(&file("feedly.opml")).unwrap();
        let have = vec![crate::story::feed_key("https://lwn.net/headlines/rss")];
        let mut twice = f.clone();
        twice.push(f[0].clone());
        let (add, b) = to_add(twice, &have);
        assert_eq!(add.len(), 2);
        assert_eq!(
            b,
            Brought {
                added: 2,
                folders: 1,
                already: 2
            }
        );
        assert_eq!(b.words(), "Added 2 feeds in 1 folder. 2 were already here.");
        assert_eq!(
            Brought {
                added: 42,
                folders: 5,
                already: 3
            }
            .words(),
            "Added 42 feeds in 5 folders. 3 were already here."
        );
        assert_eq!(
            Brought {
                added: 1,
                folders: 0,
                already: 0
            }
            .words(),
            "Added 1 feed."
        );
    }

    #[test]
    fn both_ways() {
        let feeds = vec![
            OpmlFeed {
                url: "https://a.example/rss?x=1&y=2".into(),
                name: "A & B".into(),
                site: None,
                folder: None,
            },
            OpmlFeed {
                url: "https://lwn.net/headlines/rss".into(),
                name: "LWN.net".into(),
                site: Some("https://lwn.net".into()),
                folder: Some("Open source".into()),
            },
            OpmlFeed {
                url: "https://f-droid.org/feed.xml".into(),
                name: "F-Droid".into(),
                site: None,
                folder: Some("Open source".into()),
            },
        ];
        let text = write("Plenty News", &feeds);
        assert!(text.contains("xmlUrl=\"https://a.example/rss?x=1&amp;y=2\""));
        assert_eq!(read(text.as_bytes()).unwrap(), feeds);
    }
}
