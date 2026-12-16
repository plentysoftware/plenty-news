//! The changes people make (design handover §5): subscribing, Change feed, folders (with ThingLook's icon and
//! colour), Unsubscribe and Delete folder straight to the bin with Undo (family answer 36), read marks and Mark all
//! as read with Undo, Like and Save (the full text kept on the phone), History and Clear history, hidden words and How
//! Today looks. Each change is kept at once and Plenty Connect is asked to sync a few seconds later.

use news::model::{self, ids, Folder, History, Like, Opened, Saved, Share, Today};
use news::read::{Mark, Marked};
use serde_json::{json, Value};

use crate::keep::{Cached, Kept};
use crate::phone::{jobs, tz, Phone};

/// The person on this phone (made once: Plenty Connect's id when joined).
pub fn me(k: &mut Kept, phone: &dyn Phone, joined: Option<String>) -> String {
    if let Some(id) = joined.filter(|i| !i.is_empty()) {
        if k.state.person != id {
            k.state.person = id;
            let _ = k.save();
        }
    } else if k.state.me.is_empty() {
        k.state.me = format!("p{:x}", phone.seed() & 0xFFFF_FFFF);
        let _ = k.save();
    }
    k.me()
}

/// First open is done.
pub fn welcomed(k: &mut Kept) {
    k.state.welcomed = true;
    let _ = k.save();
}

fn changed(phone: &dyn Phone) {
    phone.run_job(jobs::SYNC, true);
    phone.widgets_changed();
}

/// A new id's number.
pub fn next_n(k: &mut Kept) -> u64 {
    k.state.n += 1;
    let _ = k.save();
    k.state.n
}

/// Subscribes to a feed: its key, or None when already followed (then the existing key comes back as Err).
pub fn subscribe(
    k: &mut Kept,
    phone: &dyn Phone,
    url: &str,
    name: &str,
    folder: Option<&str>,
    full_story: bool,
    by_hand: bool,
) -> Result<String, String> {
    let key = news::story::feed_key(url);
    let me = k.me();
    if k.all().feed(&key).is_some() {
        return Err(key);
    }
    let order = k
        .all()
        .feeds
        .iter()
        .map(|f| f.feed.order)
        .max()
        .unwrap_or(0)
        + 1;
    let feed = model::Feed {
        url: url.trim().to_string(),
        name: name.trim().to_string(),
        folder: folder.map(str::to_string),
        order,
        full_story,
        by_hand,
        added: phone.now(),
        ..Default::default()
    };
    let _ = k.put(
        &ids::feed(&me, &key),
        model::to_value("feed", &feed),
        phone.now(),
    );
    changed(phone);
    Ok(key)
}

/// Changes a feed (Change feed's Save, Move to folder, Hide from Today).
pub fn change_feed(k: &Kept, phone: &dyn Phone, key: &str, f: impl FnOnce(&mut model::Feed)) {
    let all = k.all();
    let Some(row) = all.feed(key) else { return };
    let mut feed = row.feed.clone();
    f(&mut feed);
    let _ = k.put(&row.id, model::to_value("feed", &feed), phone.now());
    changed(phone);
}

/// Unsubscribes: the feeds go to the bin (with what was read). Their record ids, for Undo.
pub fn unsubscribe(k: &Kept, phone: &dyn Phone, keys: &[String]) -> Vec<String> {
    let all = k.all();
    let mut gone = Vec::new();
    for key in keys {
        if let Some(row) = all.feed(key) {
            if k.store
                .delete(news::COLLECTION, &row.id, phone.now())
                .is_ok()
            {
                gone.push(row.id.clone());
            }
        }
    }
    changed(phone);
    gone
}

