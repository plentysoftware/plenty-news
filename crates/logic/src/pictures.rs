//! Pictures in stories (design handover §7.6, §7.10, §7.14, §8.1, §8.2, §8.4): whether they load now, fetching one
//! through the same checked hops as feeds, and the phone's own cache of them.
//!
//! - Privacy and security › Going online › Pictures in stories (`online_pictures`) off: no picture is ever fetched.
//! - Otherwise the feed's own Pictures choice (Change feed), and while that's "Same as Settings" (none),
//!   Settings › Feeds and updates › Pictures: Always · Only on Wi-Fi · Never.
//! - Tracking pixels are never fetched (Plenty Core's `plenty_links::pixels`), and a picture that turns out to be 2 × 2
//!   or smaller isn't shown (the app checks it when it decodes it).
//! - At most 15 MB a picture; the cache (`pictures/` beside the store, this phone only, never sent) is kept under
//!   [`MAX_CACHE_BYTES`], oldest first, and Settings › Clean-up › Clear stored pictures empties it.

use std::path::{Path, PathBuf};

use crate::keep::{Kept, Settings};
use crate::phone::Net;

/// One picture's limit (handover §8.1).
pub const MAX_PICTURE_BYTES: u64 = 15 * 1024 * 1024;
/// The cache's limit: the oldest pictures go first past this.
pub const MAX_CACHE_BYTES: u64 = 200 * 1024 * 1024;
/// The cache's folder, beside the store.
pub const DIR: &str = "pictures";

/// The cache's folder for what's kept.
pub fn dir_of(k: &Kept) -> PathBuf {
    k.dir().join(DIR)
}

/// Whether pictures load now for a feed (`feed_choice`: the feed's own Pictures choice, None for "Same as Settings").
/// `unmetered`: the phone is on Wi-Fi (or another connection that isn't metered).
///
/// Only on Wi-Fi skips pictures on mobile data; they load when the story is opened on Wi-Fi.
pub fn may_load(s: &Settings, feed_choice: Option<&str>, unmetered: bool) -> bool {
    if !s.on("online_pictures") {
        return false;
    }
    let settings_choice = s.text("pictures");
    match feed_choice.unwrap_or(settings_choice.as_str()) {
        "never" => false,
        "wifi" => unmetered,
        _ => true,
    }
}

/// Whether a picture's address may be fetched at all: http(s), and not a tracking pixel by its host.
pub fn fetchable(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    (u.starts_with("https://") || u.starts_with("http://"))
        && !plenty_links::pixels::is_pixel(url, None, None, None)
}

fn file_of(dir: &Path, url: &str) -> PathBuf {
    dir.join(news::story::short_hash(url.trim()))
}

/// A picture already in the cache.
pub fn cached(dir: &Path, url: &str) -> Option<Vec<u8>> {
    std::fs::read(file_of(dir, url))
        .ok()
        .filter(|b| !b.is_empty())
}

/// A picture: from the cache, else fetched (each hop checked as a feed's, plain http only while Feeds without a locked
/// connection is on) and kept in the cache. None: not allowed, not a picture, too big or no answer.
pub fn get(dir: &Path, net: &dyn Net, url: &str, unlocked_on: bool) -> Option<Vec<u8>> {
    if !fetchable(url) {
        return None;
    }
    if let Some(b) = cached(dir, url) {
        return Some(b);
    }
    let headers = [
        ("User-Agent", crate::fetch::USER_AGENT),
        ("Accept", "image/webp,image/png,image/jpeg,image/gif;q=0.9"),
    ];
    let (r, _) = crate::fetch::get(net, url, MAX_PICTURE_BYTES, false, unlocked_on, &headers)?;
    let is_picture = r.content_type.is_empty() || r.content_type.starts_with("image/");
    if !(200..300).contains(&r.status)
        || !is_picture
        || r.body.is_empty()
        || r.body.len() as u64 > MAX_PICTURE_BYTES
    {
        return None;
    }
    if std::fs::create_dir_all(dir).is_ok() {
        let _ = std::fs::write(file_of(dir, url), &r.body);
    }
    Some(r.body)
}

