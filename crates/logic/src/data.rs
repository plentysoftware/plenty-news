//! Your data and Backups (design handover §7.3, §7.4, §9.3): the Plenty News file (every record, the settings and
//! saved stories' text; the story cache never goes in), a backup a day keeping the newest 7 (family answer 20), OPML
//! both ways (Feedly, Inoreader, Feeder, Read You, Nextcloud News), bundles and `PLENTYNEWS1:` texts brought in.
//! Feed logins never go into a file.

use news::model::{self, Folder};
use news::opml::{Brought, OpmlFeed};
use serde_json::{json, Map, Value};

use crate::keep::Kept;
use crate::phone::{jobs, tz, Phone};

/// The Plenty News file's first words, so it's known again.
pub const MARK: &str = "plenty-news";

fn stamp(phone: &dyn Phone, format: &str) -> String {
    jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).strftime(format).to_string())
        .unwrap_or_default()
}

/// The Plenty News file: (name, type, bytes).
pub fn export(k: &Kept, phone: &dyn Phone) -> (String, String, Vec<u8>) {
    (
        format!("plenty-news-{}.plentynews", stamp(phone, "%Y-%m-%d")),
        "application/json".into(),
        book_bytes(k),
    )
}

/// Every record, the bin (in its own list, so an older News leaves it out), the settings and saved stories' text,
/// as one JSON file.
pub fn book_bytes(k: &Kept) -> Vec<u8> {
    use base64::Engine;
    let records: Vec<Value> = k
        .records()
        .into_iter()
        .map(|(id, data)| json!([id, data]))
        .collect();
    let mut files = Map::new();
    for (_, s) in k.all().saved {
        if let Some(b) = k.file_bytes(&s.text_hash) {
            files.insert(
                s.text_hash.clone(),
                Value::String(base64::engine::general_purpose::STANDARD.encode(b)),
            );
        }
    }
    // the bin goes too, with when each was deleted (Declan, 17 December 2026: every app's backup carries the bin)
    let bin: Vec<Value> = k
        .bin()
        .into_iter()
        .map(|(id, data, at)| json!([id, data, at]))
        .collect();
    json!({
        "app": MARK,
        "version": 1,
        "records": records,
        "bin": bin,
        "settings": k.settings.to_sync(),
        "files": files,
    })
    .to_string()
    .into_bytes()
}

/// What a picked file holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Opened {
    /// A Plenty News file (or backup).
    Book(Value),
    /// Feeds from another reader (OPML).
    Feeds(Vec<OpmlFeed>),
}

/// Reads a file the person picked.
pub fn open_file(bytes: &[u8]) -> Result<Opened, String> {
    let head: String =
        String::from_utf8_lossy(bytes.get(..bytes.len().min(400)).unwrap_or(bytes)).to_lowercase();
    if head.trim_start().starts_with('{') {
        let v: Value = serde_json::from_slice(bytes).map_err(|_| crate::w("nw_file_not_ours"))?;
        if v.get("app").and_then(Value::as_str) == Some(MARK) {
            return Ok(Opened::Book(v));
        }
        return Err(crate::w("nw_file_not_ours"));
    }
    match news::opml::read(bytes) {
        Some(f) if !f.is_empty() => Ok(Opened::Feeds(f)),
        Some(_) => Err(crate::w("nw_file_nothing")),
        None => Err(crate::w("nw_file_not_ours")),
    }
}

