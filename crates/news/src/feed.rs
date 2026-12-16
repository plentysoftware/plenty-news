//! Reading a feed (design handover §8.1): RSS 0.9x, 1.0 (RDF) and 2.0, Atom 1.0, and JSON Feed 1.0 and 1.1, with
//! podcasts' enclosures and YouTube's `media:` fields. Bad or partial feeds never crash: what's readable is kept, and
//! what went wrong is said in plain words ([`Problem::words`]).

use serde_json::Value;

use crate::dates;
use crate::xml::{self, Node};

/// The biggest feed read (handover §8.1).
pub const MAX_FEED_BYTES: usize = 10 * 1024 * 1024;

/// The kind of feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// RSS 0.9x or 2.0.
    Rss,
    /// RSS 1.0 (RDF).
    Rdf,
    /// Atom 1.0.
    Atom,
    /// JSON Feed 1.0 or 1.1.
    Json,
}

/// What went wrong reading a feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// It's an ordinary web page, not a feed.
    NotAFeed,
    /// Bigger than [`MAX_FEED_BYTES`].
    TooBig,
    /// It stopped part way; what came before is kept.
    CutShort,
    /// Some stories had nothing to show and were left out.
    EmptyStories,
}

impl Problem {
    /// The plain words for it (never a code).
    pub fn words(self) -> &'static str {
        match self {
            Problem::NotAFeed => "This address isn't a feed. It's an ordinary web page.",
            Problem::TooBig => "This feed is too big to read (more than 10 MB).",
            Problem::CutShort => {
                "This feed stopped part way through. News kept the stories it could read."
            }
            Problem::EmptyStories => "Some stories in this feed were empty and were left out.",
        }
    }
}

/// A podcast episode's audio (or any enclosure).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Enclosure {
    /// The file's address.
    pub url: String,
    /// Its type (`audio/mpeg`).
    pub kind: String,
    /// Its size in bytes, when said.
    pub length: Option<i64>,
}

impl Enclosure {
    /// Audio (a podcast episode).
    pub fn is_audio(&self) -> bool {
        self.kind.starts_with("audio/")
            || [".mp3", ".m4a", ".ogg", ".opus", ".aac"].iter().any(|e| {
                self.url
                    .to_lowercase()
                    .split('?')
                    .next()
                    .unwrap_or("")
                    .ends_with(e)
            })
    }
}

/// One story as the feed gave it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    /// The GUID or Atom id, as given.
    pub id: Option<String>,
    /// The headline (plain text).
    pub title: String,
    /// The story's own page, made whole.
    pub link: Option<String>,
    /// The short version (HTML or text, as the feed sent it).
    pub summary: String,
    /// The full content, when the feed sends it (HTML).
    pub content: Option<String>,
    /// The writer.
    pub author: Option<String>,
    /// When it was posted, ms since 1970.
    pub published: Option<i64>,
    /// When it last changed.
    pub updated: Option<i64>,
    /// The story's picture.
    pub picture: Option<String>,
    /// The audio or other enclosure.
    pub enclosure: Option<Enclosure>,
    /// A podcast episode's length in seconds.
    pub duration_secs: Option<i64>,
    /// A podcast episode's number.
    pub episode: Option<i64>,
}

/// A read feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feed {
    /// Its kind.
    pub kind: Kind,
    /// Its name.
    pub title: String,
    /// The website it belongs to.
    pub site: Option<String>,
    /// Its description.
    pub description: String,
    /// Its picture or icon.
    pub icon: Option<String>,
    /// The stories, in the feed's order.
    pub items: Vec<Item>,
    /// What went wrong (the feed is still read).
    pub problems: Vec<Problem>,
}

impl Feed {
    /// Whether it's a podcast (most stories have audio).
    pub fn is_podcast(&self) -> bool {
        let audio = self
            .items
            .iter()
            .filter(|i| i.enclosure.as_ref().is_some_and(Enclosure::is_audio))
            .count();
        audio > 0 && audio * 2 >= self.items.len()
    }

    /// About how many stories a day, from the dates in the feed (0 when it can't tell).
    pub fn per_day(&self) -> f64 {
        let mut times: Vec<i64> = self.items.iter().filter_map(|i| i.published).collect();
        times.sort_unstable();
        match (times.first(), times.last()) {
            (Some(a), Some(b)) if b > a && times.len() > 1 => {
                let days = (b - a) as f64 / 86_400_000.0;
                (times.len() - 1) as f64 / days.max(1.0 / 24.0)
            }
            _ => 0.0,
        }
    }
}