fn files(dir: &Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
    std::fs::read_dir(dir)
        .map(|d| {
            d.filter_map(|e| {
                let e = e.ok()?;
                let m = e.metadata().ok()?;
                if !m.is_file() {
                    return None;
                }
                Some((
                    e.path(),
                    m.len(),
                    m.modified().unwrap_or(std::time::UNIX_EPOCH),
                ))
            })
            .collect()
        })
        .unwrap_or_default()
}

/// The space the cache takes.
pub fn size(dir: &Path) -> u64 {
    files(dir).iter().map(|(_, n, _)| n).sum()
}

/// Empties the cache (Clear stored pictures): the space freed.
pub fn clear(dir: &Path) -> u64 {
    let mut freed = 0;
    for (p, n, _) in files(dir) {
        if std::fs::remove_file(&p).is_ok() {
            freed += n;
        }
    }
    freed
}

/// Keeps the cache under `max` bytes, the oldest pictures going first: how many went.
pub fn trim(dir: &Path, max: u64) -> usize {
    let mut all = files(dir);
    let mut total: u64 = all.iter().map(|(_, n, _)| n).sum();
    all.sort_by_key(|(_, _, t)| *t);
    let mut gone = 0;
    for (p, n, _) in all {
        if total <= max {
            break;
        }
        if std::fs::remove_file(&p).is_ok() {
            total = total.saturating_sub(n);
            gone += 1;
        }
    }
    gone
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, FakeNet};
    use crate::phone::Reply;

    #[test]
    fn settings_the_feed_and_going_online_decide() {
        let (_d, mut k, _p) = Fake::kept();
        // Always, the default
        assert!(may_load(&k.settings, None, false));
        k.settings.set("pictures", serde_json::json!("wifi"));
        assert!(!may_load(&k.settings, None, false));
        assert!(may_load(&k.settings, None, true));
        // the feed's own choice wins over Settings
        assert!(may_load(&k.settings, Some("always"), false));
        assert!(!may_load(&k.settings, Some("never"), true));
        k.settings.set("pictures", serde_json::json!("never"));
        assert!(!may_load(&k.settings, None, true));
        assert!(may_load(&k.settings, Some("wifi"), true));
        // Going online › Pictures in stories off: nothing, whatever the feed says
        k.settings.set("online_pictures", serde_json::json!(false));
        assert!(!may_load(&k.settings, Some("always"), true));
    }

    #[test]
    fn pictures_are_fetched_once_and_pixels_never() {
        let (d, _k, _p) = Fake::kept();
        let dir = d.path().join(DIR);
        let mut net = FakeNet::default();
        net.pages.insert(
            "https://news.example/p.jpg".into(),
            Reply {
                status: 200,
                body: vec![1, 2, 3],
                content_type: "image/jpeg".into(),
                ..Default::default()
            },
        );
        net.page("https://news.example/page", "<p>no</p>", "text/html");
        net.pages.insert(
            "https://pixel.wp.com/b.gif".into(),
            Reply {
                status: 200,
                body: vec![9],
                content_type: "image/gif".into(),
                ..Default::default()
            },
        );
        assert_eq!(
            get(&dir, &net, "https://news.example/p.jpg", true),
            Some(vec![1, 2, 3])
        );
        // from the cache now, even with the network gone
        let empty = FakeNet::default();
        assert_eq!(
            get(&dir, &empty, "https://news.example/p.jpg", true),
            Some(vec![1, 2, 3])
        );
        assert_eq!(get(&dir, &net, "https://news.example/page", true), None);
        assert_eq!(get(&dir, &net, "https://pixel.wp.com/b.gif", true), None);
        assert_eq!(get(&dir, &net, "data:image/png;base64,AA", true), None);
        assert_eq!(size(&dir), 3);
        assert_eq!(clear(&dir), 3);
        assert_eq!(cached(&dir, "https://news.example/p.jpg"), None);
    }

    #[test]
    fn the_cache_keeps_under_its_limit() {
        let d = tempfile::tempdir().unwrap();
        for i in 0..4 {
            std::fs::write(d.path().join(format!("f{i}")), vec![0u8; 10]).unwrap();
        }
        assert_eq!(trim(d.path(), 25), 2);
        assert_eq!(size(d.path()), 20);
        assert_eq!(trim(d.path(), 100), 0);
    }
}