/// Brings a Plenty News file (or a backup) back: records not here are added, the bin's back to the bin; settings are
/// taken in. How many came in.
pub fn bring_back(k: &mut Kept, phone: &dyn Phone, book: &Value) -> usize {
    use base64::Engine;
    let mut n = 0;
    for r in book
        .get("records")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (Some(id), Some(data)) = (r.get(0).and_then(Value::as_str), r.get(1)) else {
            continue;
        };
        if k.record(id).is_some() || model::kind_of(data).is_empty() {
            continue;
        }
        if k.put(id, data.clone(), phone.now()).is_ok() {
            n += 1;
        }
    }
    // the bin's go back to the bin with the day they were deleted; what has waited 30 days stays out
    for r in book
        .get("bin")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (Some(id), Some(data), Some(at)) = (
            r.get(0).and_then(Value::as_str),
            r.get(1),
            r.get(2).and_then(Value::as_i64),
        ) else {
            continue;
        };
        let here = k.store.get(news::COLLECTION, id).ok().flatten().is_some();
        if here || model::kind_of(data).is_empty() || phone.now() - at >= 30 * 86_400_000 {
            continue;
        }
        if k.put(id, data.clone(), phone.now()).is_ok()
            && k.store.delete(news::COLLECTION, id, at).is_ok()
        {
            n += 1;
        }
    }
    for (_, b) in book
        .get("files")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        if let Some(bytes) = b
            .as_str()
            .and_then(|s| base64::engine::general_purpose::STANDARD.decode(s).ok())
        {
            let _ = k.keep_bytes(&bytes);
        }
    }
    if let Some(s) = book.get("settings").and_then(Value::as_object) {
        k.settings.take_synced(s);
        let _ = k.save();
    }
    phone.run_job(jobs::SYNC, true);
    phone.run_job(jobs::CHECK, true);
    n
}

/// The person's feeds as OPML: (name, type, bytes).
pub fn export_opml(k: &Kept, phone: &dyn Phone) -> (String, String, Vec<u8>) {
    let all = k.all();
    let feeds: Vec<OpmlFeed> = all
        .feeds
        .iter()
        .map(|f| OpmlFeed {
            url: f.feed.url.clone(),
            name: f.feed.name.clone(),
            site: f.feed.site.clone(),
            folder: f
                .feed
                .folder
                .as_deref()
                .and_then(|id| all.folder(id))
                .map(|x| x.name.clone()),
        })
        .collect();
    (
        format!("plenty-news-feeds-{}.opml", stamp(phone, "%Y-%m-%d")),
        "text/x-opml".into(),
        news::opml::write(&crate::w("nw_opml_title"), &feeds).into_bytes(),
    )
}

/// Adds feeds (from OPML, a bundle, a shared folder): folders by name are made once, feeds already here are skipped.
/// `into`: put them all in this folder instead.
pub fn add_feeds(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    feeds: Vec<OpmlFeed>,
    into: Option<&str>,
) -> Brought {
    let have: Vec<String> = k.all().feeds.iter().map(|f| f.key.clone()).collect();
    let (add, brought) = news::opml::to_add(feeds, &have);
    for f in add {
        let folder = match (into, &f.folder) {
            (Some(id), _) => Some(id.to_string()),
            (None, Some(name)) => Some(folder_named(k, phone, prefix, name)),
            (None, None) => None,
        };
        let name = if f.name.trim().is_empty() {
            news::check::short_address(&f.url)
        } else {
            f.name.clone()
        };
        if let Ok(key) =
            crate::act::subscribe(k, phone, &f.url, &name, folder.as_deref(), false, false)
        {
            if f.site.is_some() {
                crate::act::change_feed(k, phone, &key, |x| x.site = f.site.clone());
            }
        }
    }
    phone.run_job(jobs::CHECK, true);
    brought
}

/// The folder with this name, made when there isn't one.
pub fn folder_named(k: &mut Kept, phone: &dyn Phone, prefix: &str, name: &str) -> String {
    let found = k
        .all()
        .folders
        .iter()
        .find(|(_, f)| f.name.eq_ignore_ascii_case(name.trim()))
        .map(|(id, _)| id.clone());
    if let Some(id) = found {
        return id;
    }
    let colour = crate::act::next_colour(k);
    crate::act::new_folder(k, phone, prefix, name, "folder", &colour)
}