/// Reads a feed. `base`: the feed's own address, to make links whole.
pub fn parse(bytes: &[u8], base: &str) -> Result<Feed, Problem> {
    if bytes.len() > MAX_FEED_BYTES {
        return Err(Problem::TooBig);
    }
    let text = xml::decode(bytes);
    let start = text.trim_start();
    if start.starts_with('{') {
        return parse_json(start, base);
    }
    let tree = xml::read(&text);
    let root = &tree.root;
    let mut feed = match root.local() {
        "rss" => {
            let ch = root.child("channel").ok_or(Problem::NotAFeed)?;
            rss(ch, ch.all("item").collect(), Kind::Rss, base)
        }
        "rdf" => {
            let ch = root.child("channel").cloned().unwrap_or_default();
            rss(&ch, root.all("item").collect(), Kind::Rdf, base)
        }
        "feed" => atom(root, base),
        _ => return Err(Problem::NotAFeed),
    };
    if tree.cut_short {
        feed.problems.push(Problem::CutShort);
    }
    let before = feed.items.len();
    feed.items.retain(|i| {
        !i.title.is_empty()
            || !i.summary.trim().is_empty()
            || i.link.is_some()
            || i.enclosure.is_some()
    });
    if feed.items.len() < before {
        feed.problems.push(Problem::EmptyStories);
    }
    Ok(feed)
}

/// Makes `href` whole against `base`.
pub fn whole(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() {
        return None;
    }
    match url::Url::parse(base).and_then(|b| b.join(href)) {
        Ok(u) => Some(u.to_string()),
        Err(_) => url::Url::parse(href).ok().map(|u| u.to_string()),
    }
}