/// A new folder: its id.
pub fn new_folder(
    k: &mut Kept,
    phone: &dyn Phone,
    prefix: &str,
    name: &str,
    icon: &str,
    colour: &str,
) -> String {
    let me = k.me();
    let n = next_n(k);
    let id = ids::folder(&me, prefix, n);
    let order = k
        .all()
        .folders
        .iter()
        .map(|(_, f)| f.order)
        .max()
        .unwrap_or(0)
        + 1;
    let f = Folder {
        name: name.trim().to_string(),
        icon: icon.to_string(),
        colour: colour.to_string(),
        order,
        ..Default::default()
    };
    let _ = k.put(&id, model::to_value("folder", &f), phone.now());
    changed(phone);
    id
}

/// The colour a new folder starts with: the next one along (handover 5.24).
pub fn next_colour(k: &Kept) -> String {
    let used: Vec<usize> = k
        .all()
        .folders
        .iter()
        .filter_map(|(_, f)| plenty_ui::things::colour_index(&f.colour))
        .collect();
    let i = plenty_ui::things::next_colour(&used);
    plenty_ui::things::COLOURS
        .get(i)
        .map(|c| c.0.to_string())
        .unwrap_or_else(|| "green".into())
}

/// Changes a folder.
pub fn change_folder(k: &Kept, phone: &dyn Phone, id: &str, f: impl FnOnce(&mut Folder)) {
    let Some(mut folder) = k.all().folder(id).cloned() else {
        return;
    };
    f(&mut folder);
    let _ = k.put(id, model::to_value("folder", &folder), phone.now());
    changed(phone);
}

/// Deletes folders: each goes to the bin with its feeds, at the same moment so they come back together. Ids for Undo.
pub fn delete_folders(k: &Kept, phone: &dyn Phone, folders: &[String]) -> Vec<String> {
    let all = k.all();
    let now = phone.now();
    let mut gone = Vec::new();
    for id in folders {
        for f in all.in_folder(Some(id)) {
            if k.store.delete(news::COLLECTION, &f.id, now).is_ok() {
                gone.push(f.id.clone());
            }
        }
        if k.store.delete(news::COLLECTION, id, now).is_ok() {
            gone.push(id.clone());
        }
    }
    changed(phone);
    gone
}

/// Brings things back from the bin (Undo, or Bring it back): a folder brings the feeds that went with it.
pub fn put_back(k: &Kept, phone: &dyn Phone, ids_back: &[String]) {
    let bin = k.bin();
    let mut back: Vec<String> = ids_back.to_vec();
    for id in ids_back {
        let Some((_, data, at)) = bin.iter().find(|(i, _, _)| i == id) else {
            continue;
        };
        if model::kind_of(data) == "folder" {
            back.extend(
                bin.iter()
                    .filter(|(i, d, t)| {
                        t == at && i != id && d.get("folder").and_then(Value::as_str) == Some(id)
                    })
                    .map(|(i, _, _)| i.clone()),
            );
        }
    }
    for id in back {
        let _ = k.store.put_back(news::COLLECTION, &id);
    }
    changed(phone);
}

/// Moves feeds into a folder (None: out of any folder).
pub fn move_feeds(k: &Kept, phone: &dyn Phone, keys: &[String], folder: Option<&str>) {
    for key in keys {
        change_feed(k, phone, key, |f| f.folder = folder.map(str::to_string));
    }
}

/// Moves a folder earlier or later in the list (Move earlier / Move later, and hold and drag).
pub fn move_folder(k: &Kept, phone: &dyn Phone, id: &str, later: bool) {
    let mut folders = k.all().folders;
    let Some(i) = folders.iter().position(|(f, _)| f == id) else {
        return;
    };
    let j = if later { i + 1 } else { i.saturating_sub(1) };
    if j == i || j >= folders.len() {
        return;
    }
    folders.swap(i, j);
    for (n, (fid, f)) in folders.iter().enumerate() {
        let order = n as i64 + 1;
        if f.order != order {
            change_folder(k, phone, fid, |x| x.order = order);
        }
    }
}