/// Subscribes to a bundle's chosen feeds, in one folder with the bundle's look.
pub fn add_bundle(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    bundle: &news::bundles::Bundle,
    chosen: &[bool],
) -> Brought {
    let found = k
        .all()
        .folders
        .iter()
        .find(|(_, f)| f.name == bundle.name)
        .map(|(id, _)| id.clone());
    let folder = match found {
        Some(id) => id,
        None => {
            crate::act::new_folder(k, phone, prefix, &bundle.name, &bundle.icon, &bundle.colour)
        }
    };
    let feeds: Vec<OpmlFeed> = bundle
        .feeds
        .iter()
        .zip(chosen.iter().chain(std::iter::repeat(&true)))
        .filter(|(_, on)| **on)
        .map(|(f, _)| OpmlFeed {
            url: f.url.clone(),
            name: f.name.clone(),
            site: None,
            folder: None,
        })
        .collect();
    add_feeds(k, phone, prefix, feeds, Some(&folder))
}

/// The `PLENTYNEWS1:` text for feeds (and their folder).
pub fn share_text(k: &Kept, keys: &[String], folder: Option<&str>) -> String {
    let all = k.all();
    let feeds = keys
        .iter()
        .filter_map(|key| all.feed(key))
        .map(|f| news::share::SharedFeed {
            url: f.feed.url.clone(),
            name: f.feed.name.clone(),
        })
        .collect();
    let folder = folder
        .and_then(|id| all.folder(id))
        .map(|f: &Folder| news::share::SharedFolder {
            name: f.name.clone(),
            icon: f.icon.clone(),
            colour: f.colour.clone(),
        });
    news::share::encode(&news::share::Shared {
        v: 1,
        feeds,
        folder,
    })
}

/// Follows what a `PLENTYNEWS1:` text (or a plain feed address) shares.
pub fn take_shared(k: &mut Kept, phone: &dyn Phone, prefix: &str, text: &str) -> Option<Brought> {
    let s = news::share::decode(text)?;
    let mut into = None;
    if let Some(f) = &s.folder {
        let found = k
            .all()
            .folders
            .iter()
            .find(|(_, x)| x.name == f.name)
            .map(|(id, _)| id.clone());
        into = Some(match found {
            Some(id) => id,
            None => crate::act::new_folder(k, phone, prefix, &f.name, &f.icon, &f.colour),
        });
    }
    let feeds = s
        .feeds
        .into_iter()
        .map(|f| OpmlFeed {
            url: f.url,
            name: f.name,
            site: None,
            folder: None,
        })
        .collect();
    Some(add_feeds(k, phone, prefix, feeds, into.as_deref()))
}

/// The backup file's name for now ("plenty-news-2026-12-17-0302.plentynews").
pub fn backup_name(phone: &dyn Phone) -> String {
    format!("plenty-news-{}.plentynews", stamp(phone, "%Y-%m-%d-%H%M"))
}

/// Whether a backup is due (one a day).
pub fn backup_due(last: i64, now: i64) -> bool {
    now - last >= 23 * 3_600_000
}

/// A backup into the app's own `backups` folder, the newest 7 kept.
pub fn daily_backup(k: &Kept, phone: &dyn Phone, dir: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(backup_name(phone)), book_bytes(k)).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("plenty-news-"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = std::fs::remove_file(dir.join(old));
    }
    Ok(())
}