/// Plain text from a title that may hold HTML or entities.
pub fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    xml::unescape(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn rss(ch: &Node, items: Vec<&Node>, kind: Kind, base: &str) -> Feed {
    let site = ch
        .text_of("link")
        .or_else(|| atom_link(ch, "alternate"))
        .and_then(|l| whole(base, &l));
    let icon = ch
        .child("image")
        .and_then(|i| i.text_of("url"))
        .or_else(|| {
            ch.child("itunes:image")
                .and_then(|i| i.attr("href").map(String::from))
        })
        .and_then(|l| whole(base, &l));
    let link_base = site.clone().unwrap_or_else(|| base.to_string());
    Feed {
        kind,
        title: plain(&ch.text_of("title").unwrap_or_default()),
        site,
        description: plain(&ch.text_of("description").unwrap_or_default()),
        icon,
        items: items.into_iter().map(|n| rss_item(n, &link_base)).collect(),
        problems: Vec::new(),
    }
}

fn atom_link(n: &Node, rel: &str) -> Option<String> {
    n.all("link")
        .find(|l| l.attr("rel").unwrap_or("alternate") == rel && l.attr("href").is_some())
        .and_then(|l| l.attr("href").map(String::from))
}

fn media_picture(n: &Node, base: &str) -> Option<String> {
    let group = n.child("media:group");
    let from = |n: &Node| {
        n.child("media:thumbnail")
            .and_then(|t| t.attr("url"))
            .or_else(|| {
                n.all("media:content")
                    .find(|c| {
                        c.attr("medium") == Some("image")
                            || c.attr("type").is_some_and(|t| t.starts_with("image/"))
                    })
                    .and_then(|c| c.attr("url"))
            })
            .map(String::from)
    };
    from(n)
        .or_else(|| group.and_then(from))
        .or_else(|| {
            n.child("itunes:image")
                .and_then(|i| i.attr("href").map(String::from))
        })
        .and_then(|u| whole(base, &u))
}

fn enclosure(n: &Node, base: &str) -> Option<Enclosure> {
    let e = n.child("enclosure")?;
    Some(Enclosure {
        url: whole(base, e.attr("url")?)?,
        kind: e.attr("type").unwrap_or("").to_string(),
        length: e.attr("length").and_then(|l| l.trim().parse().ok()),
    })
}

/// `hh:mm:ss`, `mm:ss` or seconds.
fn duration(s: &str) -> Option<i64> {
    let mut total = 0i64;
    for part in s.trim().split(':') {
        total = total * 60 + part.trim().parse::<f64>().ok()? as i64;
    }
    Some(total)
}

fn rss_item(n: &Node, base: &str) -> Item {
    let enclosure = enclosure(n, base);
    let picture = media_picture(n, base).or_else(|| {
        enclosure
            .as_ref()
            .filter(|e| e.kind.starts_with("image/"))
            .map(|e| e.url.clone())
    });
    let guid = n.child("guid");
    let link = n
        .text_of("link")
        .or_else(|| atom_link(n, "alternate"))
        .or_else(|| {
            guid.filter(|g| g.attr("ispermalink") != Some("false"))
                .map(|g| g.text.trim().to_string())
                .filter(|g| g.starts_with("http"))
        })
        .and_then(|l| whole(base, &l));
    let id = guid
        .map(|g| g.text.trim().to_string())
        .or_else(|| n.attr("rdf:about").map(String::from))
        .filter(|s| !s.is_empty());
    Item {
        id,
        title: plain(&n.text_of("title").unwrap_or_default()),
        link,
        summary: n
            .text_of("description")
            .or_else(|| n.text_of("itunes:summary"))
            .unwrap_or_default(),
        content: n.text_of("content:encoded"),
        author: n
            .text_of("dc:creator")
            .or_else(|| n.text_of("author"))
            .or_else(|| n.text_of("itunes:author"))
            .map(|a| plain(&a)),
        published: n
            .text_of("pubdate")
            .or_else(|| n.text_of("dc:date"))
            .and_then(|d| dates::parse(&d)),
        updated: None,
        picture,
        duration_secs: n.text_of("itunes:duration").and_then(|d| duration(&d)),
        episode: n.text_of("itunes:episode").and_then(|e| e.parse().ok()),
        enclosure: enclosure.filter(|e| !e.kind.starts_with("image/")),
    }
}

/// An Atom text construct: `html` and `text` as given, `xhtml` written back as HTML.
fn atom_text(n: &Node) -> String {
    if n.attr("type") == Some("xhtml") {
        n.inner_xml().trim().to_string()
    } else {
        n.text.trim().to_string()
    }
}

fn atom(root: &Node, base: &str) -> Feed {
    let site = atom_link(root, "alternate").and_then(|l| whole(base, &l));
    Feed {
        kind: Kind::Atom,
        title: plain(&root.child("title").map(atom_text).unwrap_or_default()),
        description: plain(&root.child("subtitle").map(atom_text).unwrap_or_default()),
        icon: root
            .text_of("icon")
            .or_else(|| root.text_of("logo"))
            .and_then(|l| whole(base, &l)),
        items: root
            .all("entry")
            .map(|e| atom_entry(e, site.as_deref().unwrap_or(base)))
            .collect(),
        site,
        problems: Vec::new(),
    }
}

fn atom_entry(n: &Node, base: &str) -> Item {
    let group = n.child("media:group");
    let summary = n
        .child("summary")
        .map(atom_text)
        .or_else(|| group.and_then(|g| g.text_of("media:description")))
        .unwrap_or_default();
    let enclosure = n
        .all("link")
        .find(|l| l.attr("rel") == Some("enclosure"))
        .and_then(|l| {
            Some(Enclosure {
                url: whole(base, l.attr("href")?)?,
                kind: l.attr("type").unwrap_or("").to_string(),
                length: l.attr("length").and_then(|v| v.parse().ok()),
            })
        });
    Item {
        id: n.text_of("id"),
        title: plain(&n.child("title").map(atom_text).unwrap_or_default()),
        link: atom_link(n, "alternate").and_then(|l| whole(base, &l)),
        summary,
        content: n.child("content").map(atom_text).filter(|c| !c.is_empty()),
        author: n
            .child("author")
            .and_then(|a| a.text_of("name"))
            .map(|a| plain(&a)),
        published: n
            .text_of("published")
            .or_else(|| n.text_of("updated"))
            .and_then(|d| dates::parse(&d)),
        updated: n.text_of("updated").and_then(|d| dates::parse(&d)),
        picture: media_picture(n, base),
        enclosure,
        duration_secs: None,
        episode: None,
    }
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k)
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn parse_json(text: &str, base: &str) -> Result<Feed, Problem> {
    let v: Value = serde_json::from_str(text).map_err(|_| Problem::NotAFeed)?;
    let version = s(&v, "version").unwrap_or_default();
    if !version.starts_with("https://jsonfeed.org/version/") {
        return Err(Problem::NotAFeed);
    }
    let site = s(&v, "home_page_url").and_then(|l| whole(base, &l));
    let link_base = site.clone().unwrap_or_else(|| base.to_string());
    let items = v
        .get("items")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|i| json_item(i, &link_base)).collect())
        .unwrap_or_default();
    Ok(Feed {
        kind: Kind::Json,
        title: s(&v, "title").map(|t| plain(&t)).unwrap_or_default(),
        description: s(&v, "description").unwrap_or_default(),
        icon: s(&v, "icon")
            .or_else(|| s(&v, "favicon"))
            .and_then(|l| whole(base, &l)),
        site,
        items,
        problems: Vec::new(),
    })
}