/// Keeps the read records of the feeds named.
fn keep_read(k: &Kept, phone: &dyn Phone, book: &news::read::ReadBook, feeds: &[&str]) {
    let me = k.me();
    for (id, data) in book.records(&me) {
        let f = data.get("feed").and_then(Value::as_str).unwrap_or("");
        if feeds.contains(&f) {
            let _ = k.put(&id, data, phone.now());
        }
    }
}

fn mark_of(phone: &dyn Phone, c: &Cached) -> Mark {
    Mark {
        feed: c.feed.clone(),
        key: c.key.clone(),
        month: news::read::month_of(c.time, &tz(phone)),
    }
}

/// Marks stories read (or unread).
pub fn mark_read(k: &Kept, phone: &dyn Phone, keys: &[String], read: bool) {
    let cache = k.cache();
    let mut book = k.all().read;
    let mut feeds: Vec<String> = Vec::new();
    for key in keys {
        let Some(c) = cache.story(key) else { continue };
        let changed_now = if read {
            book.mark(&mark_of(phone, c))
        } else {
            book.unmark(&c.feed, &c.key)
        };
        if changed_now && !feeds.contains(&c.feed) {
            feeds.push(c.feed.clone());
        }
    }
    let f: Vec<&str> = feeds.iter().map(String::as_str).collect();
    keep_read(k, phone, &book, &f);
    changed(phone);
}

/// Mark all as read: every story given. What was marked, for Undo.
pub fn mark_all(k: &Kept, phone: &dyn Phone, keys: &[String]) -> Marked {
    let cache = k.cache();
    let mut book = k.all().read;
    let marks: Vec<Mark> = keys
        .iter()
        .filter_map(|key| cache.story(key))
        .map(|c| mark_of(phone, c))
        .collect();
    let marked = book.mark_all(&marks);
    let mut feeds: Vec<&str> = marked.0.iter().map(|m| m.feed.as_str()).collect();
    feeds.dedup();
    keep_read(k, phone, &book, &feeds);
    changed(phone);
    marked
}

/// Undo for Mark all as read.
pub fn undo_marks(k: &Kept, phone: &dyn Phone, marked: &Marked) {
    let mut book = k.all().read;
    book.undo(marked);
    let mut feeds: Vec<&str> = marked.0.iter().map(|m| m.feed.as_str()).collect();
    feeds.dedup();
    // a month emptied by Undo keeps an empty record, so every device agrees
    keep_read(k, phone, &book, &feeds);
    let me = k.me();
    for m in &marked.0 {
        let id = format!("{me}.read.{}.{}", m.feed, m.month);
        if !book.records(&me).iter().any(|(i, _)| *i == id) {
            let _ = k.put(
                &id,
                json!({"kind": "read", "feed": m.feed, "month": m.month, "keys": []}),
                phone.now(),
            );
        }
    }
    changed(phone);
}

/// Likes or unlikes a story.
pub fn set_like(k: &Kept, phone: &dyn Phone, key: &str, on: bool) {
    let me = k.me();
    let id = ids::like(&me, key);
    if on {
        let Some(c) = k.cache().story(key).cloned() else {
            return;
        };
        let l = Like {
            title: c.title,
            link: c.link.unwrap_or_default(),
            feed: c.feed,
            liked_at: phone.now(),
            ..Default::default()
        };
        let _ = k.put(&id, model::to_value("like", &l), phone.now());
    } else {
        let _ = k.store.delete(news::COLLECTION, &id, phone.now());
    }
    changed(phone);
}

/// Saves a story to read offline (its whole text kept as a file by its hash), or takes it out of Saved.
pub fn set_saved(k: &Kept, phone: &dyn Phone, key: &str, on: bool) {
    let me = k.me();
    let id = ids::saved(&me, key);
    if !on {
        let _ = k.store.delete(news::COLLECTION, &id, phone.now());
        changed(phone);
        return;
    }
    let Some(c) = k.cache().story(key).cloned() else {
        return;
    };
    let html = story_html(&c);
    let text_hash = k.keep_bytes(html.as_bytes()).unwrap_or_default();
    let s = Saved {
        title: c.title,
        link: c.link.unwrap_or_default(),
        feed: Some(c.feed),
        author: c.author,
        published: Some(c.time),
        saved_at: phone.now(),
        text_hash,
        ..Default::default()
    };
    let _ = k.put(&id, model::to_value("saved", &s), phone.now());
    changed(phone);
}

