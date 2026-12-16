//! The bundles on Add a feed (design handover §8.9): kept as data (`data/bundles.json`) with the date they were
//! checked. A feed that fails on the phone during the checks is taken out of the file, and the change written in
//! STATUS.

use serde::Deserialize;

/// A feed in a bundle.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BundleFeed {
    /// Its name.
    pub name: String,
    /// Its address.
    pub url: String,
}

/// A bundle: one folder of feeds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Bundle {
    /// Its key.
    pub key: String,
    /// Its name, which becomes the folder's.
    pub name: String,
    /// The folder's icon (a Plenty Core thing icon).
    pub icon: String,
    /// The folder's colour (a Plenty Core thing colour, by name).
    pub colour: String,
    /// Its feeds.
    pub feeds: Vec<BundleFeed>,
}

#[derive(Deserialize)]
struct File {
    checked: String,
    bundles: Vec<Bundle>,
}

const DATA: &str = include_str!("../data/bundles.json");

/// Every bundle, in order.
pub fn all() -> Vec<Bundle> {
    serde_json::from_str::<File>(DATA)
        .map(|f| f.bundles)
        .unwrap_or_default()
}

/// The date the bundles were checked (`2026-12-14`).
pub fn checked() -> String {
    serde_json::from_str::<File>(DATA)
        .map(|f| f.checked)
        .unwrap_or_default()
}

/// A bundle by key.
pub fn by_key(key: &str) -> Option<Bundle> {
    all().into_iter().find(|b| b.key == key)
}

/// "5 feeds".
pub fn feeds_words(n: usize) -> String {
    if n == 1 {
        "1 feed".into()
    } else {
        format!("{n} feeds")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_bundles_all_whole_addresses() {
        let b = all();
        assert_eq!(b.len(), 5);
        assert_eq!(checked(), "2026-12-17");
        assert_eq!(by_key("australian-news").unwrap().feeds.len(), 5);
        for bundle in &b {
            assert!(!bundle.feeds.is_empty());
            for f in &bundle.feeds {
                assert!(url::Url::parse(&f.url).is_ok(), "{}", f.url);
            }
        }
        // SBS's old feed stopped in August 2026
        assert!(b
            .iter()
            .flat_map(|x| &x.feeds)
            .all(|f| f.url != "https://www.sbs.com.au/news/feed"));
        // the BoM's feed is the one plain-http feed: the warning shows for it
        let plain: Vec<&str> = b
            .iter()
            .flat_map(|x| &x.feeds)
            .filter(|f| f.url.starts_with("http://"))
            .map(|f| f.name.as_str())
            .collect();
        assert_eq!(plain, vec!["BoM · Weather warnings for Queensland"]);
    }
}