fn json_item(i: &Value, base: &str) -> Item {
    // 1.1 has `authors`, 1.0 `author`
    let author = i
        .get("authors")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .or_else(|| i.get("author"))
        .and_then(|a| s(a, "name"));
    let enclosure = i
        .get("attachments")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|a| {
            Some(Enclosure {
                url: whole(base, &s(a, "url")?)?,
                kind: s(a, "mime_type").unwrap_or_default(),
                length: a.get("size_in_bytes").and_then(Value::as_i64),
            })
        });
    let id = match i.get("id") {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    };
    let duration_secs = i
        .get("attachments")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|a| a.get("duration_in_seconds"))
        .and_then(Value::as_f64)
        .map(|d| d as i64);
    Item {
        id: id.filter(|s| !s.is_empty()),
        title: s(i, "title").map(|t| plain(&t)).unwrap_or_default(),
        link: s(i, "url")
            .or_else(|| s(i, "external_url"))
            .and_then(|l| whole(base, &l)),
        summary: s(i, "summary").unwrap_or_default(),
        content: s(i, "content_html").or_else(|| {
            s(i, "content_text").map(|t| {
                t.split("\n\n")
                    .map(|p| format!("<p>{}</p>", xml::escape(p.trim())))
                    .collect()
            })
        }),
        author,
        published: s(i, "date_published").and_then(|d| dates::parse(&d)),
        updated: s(i, "date_modified").and_then(|d| dates::parse(&d)),
        picture: s(i, "image")
            .or_else(|| s(i, "banner_image"))
            .and_then(|l| whole(base, &l)),
        enclosure,
        duration_secs,
        episode: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> Vec<u8> {
        let path = format!("{}/tests/feeds/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|_| panic!("{path}"))
    }

    #[test]
    fn abc_rss() {
        let f = parse(
            &file("abc.xml"),
            "https://www.abc.net.au/news/feed/51120/rss.xml",
        )
        .unwrap();
        assert_eq!(f.kind, Kind::Rss);
        assert_eq!(f.title, "Just In");
        assert_eq!(
            f.site.as_deref(),
            Some("https://www.abc.net.au/news/justin")
        );
        assert_eq!(f.items.len(), 3);
        let a = &f.items[0];
        assert_eq!(
            a.title,
            "Cyclone warning for the Queensland coast as system deepens"
        );
        assert_eq!(
            a.id.as_deref(),
            Some("https://www.abc.net.au/news/105712345")
        );
        assert_eq!(a.published, Some(1_797_205_200_000));
        assert_eq!(
            a.picture.as_deref(),
            Some("https://live-production.wcms.abc-cdn.net.au/pic-1.jpg")
        );
        assert_eq!(a.author.as_deref(), Some("Sam Writer"));
        assert!(f.problems.is_empty());
        assert!(f.per_day() > 0.0);
    }

    #[test]
    fn lwn_rss_1_rdf() {
        let f = parse(&file("lwn.rdf"), "https://lwn.net/headlines/rss").unwrap();
        assert_eq!(f.kind, Kind::Rdf);
        assert_eq!(f.title, "LWN.net");
        assert_eq!(f.items.len(), 2);
        assert_eq!(
            f.items[0].id.as_deref(),
            Some("https://lwn.net/Articles/1001/")
        );
        assert_eq!(
            f.items[0].link.as_deref(),
            Some("https://lwn.net/Articles/1001/")
        );
        assert!(f.items[0].published.is_some());
    }

    #[test]
    fn fdroid_atom() {
        let f = parse(&file("fdroid.atom"), "https://f-droid.org/feed.xml").unwrap();
        assert_eq!(f.kind, Kind::Atom);
        assert_eq!(f.title, "F-Droid");
        assert_eq!(f.site.as_deref(), Some("https://f-droid.org/"));
        let e = &f.items[0];
        assert_eq!(
            e.id.as_deref(),
            Some("https://f-droid.org/2026/12/10/twif.html")
        );
        assert_eq!(
            e.link.as_deref(),
            Some("https://f-droid.org/2026/12/10/twif.html")
        );
        assert_eq!(e.author.as_deref(), Some("F-Droid team"));
        assert!(e.content.as_deref().unwrap().contains("<p>This week"));
        // xhtml content comes back as HTML
        assert_eq!(
            f.items[1].content.as_deref(),
            Some("<div><p>Short &amp; sweet</p></div>")
        );
    }

    #[test]
    fn json_feed_1_1() {
        let f = parse(&file("feed.json"), "https://example.org/feed.json").unwrap();
        assert_eq!(f.kind, Kind::Json);
        assert_eq!(f.title, "Example Blog");
        assert_eq!(f.items.len(), 2);
        assert_eq!(f.items[0].id.as_deref(), Some("2"));
        assert_eq!(f.items[0].author.as_deref(), Some("Ann"));
        assert_eq!(
            f.items[1].content.as_deref(),
            Some("<p>Plain one.</p><p>Plain two.</p>")
        );
        assert_eq!(
            f.items[0].link.as_deref(),
            Some("https://example.org/posts/2")
        );
    }

    #[test]
    fn bom_http_feed() {
        let f = parse(
            &file("bom.xml"),
            "http://www.bom.gov.au/fwo/IDZ00056.warnings_qld.xml",
        )
        .unwrap();
        assert_eq!(f.items.len(), 2);
        assert!(f.items[0]
            .link
            .as_deref()
            .unwrap()
            .starts_with("http://www.bom.gov.au/"));
    }

    #[test]
    fn latin1_feed() {
        let f = parse(&file("latin1.xml"), "https://c.example/rss").unwrap();
        assert_eq!(f.title, "Café news");
        assert_eq!(f.items[0].title, "Café opens");
    }

    #[test]
    fn youtube_channel() {
        let f = parse(
            &file("youtube.xml"),
            "https://www.youtube.com/feeds/videos.xml?channel_id=UC1",
        )
        .unwrap();
        let v = &f.items[0];
        assert_eq!(v.id.as_deref(), Some("yt:video:abc123"));
        assert_eq!(
            v.picture.as_deref(),
            Some("https://i1.ytimg.com/vi/abc123/hqdefault.jpg")
        );
        assert_eq!(v.summary, "A video about feeds.");
        assert_eq!(
            v.link.as_deref(),
            Some("https://www.youtube.com/watch?v=abc123")
        );
    }

    #[test]
    fn podcast() {
        let f = parse(&file("podcast.xml"), "https://pod.example/feed").unwrap();
        assert!(f.is_podcast());
        let e = &f.items[0];
        let enc = e.enclosure.as_ref().unwrap();
        assert_eq!(enc.url, "https://pod.example/ep142.mp3");
        assert_eq!(enc.length, Some(56_000_000));
        assert_eq!(e.duration_secs, Some(58 * 60));
        assert_eq!(e.episode, Some(142));
        assert_eq!(f.icon.as_deref(), Some("https://pod.example/art.jpg"));
    }

    #[test]
    fn broken_feeds_keep_what_they_can() {
        let f = parse(&file("broken.xml"), "https://b.example/rss").unwrap();
        assert!(f.problems.contains(&Problem::CutShort));
        assert_eq!(f.items.len(), 2);
        assert_eq!(f.items[0].title, "Fine one & more");
    }

    #[test]
    fn web_pages_and_rubbish_arent_feeds() {
        assert_eq!(
            parse(
                b"<!doctype html><html><head><title>x</title></head></html>",
                "https://a/"
            ),
            Err(Problem::NotAFeed)
        );
        assert_eq!(parse(b"", "https://a/"), Err(Problem::NotAFeed));
        assert_eq!(parse(b"{\"a\":1}", "https://a/"), Err(Problem::NotAFeed));
        assert_eq!(
            parse(&[0xff, 0xfe, 0x00, 0x3c], "https://a/"),
            Err(Problem::NotAFeed)
        );
    }

    #[test]
    fn huge_feeds_are_refused_and_many_items_are_fine() {
        let big = vec![b' '; MAX_FEED_BYTES + 1];
        assert_eq!(parse(&big, "https://a/"), Err(Problem::TooBig));
        let mut s = String::from("<rss><channel><title>Many</title>");
        for n in 0..5000 {
            s.push_str(&format!(
                "<item><title>Story {n}</title><guid>g{n}</guid></item>"
            ));
        }
        s.push_str("</channel></rss>");
        assert_eq!(parse(s.as_bytes(), "https://a/").unwrap().items.len(), 5000);
    }

    #[test]
    fn titles_lose_their_html() {
        assert_eq!(
            plain("  <b>Big</b> &amp; small\n news "),
            "Big & small news"
        );
    }

    #[test]
    fn durations() {
        assert_eq!(duration("58:00"), Some(3480));
        assert_eq!(duration("1:02:03"), Some(3723));
        assert_eq!(duration("95"), Some(95));
        assert_eq!(duration("soon"), None);
    }
}