/// Shares a story with one person through Plenty Connect (handover §8.7): a `share` record with the story's text,
/// shared with that person only, view only. It shows under their Saved › Shared with me. False when the story isn't
/// here.
pub fn share_story(k: &Kept, phone: &dyn Phone, key: &str, to: &str, c: &Cached) -> bool {
    if key.is_empty() || to.is_empty() {
        return false;
    }
    let me = k.me();
    let id = ids::share(&me, to, key);
    let html = story_html(c);
    let text_hash = k.keep_bytes(html.as_bytes()).unwrap_or_default();
    let all = k.all();
    let s = Share {
        title: c.title.clone(),
        link: c.link.clone().unwrap_or_default(),
        feed: Some(c.feed.clone()).filter(|f| !f.is_empty()),
        feed_name: all.feed_name(&c.feed),
        author: c.author.clone(),
        published: Some(c.time),
        shared_at: phone.now(),
        text_hash,
        from: me,
        to: vec![to.to_string()],
        ..Default::default()
    };
    if k.put(&id, model::to_value("share", &s), phone.now())
        .is_err()
    {
        return false;
    }
    let _ = k
        .store
        .set_share(news::COLLECTION, &id, &format!("people:{to}=view"));
    changed(phone);
    true
}

/// Saves a page shared into News (Save to read later): a story of its own under Saved, "· from the web".
pub fn save_page(k: &Kept, phone: &dyn Phone, url: &str, title: &str, html: &str) -> String {
    let me = k.me();
    let key = news::story::short_hash(&news::story::clean_link(url));
    let text_hash = k.keep_bytes(html.as_bytes()).unwrap_or_default();
    let s = Saved {
        title: if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        },
        link: url.to_string(),
        saved_at: phone.now(),
        text_hash,
        ..Default::default()
    };
    let _ = k.put(
        &ids::saved(&me, &key),
        model::to_value("saved", &s),
        phone.now(),
    );
    changed(phone);
    key
}

/// A story's best text: the full story, else what the feed sent, else its first lines.
pub fn story_html(c: &Cached) -> String {
    let html = c
        .full
        .clone()
        .or_else(|| c.content.clone())
        .unwrap_or_else(|| format!("<p>{}</p>", escape(&c.summary)));
    plenty_links::pixels::drop_pixels(&html)
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Adds a story to today's History.
pub fn opened(k: &Kept, phone: &dyn Phone, c: &Cached) {
    let me = k.me();
    let day = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(tz(phone)).strftime("%Y%m%d").to_string())
        .unwrap_or_default();
    let id = ids::history(&me, &day);
    let mut h: History = k
        .record(&id)
        .and_then(|v| model::from_value(&v))
        .unwrap_or_default();
    h.opened.retain(|o| o.key != c.key);
    h.opened.push(Opened {
        key: c.key.clone(),
        title: c.title.clone(),
        link: c.link.clone().unwrap_or_default(),
        feed: c.feed.clone(),
        time: phone.now(),
    });
    let _ = k.put(&id, model::to_value("history", &h), phone.now());
    phone.run_job(jobs::SYNC, true);
}

/// Clears History on every device (it can't be brought back; stories stay read).
pub fn clear_history(k: &Kept, phone: &dyn Phone) {
    for (id, _) in k.all().history {
        let _ = k.store.delete(news::COLLECTION, &id, phone.now());
    }
    let _ = k.store.empty_bin(phone.now(), false);
    changed(phone);
}

/// Changes How Today looks (its own record, so it syncs on its own).
pub fn set_today(k: &Kept, phone: &dyn Phone, f: impl FnOnce(&mut Today)) {
    let me = k.me();
    let mut t = k.all().today;
    f(&mut t);
    let _ = k.put(&ids::today(&me), model::to_value("today", &t), phone.now());
    changed(phone);
}

