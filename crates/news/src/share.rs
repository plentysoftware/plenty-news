//! The text format for sharing feeds (design handover §9.3), in QR codes and Send to a device nearby:
//! `PLENTYNEWS1:` and base64url JSON `{"v":1,"feeds":[{"url":…,"name":…}],"folder":{"name":…,"icon":…,"colour":…}}`.
//! A plain feed address in a QR code works too.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::{Deserialize, Serialize};

/// The start of the text.
pub const PREFIX: &str = "PLENTYNEWS1:";

/// A feed being shared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedFeed {
    /// Its address.
    pub url: String,
    /// Its name.
    #[serde(default)]
    pub name: String,
}

/// A folder's look, when a folder is shared.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedFolder {
    /// Its name.
    pub name: String,
    /// Its icon's key.
    #[serde(default)]
    pub icon: String,
    /// Its colour, `#RRGGBB`.
    #[serde(default)]
    pub colour: String,
}

/// What's shared: one feed, or a folder with its feeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shared {
    /// The format's version (1).
    pub v: u32,
    /// The feeds.
    pub feeds: Vec<SharedFeed>,
    /// The folder, when a folder is shared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<SharedFolder>,
}

/// Writes the text.
pub fn encode(shared: &Shared) -> String {
    let json = serde_json::to_vec(shared).unwrap_or_default();
    format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(json))
}

/// Reads the text, or a plain feed address. None when it's neither.
///
/// ```
/// use news::share::decode;
/// let s = decode("https://lwn.net/headlines/rss").unwrap();
/// assert_eq!(s.feeds[0].url, "https://lwn.net/headlines/rss");
/// assert!(decode("hello").is_none());
/// ```
pub fn decode(text: &str) -> Option<Shared> {
    let t = text.trim();
    if let Some(rest) = t.strip_prefix(PREFIX) {
        let bytes = URL_SAFE_NO_PAD.decode(rest.trim_end_matches('=')).ok()?;
        let s: Shared = serde_json::from_slice(&bytes).ok()?;
        let ok = s.v == 1
            && !s.feeds.is_empty()
            && s.feeds.len() <= 500
            && s.feeds
                .iter()
                .all(|f| f.url.starts_with("http://") || f.url.starts_with("https://"));
        return ok.then_some(s);
    }
    let url = crate::check::from_feed_scheme(t);
    (url.starts_with("https://") || url.starts_with("http://"))
        .then(|| url::Url::parse(&url).ok())
        .flatten()
        .map(|u| Shared {
            v: 1,
            feeds: vec![SharedFeed {
                url: u.to_string(),
                name: String::new(),
            }],
            folder: None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways() {
        let s = Shared {
            v: 1,
            feeds: vec![
                SharedFeed {
                    url: "https://www.abc.net.au/news/feed/51120/rss.xml".into(),
                    name: "ABC News · Just In".into(),
                },
                SharedFeed {
                    url: "https://www.sbs.com.au/news/topic/latest/feed".into(),
                    name: "SBS News".into(),
                },
            ],
            folder: Some(SharedFolder {
                name: "Australian news".into(),
                icon: "newspaper".into(),
                colour: "#2E8B57".into(),
            }),
        };
        let text = encode(&s);
        assert!(text.starts_with("PLENTYNEWS1:"));
        assert!(!text.contains('+') && !text.contains('/') && !text.contains('='));
        assert_eq!(decode(&text), Some(s));
    }

    #[test]
    fn a_known_text() {
        // {"v":1,"feeds":[{"url":"https://lwn.net/headlines/rss","name":"LWN.net"}]}
        let text = "PLENTYNEWS1:eyJ2IjoxLCJmZWVkcyI6W3sidXJsIjoiaHR0cHM6Ly9sd24ubmV0L2hlYWRsaW5lcy9yc3MiLCJuYW1lIjoiTFdOLm5ldCJ9XX0";
        let s = decode(text).unwrap();
        assert_eq!(s.feeds[0].name, "LWN.net");
        assert_eq!(s.folder, None);
    }

    #[test]
    fn rubbish_is_refused() {
        assert!(decode("PLENTYNEWS1:!!!").is_none());
        let bad = format!(
            "{PREFIX}{}",
            URL_SAFE_NO_PAD.encode(br#"{"v":1,"feeds":[{"url":"javascript:x"}]}"#)
        );
        assert!(decode(&bad).is_none());
        let empty = format!(
            "{PREFIX}{}",
            URL_SAFE_NO_PAD.encode(br#"{"v":1,"feeds":[]}"#)
        );
        assert!(decode(&empty).is_none());
        let v2 = format!(
            "{PREFIX}{}",
            URL_SAFE_NO_PAD.encode(br#"{"v":2,"feeds":[{"url":"https://a/"}]}"#)
        );
        assert!(decode(&v2).is_none());
    }
}