/// What's stored: (feeds, folders, stories cached, saved stories, bytes of the cache file).
pub fn stored(k: &Kept) -> (usize, usize, usize, usize, u64) {
    let all = k.all();
    let bytes = std::fs::metadata(k.dir().join("news-cache.json"))
        .map(|m| m.len())
        .unwrap_or(0);
    (
        all.feeds.len(),
        all.folders.len(),
        k.cache().stories.len(),
        all.saved.len(),
        bytes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn a_backup_comes_back() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        crate::act::subscribe(&mut k, &p, "https://lwn.net/rss", "LWN", None, false, false)
            .unwrap();
        let (name, _, bytes) = export(&k, &p);
        assert!(name.ends_with(".plentynews"));
        let (_d2, mut k2, p2) = Fake::kept();
        let Opened::Book(b) = open_file(&bytes).unwrap() else {
            panic!()
        };
        assert_eq!(bring_back(&mut k2, &p2, &b), 1);
        assert_eq!(bring_back(&mut k2, &p2, &b), 0, "never twice");
        assert!(open_file(b"just words").is_err());
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        crate::act::subscribe(&mut k, &p, "https://lwn.net/rss", "LWN", None, false, false)
            .unwrap();
        let gone = crate::act::subscribe(
            &mut k,
            &p,
            "https://f-droid.org/feed.xml",
            "F-Droid",
            None,
            false,
            false,
        )
        .unwrap();
        assert_eq!(crate::act::unsubscribe(&k, &p, &[gone]).len(), 1);
        let (_, _, bytes) = export(&k, &p);
        let (_d2, mut k2, p2) = Fake::kept();
        let Opened::Book(b) = open_file(&bytes).unwrap() else {
            panic!()
        };
        assert_eq!(bring_back(&mut k2, &p2, &b), 2, "the bin's too");
        assert_eq!(k2.all().feeds.len(), 1, "not back in the list");
        let bin = k2.bin();
        assert_eq!(bin.len(), 1, "back in the bin");
        assert_eq!(bin[0].2, p.now.get());
        assert_eq!(bring_back(&mut k2, &p2, &b), 0, "never twice");
    }

    #[test]
    fn opml_both_ways() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        let opml = br#"<?xml version="1.0"?><opml version="2.0"><body>
<outline text="Tech"><outline type="rss" text="LWN" xmlUrl="https://lwn.net/headlines/rss"/><outline type="rss" text="F-Droid" xmlUrl="https://f-droid.org/feed.xml"/></outline>
<outline type="rss" text="ABC" xmlUrl="https://www.abc.net.au/news/feed/51120/rss.xml"/></body></opml>"#;
        let Opened::Feeds(f) = open_file(opml).unwrap() else {
            panic!()
        };
        let b = add_feeds(&mut k, &p, "", f.clone(), None);
        assert_eq!((b.added, b.folders), (3, 1));
        assert_eq!(k.all().folders.len(), 1);
        let again = add_feeds(&mut k, &p, "", f, None);
        assert_eq!(again.already, 3);
        let (_, _, out) = export_opml(&k, &p);
        let back = news::opml::read(&out).unwrap();
        assert_eq!(back.len(), 3);
        assert!(back.iter().any(|x| x.folder.as_deref() == Some("Tech")));
    }

    #[test]
    fn shared_text_and_bundles() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        let key =
            crate::act::subscribe(&mut k, &p, "https://lwn.net/rss", "LWN", None, false, false)
                .unwrap();
        let text = share_text(&k, &[key], None);
        assert!(text.starts_with("PLENTYNEWS1:"));
        let (_d2, mut k2, p2) = Fake::kept();
        crate::act::me(&mut k2, &p2, None);
        assert_eq!(take_shared(&mut k2, &p2, "", &text).unwrap().added, 1);
        if let Some(b) = news::bundles::all().first() {
            let got = add_bundle(&mut k2, &p2, "", b, &[]);
            assert!(got.added + got.already >= 1);
            assert!(k2.all().folders.iter().any(|(_, f)| f.name == b.name));
        }
    }

    #[test]
    fn backups_keep_seven() {
        let (d, k, p) = Fake::kept();
        let dir = d.path().join("backups");
        for i in 0..9 {
            p.now.set(1_797_375_600_000 + i * 60_000);
            daily_backup(&k, &p, &dir).unwrap();
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 7);
        assert!(backup_due(0, 1_797_375_600_000));
    }
}
