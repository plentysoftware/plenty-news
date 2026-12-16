//! Stories (design handover §8.2): keys every device agrees on, links cleaned of tracking bits, the same story from
//! two feeds shown once, reading time, and hidden and watch words.

use sha2::{Digest, Sha256};

use crate::feed::{plain, Item};

/// How much of a story's first lines hidden and watch words look at.
pub const WORDS_LOOK_AT: usize = 300;

/// A short, id-safe hash (24 hex characters) of some text.
pub fn short_hash(text: &str) -> String {
    let d = Sha256::digest(text.as_bytes());
    d.iter().take(12).map(|b| format!("{b:02x}")).collect()
}

/// A feed's key: the hash of its address (records `<personId>.feed.<urlHash>`). The address is compared without
/// its scheme's case, a trailing `/`, or a `www.`, so the same feed typed two ways is one feed.
///
/// ```
/// use news::story::feed_key;
/// assert_eq!(feed_key("https://LWN.net/headlines/rss"), feed_key("https://www.lwn.net/headlines/rss/"));
/// ```
pub fn feed_key(url: &str) -> String {
    short_hash(&same_address(url))
}

/// An address as compared: lower-case scheme and host, no `www.`, no trailing `/`, no `#…`.
pub fn same_address(url: &str) -> String {
    match url::Url::parse(url.trim()) {
        Ok(mut u) => {
            u.set_fragment(None);
            let host = u.host_str().unwrap_or("").to_lowercase();
            let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
            let path = u.path().trim_end_matches('/').to_string();
            let q = u.query().map(|q| format!("?{q}")).unwrap_or_default();
            format!("{}://{host}{path}{q}", u.scheme())
        }
        Err(_) => url.trim().to_lowercase(),
    }
}

/// A link with its tracking bits taken out (handover §8.2, Core's `plenty_links::clean`).
pub fn clean_link(url: &str) -> String {
    plenty_links::clean::clean(url).url
}

/// A story's key (handover §8.2): the GUID or Atom id when there is one, otherwise the cleaned link, otherwise the
/// title and date; hashed with the feed's key, so the same story has the same key on every device.
pub fn story_key(feed_key: &str, item: &Item) -> String {
    let basis = match (&item.id, &item.link) {
        (Some(id), _) if !id.trim().is_empty() => format!("id:{}", id.trim()),
        (_, Some(link)) => format!("link:{}", same_address(&clean_link(link))),
        _ => format!(
            "title:{}|{}",
            item.title.trim(),
            item.published.map(|p| p.to_string()).unwrap_or_default()
        ),
    };
    short_hash(&format!("{feed_key}\n{basis}"))
}

/// The key that finds the same story in two feeds: its cleaned link (None without a link).
pub fn same_story_key(item: &Item) -> Option<String> {
    item.link.as_deref().map(|l| same_address(&clean_link(l)))
}

/// Minutes to read some HTML or text: words ÷ 230, rounded up, at least 1 (handover §8.2).
pub fn reading_minutes(html: &str) -> usize {
    plenty_links::readable::reading_minutes(plain(html).split_whitespace().count())
}

/// The text hidden and watch words look at: the headline and the first 300 characters of the short version.
pub fn words_text(title: &str, summary: &str) -> String {
    let first: String = plain(summary).chars().take(WORDS_LOOK_AT).collect();
    format!("{title} {first}")
}

/// Text made ready for whole-word matching: lower case, letters and digits only, one space between, a space at
/// each end.
fn fold(s: &str) -> String {
    let words: Vec<String> = s
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    format!(" {} ", words.join(" "))
}

/// Whether `text` mentions `word` (handover §8.2): whole words only, ignoring case; a phrase matches as a phrase.
///
/// ```
/// use news::story::mentions;
/// assert!(mentions("Cyclone Alfred nears the coast", "cyclone"));
/// assert!(!mentions("Cyclones and more", "cyclone"));
/// assert!(mentions("A new cost-of-living payment", "cost of living"));
/// ```
pub fn mentions(text: &str, word: &str) -> bool {
    let w = fold(word);
    w.trim() != "" && fold(text).contains(&w)
}

/// A hidden or watch word with where it counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// The word or phrase.
    pub word: String,
    /// None: everywhere; otherwise a folder id or a feed key.
    pub scope: Option<String>,
}