/// Adds a hidden or watch word (`key`: `hidden_words` or `watch_words`); `scope`: a folder id or feed key.
pub fn add_word(k: &mut Kept, key: &str, word: &str, scope: Option<&str>) -> bool {
    let word = word.trim();
    if word.is_empty() {
        return false;
    }
    let mut list = k.settings.get(key).as_array().cloned().unwrap_or_default();
    if list.iter().any(|v| {
        v.get("word")
            .and_then(Value::as_str)
            .is_some_and(|x| x.eq_ignore_ascii_case(word))
    }) {
        return false;
    }
    list.push(match scope {
        Some(s) => json!({"word": word, "scope": s}),
        None => json!({"word": word}),
    });
    k.settings.set(key, Value::Array(list));
    k.save().is_ok()
}

/// Takes a hidden or watch word away: the word taken (for Undo).
pub fn remove_word(k: &mut Kept, key: &str, i: usize) -> Option<Value> {
    let mut list = k.settings.get(key).as_array().cloned().unwrap_or_default();
    if i >= list.len() {
        return None;
    }
    let gone = list.remove(i);
    k.settings.set(key, Value::Array(list));
    let _ = k.save();
    Some(gone)
}

/// Where you're up to in a story (0 to 100), kept for the newest 200.
pub fn set_position(k: &mut Kept, key: &str, at: f64) {
    let mut p = news::read::Positions::from_value(&k.state.positions);
    p.set(key, at);
    k.state.positions = p.to_value();
    let _ = k.save();
}

