//! Finding a website's feeds (design handover §8.1): the address as a feed; otherwise the page's
//! `<link rel="alternate">` for RSS, Atom and JSON Feed; otherwise the usual places. A YouTube channel page gives its
//! channel's feed address. Nothing is asked of any search or feed service.

use scraper::{Html, Selector};

use crate::feed::whole;

/// The places tried when a page names no feed, in order.
pub const USUAL_PLACES: [&str; 6] = [
    "/feed",
    "/rss",
    "/rss.xml",
    "/atom.xml",
    "/feed.xml",
    "/index.xml",
];

/// A feed a page names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Its address.
    pub url: String,
    /// The name the page gives it (may be empty).
    pub title: String,
}

/// The feed types a page may name.
const FEED_TYPES: [&str; 5] = [
    "application/rss+xml",
    "application/atom+xml",
    "application/feed+json",
    "application/json",
    "application/rdf+xml",
];

/// Feeds a page names in `<link rel="alternate">`, in the page's order, without repeats. Comment feeds come last.
pub fn in_page(html: &str, page_url: &str) -> Vec<Found> {
    let doc = Html::parse_document(html);
    let Ok(sel) = Selector::parse("link[href]") else {
        return Vec::new();
    };
    let mut found: Vec<Found> = Vec::new();
    for l in doc.select(&sel) {
        let el = l.value();
        let rel = el.attr("rel").unwrap_or("").to_ascii_lowercase();
        let kind = el.attr("type").unwrap_or("").trim().to_ascii_lowercase();
        if !rel.split_whitespace().any(|r| r == "alternate") || !FEED_TYPES.contains(&kind.as_str())
        {
            continue;
        }
        // plain JSON alternates are usually APIs, not feeds, unless they say feed
        let title = el.attr("title").unwrap_or("").trim().to_string();
        let Some(url) = el.attr("href").and_then(|h| whole(page_url, h)) else {
            continue;
        };
        if kind == "application/json" && !url.to_lowercase().contains("feed") {
            continue;
        }
        if !found.iter().any(|f| f.url == url) {
            found.push(Found { url, title });
        }
    }
    found
        .sort_by_key(|f| f.title.to_lowercase().contains("comment") || f.url.contains("/comments"));
    found
}

/// The usual places to try on a website, as whole addresses.
pub fn usual_places(page_url: &str) -> Vec<String> {
    USUAL_PLACES
        .iter()
        .filter_map(|p| whole(page_url, p))
        .collect()
}

/// Whether an address is on YouTube.
pub fn is_youtube(url: &str) -> bool {
    let host = plenty_links::clean::host_of(url);
    host == "youtube.com" || host.ends_with(".youtube.com") || host == "youtu.be"
}

/// A YouTube channel's feed address, from the channel page's HTML (its channel id) or from a `/channel/UC…` address.
///
/// ```
/// use news::find::youtube_feed;
/// assert_eq!(
///     youtube_feed("https://www.youtube.com/channel/UCabc_12345", "").as_deref(),
///     Some("https://www.youtube.com/feeds/videos.xml?channel_id=UCabc_12345")
/// );
/// ```
pub fn youtube_feed(page_url: &str, html: &str) -> Option<String> {
    let from_url = page_url
        .split("/channel/")
        .nth(1)
        .map(|r| r.split(['/', '?', '#']).next().unwrap_or("").to_string());
    let id = from_url.filter(|i| valid_channel(i)).or_else(|| {
        ["\"channelId\":\"", "\"externalId\":\"", "channel_id="]
            .iter()
            .find_map(|marker| {
                let rest = html.split(marker).nth(1)?;
                let id: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                    .collect();
                valid_channel(&id).then_some(id)
            })
    })?;
    Some(format!(
        "https://www.youtube.com/feeds/videos.xml?channel_id={id}"
    ))
}

fn valid_channel(id: &str) -> bool {
    id.starts_with("UC") && id.len() >= 10 && id.len() <= 40
}

/// Whether some text is a web address (or a `feed:` link, or a bare `site.com`) rather than a name to search for.
pub fn looks_like_address(text: &str) -> bool {
    let t = text.trim();
    !t.contains(' ')
        && (t.contains("://")
            || t.starts_with("feed:")
            || t.starts_with("rss:")
            || (t.contains('.') && !t.ends_with('.')))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<!doctype html><html><head>
      <link rel="stylesheet" href="/s.css">
      <link rel="alternate" type="application/rss+xml" title="Comments" href="/comments/feed">
      <link rel="alternate" type="application/rss+xml" title="SBS News · Latest" href="/news/topic/latest/feed">
      <link rel="alternate" type="application/atom+xml" title="Atom" href="https://www.sbs.com.au/news/atom.xml">
      <link rel="alternate" type="application/feed+json" href="/feed.json">
      <link rel="alternate" type="application/json" href="/wp-json/wp/v2/pages/1">
      <link rel="alternate" hreflang="fr" href="/fr/">
      <link rel="alternate" type="application/rss+xml" href="/news/topic/latest/feed">
    </head><body></body></html>"#;

    #[test]
    fn feeds_named_by_a_page() {
        let f = in_page(PAGE, "https://www.sbs.com.au/news/");
        let urls: Vec<&str> = f.iter().map(|f| f.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://www.sbs.com.au/news/topic/latest/feed",
                "https://www.sbs.com.au/news/atom.xml",
                "https://www.sbs.com.au/feed.json",
                "https://www.sbs.com.au/comments/feed",
            ]
        );
        assert_eq!(f[0].title, "SBS News · Latest");
    }

    #[test]
    fn a_page_without_feeds() {
        assert!(in_page(
            "<html><head><title>x</title></head></html>",
            "https://e.com/"
        )
        .is_empty());
        assert!(in_page("not html at all <<<", "https://e.com/").is_empty());
    }

    #[test]
    fn usual_places_are_on_the_website() {
        assert_eq!(
            usual_places("https://selfh.st/some/page"),
            vec![
                "https://selfh.st/feed",
                "https://selfh.st/rss",
                "https://selfh.st/rss.xml",
                "https://selfh.st/atom.xml",
                "https://selfh.st/feed.xml",
                "https://selfh.st/index.xml"
            ]
        );
    }

    #[test]
    fn youtube_channels() {
        let html = r#"<script>var ytInitialData = {"metadata":{"channelMetadataRenderer":{"externalId":"UCxyz_ABC-123"}}}</script>"#;
        assert_eq!(
            youtube_feed("https://www.youtube.com/@someone", html).as_deref(),
            Some("https://www.youtube.com/feeds/videos.xml?channel_id=UCxyz_ABC-123")
        );
        assert_eq!(
            youtube_feed("https://www.youtube.com/@someone", "<html></html>"),
            None
        );
        assert!(is_youtube("https://m.youtube.com/@x"));
        assert!(!is_youtube("https://notyoutube.com/"));
    }

    #[test]
    fn address_or_name() {
        assert!(looks_like_address("lwn.net"));
        assert!(looks_like_address("https://lwn.net/headlines/rss"));
        assert!(looks_like_address("feed://e.com/x"));
        assert!(!looks_like_address("ABC News"));
        assert!(!looks_like_address("news"));
    }
}