/// The first word that hides a story from `feed` in `folder`, if any.
pub fn hidden_by<'a>(
    words: &'a [Word],
    feed: &str,
    folder: Option<&str>,
    title: &str,
    summary: &str,
) -> Option<&'a Word> {
    let text = words_text(title, summary);
    words.iter().find(|w| {
        let counts = match w.scope.as_deref() {
            None => true,
            Some(s) => s == feed || Some(s) == folder,
        };
        counts && mentions(&text, &w.word)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: Option<&str>, link: Option<&str>, title: &str) -> Item {
        Item {
            id: id.map(String::from),
            link: link.map(String::from),
            title: title.into(),
            published: Some(5),
            ..Item::default()
        }
    }

    #[test]
    fn keys_are_stable_and_depend_on_the_feed() {
        let f = feed_key("https://www.abc.net.au/news/feed/51120/rss.xml");
        let a = item(Some("g1"), Some("https://e.com/a"), "A");
        let k = story_key(&f, &a);
        assert_eq!(k.len(), 24);
        // pinned: every device and every later version must give these
        assert_eq!(f, "a730f527a67832324a441df5");
        assert_eq!(k, "b70c3e59580f057e489f8825");
        // the same on every device, run after run
        assert_eq!(k, story_key(&f, &a.clone()));
        assert_ne!(k, story_key(&feed_key("https://other.example/rss"), &a));
        // the GUID wins over a changed link and title
        assert_eq!(
            k,
            story_key(&f, &item(Some("g1"), Some("https://e.com/b"), "B"))
        );
    }

    #[test]
    fn without_a_guid_the_cleaned_link_then_title_and_date() {
        let f = feed_key("https://x.example/rss");
        let a = story_key(&f, &item(None, Some("https://e.com/a?utm_source=rss"), "A"));
        let b = story_key(&f, &item(None, Some("https://e.com/a"), "Changed"));
        assert_eq!(a, b);
        let c = story_key(&f, &item(None, None, "Title"));
        assert_eq!(c, story_key(&f, &item(Some("  "), None, "Title")));
        assert_ne!(c, story_key(&f, &item(None, None, "Other")));
    }

    #[test]
    fn same_story_in_two_feeds() {
        let a = item(
            Some("x"),
            Some("https://www.sbs.com.au/news/a?utm_medium=rss&fbclid=1"),
            "A",
        );
        let b = item(Some("y"), Some("https://sbs.com.au/news/a/"), "A");
        assert_eq!(same_story_key(&a), same_story_key(&b));
        assert_eq!(same_story_key(&item(None, None, "t")), None);
    }

    #[test]
    fn links_are_cleaned() {
        assert_eq!(
            clean_link("https://e.com/a?utm_source=x&id=4&gclid=1&mc_cid=2&mc_eid=3&igshid=5"),
            "https://e.com/a?id=4"
        );
        assert_eq!(
            clean_link("https://e.com/a?page=2"),
            "https://e.com/a?page=2"
        );
    }

    #[test]
    fn reading_time() {
        assert_eq!(reading_minutes(""), 1);
        assert_eq!(reading_minutes(&"<p>word </p>".repeat(231)), 2);
    }

    #[test]
    fn hidden_words_by_scope() {
        let words = vec![
            Word {
                word: "Cricket".into(),
                scope: None,
            },
            Word {
                word: "royal family".into(),
                scope: Some("f1".into()),
            },
            Word {
                word: "budget".into(),
                scope: Some("folder-au".into()),
            },
        ];
        assert_eq!(
            hidden_by(&words, "f9", None, "CRICKET: day one", "").map(|w| w.word.as_str()),
            Some("Cricket")
        );
        assert!(hidden_by(&words, "f9", None, "The royal family visits", "").is_none());
        assert!(hidden_by(&words, "f1", None, "The royal family visits", "").is_some());
        assert!(hidden_by(
            &words,
            "f9",
            Some("folder-au"),
            "x",
            "<p>The budget is out</p>"
        )
        .is_some());
        assert!(hidden_by(&words, "f9", None, "Crickets chirp", "").is_none());
        // only the first 300 characters of the short version count
        let long = format!("{} cricket", "a ".repeat(200));
        assert!(hidden_by(&words, "f9", None, "x", &long).is_none());
    }
}