/// Where you were up to in a story.
pub fn position(k: &Kept, key: &str) -> f64 {
    news::read::Positions::from_value(&k.state.positions)
        .get(key)
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    fn story(k: &Kept, key: &str, feed: &str) {
        k.change_cache(|c| {
            c.stories.push(Cached {
                key: key.into(),
                feed: feed.into(),
                title: format!("Story {key}"),
                summary: format!("The first lines of {key}."),
                time: 1_797_300_000_000,
                ..Default::default()
            })
        });
    }

    #[test]
    fn subscribe_unsubscribe_and_undo() {
        let (_d, mut k, p) = Fake::kept();
        me(&mut k, &p, None);
        let key = subscribe(
            &mut k,
            &p,
            "https://lwn.net/headlines/rss",
            "LWN.net",
            None,
            false,
            false,
        )
        .unwrap();
        assert!(subscribe(
            &mut k,
            &p,
            "https://lwn.net/headlines/rss/",
            "x",
            None,
            false,
            false
        )
        .is_err());
        let gone = unsubscribe(&k, &p, std::slice::from_ref(&key));
        assert!(k.all().feeds.is_empty());
        assert_eq!(k.bin().len(), 1);
        put_back(&k, &p, &gone);
        assert_eq!(k.all().feeds.len(), 1);
        assert!(p.jobs().contains(&jobs::SYNC.to_string()));
    }

    #[test]
    fn a_folder_goes_and_comes_back_with_its_feeds() {
        let (_d, mut k, p) = Fake::kept();
        me(&mut k, &p, None);
        let colour = next_colour(&k);
        let f = new_folder(&mut k, &p, "", "Tech", "chip", &colour);
        let key = subscribe(
            &mut k,
            &p,
            "https://lwn.net/rss",
            "LWN",
            Some(&f),
            false,
            false,
        )
        .unwrap();
        assert_eq!(k.all().in_folder(Some(&f)).len(), 1);
        let gone = delete_folders(&k, &p, std::slice::from_ref(&f));
        assert!(k.all().feeds.is_empty() && k.all().folders.is_empty());
        put_back(&k, &p, std::slice::from_ref(&f));
        assert_eq!(
            k.all().feed(&key).and_then(|r| r.feed.folder.clone()),
            Some(f)
        );
        assert_eq!(gone.len(), 2);
    }

    #[test]
    fn mark_all_as_read_and_undo() {
        let (_d, mut k, p) = Fake::kept();
        me(&mut k, &p, None);
        let key = subscribe(&mut k, &p, "https://lwn.net/rss", "LWN", None, false, false).unwrap();
        story(&k, "a", &key);
        story(&k, "b", &key);
        let marked = mark_all(&k, &p, &["a".into(), "b".into()]);
        assert_eq!(marked.0.len(), 2);
        let all = k.all();
        assert!(all.read.is_read(&key, "a") && all.read.is_read(&key, "b"));
        undo_marks(&k, &p, &marked);
        assert!(!k.all().read.is_read(&key, "a"));
        mark_read(&k, &p, &["b".into()], true);
        assert!(k.all().read.is_read(&key, "b"));
    }

    #[test]
    fn like_save_history() {
        let (_d, mut k, p) = Fake::kept();
        me(&mut k, &p, None);
        let key = subscribe(&mut k, &p, "https://lwn.net/rss", "LWN", None, false, false).unwrap();
        story(&k, "a", &key);
        set_like(&k, &p, "a", true);
        set_saved(&k, &p, "a", true);
        let all = k.all();
        assert!(all.liked("a") && all.is_saved("a"));
        let hash = all.saved[0].1.text_hash.clone();
        assert!(String::from_utf8(k.file_bytes(&hash).unwrap())
            .unwrap()
            .contains("first lines of a"));
        let c = k.cache().story("a").cloned().unwrap();
        opened(&k, &p, &c);
        opened(&k, &p, &c);
        assert_eq!(k.all().history[0].1.opened.len(), 1);
        clear_history(&k, &p);
        assert!(k.all().history.is_empty());
        assert!(k.all().liked("a"), "clearing history keeps likes");
    }

    #[test]
    fn a_story_shared_shows_for_the_other_person_only() {
        let (_d, mut k, p) = Fake::kept();
        let me = crate::act::me(&mut k, &p, None);
        let c = Cached {
            key: "0a1b2c3d4e5f60718293a4b5".into(),
            feed: "f1".into(),
            title: "Dam levels rise".into(),
            summary: "The first lines.".into(),
            link: Some("https://news.example/a".into()),
            time: 5,
            ..Default::default()
        };
        assert!(share_story(&k, &p, &c.key, "per_emily0001", &c));
        let id = ids::share(&me, "per_emily0001", &c.key);
        assert_eq!(k.share_of(&id), "people:per_emily0001=view");
        // the sender doesn't see their own share under Shared with me
        assert!(k.all().shared.is_empty());
        // one from Emily does show, with its text kept
        let theirs = Share {
            title: "Cyclone watch".into(),
            from: "per_emily0001".into(),
            to: vec![me.clone()],
            shared_at: 9,
            text_hash: k.keep_bytes(b"<p>Coast warned.</p>").unwrap(),
            ..Default::default()
        };
        k.put(
            &ids::share("per_emily0001", &me, "b1"),
            model::to_value("share", &theirs),
            9,
        )
        .unwrap();
        let all = k.all();
        assert_eq!(all.shared.len(), 1);
        assert_eq!(all.shared[0].1.title, "Cyclone watch");
        assert!(!share_story(&k, &p, "", "per_emily0001", &c));
    }

    #[test]
    fn words_come_and_go() {
        let (_d, mut k, _p) = Fake::kept();
        assert!(add_word(&mut k, "hidden_words", "cricket", None));
        assert!(!add_word(&mut k, "hidden_words", "Cricket", None));
        assert!(add_word(&mut k, "watch_words", "cyclone", Some("f1")));
        assert_eq!(
            k.settings.words("watch_words")[0].scope.as_deref(),
            Some("f1")
        );
        assert!(remove_word(&mut k, "hidden_words", 0).is_some());
        assert!(k.settings.words("hidden_words").is_empty());
    }
}
