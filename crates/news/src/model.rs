//! The records in the `news` collection (design handover §9.2), one `kind` per record, private by default. Every
//! record keeps the fields it doesn't know (`extra`), so a newer phone's records survive an older one; `null` clears a
//! field and a missing field is left alone (Plenty Core's merge). Times are ms since 1970. The story cache, pictures
//! of unsaved stories and passwords in the clear are never records.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Unknown fields, kept as they came.
pub type Extra = Map<String, Value>;

/// A feed: `<personId>.feed.<urlHash>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Feed {
    /// The feed's address.
    pub url: String,
    /// Its name (the feed's own unless changed).
    #[serde(default)]
    pub name: String,
    /// Its website.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// Its folder's id (None: not in a folder).
    #[serde(default)]
    pub folder: Option<String>,
    /// Its place in the list.
    #[serde(default)]
    pub order: i64,
    /// Get the full story for this feed.
    #[serde(default)]
    pub full_story: bool,
    /// Pictures: None follows Settings; `always`, `wifi`, `never`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pictures: Option<String>,
    /// Open stories in: None follows Settings; `reader`, `website`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_in: Option<String>,
    /// Hide from Today (its stories stay in Feeds).
    #[serde(default)]
    pub hidden_from_today: bool,
    /// Hidden words for this feed only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden_words: Vec<String>,
    /// Tell me about new stories.
    #[serde(default)]
    pub notify: bool,
    /// Plenty Connect sharing (Core's sharing fields), kept as given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing: Option<Value>,
    /// The login, sealed end to end (`plenty-crypto`), never in the clear.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login: Option<String>,
    /// Typed in Add a feed by hand (own-network addresses are allowed only then).
    #[serde(default)]
    pub by_hand: bool,
    /// When it was added.
    #[serde(default)]
    pub added: i64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A folder: `<personId>.folder.<devicePrefix><n>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Folder {
    /// Its name.
    pub name: String,
    /// Its icon's key (Plenty Core's thing icons).
    #[serde(default)]
    pub icon: String,
    /// Its colour, `#RRGGBB` (Plenty Core's thing colours).
    #[serde(default)]
    pub colour: String,
    /// Its place in the list.
    #[serde(default)]
    pub order: i64,
    /// Plenty Connect sharing, kept as given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing: Option<Value>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A liked story: `<personId>.like.<storyKey>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Like {
    /// The headline.
    pub title: String,
    /// The story's page.
    #[serde(default)]
    pub link: String,
    /// The feed's key.
    #[serde(default)]
    pub feed: String,
    /// When it was liked.
    #[serde(default)]
    pub liked_at: i64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A saved story, kept offline: `<personId>.saved.<storyKey>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Saved {
    /// The headline.
    pub title: String,
    /// The story's page.
    #[serde(default)]
    pub link: String,
    /// The feed's key (None: saved from the web).
    #[serde(default)]
    pub feed: Option<String>,
    /// The writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// When it was posted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<i64>,
    /// When it was saved.
    #[serde(default)]
    pub saved_at: i64,
    /// The full text's file (by hash).
    #[serde(default)]
    pub text_hash: String,
    /// The pictures' files (by hash).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picture_hashes: Vec<String>,
    /// The place in the story, 0–100.
    #[serde(default)]
    pub position: f64,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// A story shared with people through Plenty Connect (handover §8.7, §9.2): `<personId>.share.<toPersonId>.<storyKey>`,
/// shared with that person only (Plenty Connect's `people:` sharing); it shows under their Saved › Shared with me.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Share {
    /// The headline.
    pub title: String,
    /// The story's page.
    #[serde(default)]
    pub link: String,
    /// The sharer's feed's key (None: a page from the web).
    #[serde(default)]
    pub feed: Option<String>,
    /// The feed's name, as the sharer sees it (the person shared with may not follow it).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub feed_name: String,
    /// The writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// When it was posted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<i64>,
    /// When it was shared.
    #[serde(default)]
    pub shared_at: i64,
    /// The full text's file (by hash).
    #[serde(default)]
    pub text_hash: String,
    /// The pictures' files (by hash).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picture_hashes: Vec<String>,
    /// Who shared it (their person id).
    #[serde(default)]
    pub from: String,
    /// Who it's shared with (person ids).
    #[serde(default)]
    pub to: Vec<String>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// One story in History.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Opened {
    /// The story's key.
    pub key: String,
    /// The headline.
    pub title: String,
    /// Its page.
    #[serde(default)]
    pub link: String,
    /// The feed's key.
    #[serde(default)]
    pub feed: String,
    /// When it was opened.
    pub time: i64,
}

/// A day of History: `<personId>.history.<yyyymmdd>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct History {
    /// What was opened, oldest first.
    #[serde(default)]
    pub opened: Vec<Opened>,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

/// How Today looks: `<personId>.today`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Today {
    /// `cards`, `compact` or `titles`.
    pub show_as: String,
    /// Big top story.
    pub big_top: bool,
    /// `newest`, `oldest` or `feed`.
    pub sort: String,
    /// Folders shown as chips (folder ids); empty: all.
    #[serde(default)]
    pub chips: Vec<String>,
    /// The round Mark all as read button.
    pub mark_all_button: bool,
    /// Fields this version doesn't know.
    #[serde(flatten)]
    pub extra: Extra,
}

impl Default for Today {
    fn default() -> Self {
        Today {
            show_as: "cards".into(),
            big_top: true,
            sort: "newest".into(),
            chips: Vec::new(),
            mark_all_button: true,
            extra: Extra::new(),
        }
    }
}

/// A kind's record as data, with its `kind`.
pub fn to_value<T: Serialize>(kind: &str, r: &T) -> Value {
    let mut v = serde_json::to_value(r).unwrap_or(Value::Null);
    if let Some(m) = v.as_object_mut() {
        m.insert("kind".into(), Value::String(kind.into()));
    }
    v
}

/// A record from data (the `kind` is left in `extra` and dropped).
pub fn from_value<T: for<'de> Deserialize<'de>>(v: &Value) -> Option<T> {
    let mut v = v.clone();
    if let Some(m) = v.as_object_mut() {
        m.remove("kind");
    }
    serde_json::from_value(v).ok()
}

/// The kind of a record's data.
pub fn kind_of(v: &Value) -> &str {
    v.get("kind").and_then(Value::as_str).unwrap_or("")
}

/// Record ids (handover §9.2).
pub mod ids {
    /// A feed's id.
    pub fn feed(person: &str, feed_key: &str) -> String {
        format!("{person}.feed.{feed_key}")
    }
    /// A folder's id (`prefix`: this device's prefix, `n`: the next number).
    pub fn folder(person: &str, prefix: &str, n: u64) -> String {
        format!("{person}.folder.{prefix}{n}")
    }
    /// A like's id.
    pub fn like(person: &str, story: &str) -> String {
        format!("{person}.like.{story}")
    }
    /// A saved story's id.
    pub fn saved(person: &str, story: &str) -> String {
        format!("{person}.saved.{story}")
    }
    /// A story shared with one person.
    pub fn share(person: &str, to: &str, story: &str) -> String {
        format!("{person}.share.{to}.{story}")
    }
    /// The person whose record it is (the id's first part).
    pub fn person(id: &str) -> &str {
        id.split('.').next().unwrap_or(id)
    }
    /// A day of History (`yyyymmdd`).
    pub fn history(person: &str, day: &str) -> String {
        format!("{person}.history.{day}")
    }
    /// How Today looks.
    pub fn today(person: &str) -> String {
        format!("{person}.today")
    }
    /// The last part of an id (a feed's key, a story's key).
    pub fn last(id: &str) -> &str {
        id.rsplit('.').next().unwrap_or(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unknown_fields_survive_and_kind_is_written() {
        let v = json!({"kind":"feed","url":"https://lwn.net/headlines/rss","name":"LWN.net","folder":null,"future":{"a":1}});
        let f: Feed = from_value(&v).unwrap();
        assert_eq!(f.name, "LWN.net");
        let back = to_value("feed", &f);
        assert_eq!(back["future"], json!({"a":1}));
        assert_eq!(back["kind"], "feed");
        assert_eq!(kind_of(&back), "feed");
        // a login is never written in the clear: only the sealed text is kept
        assert!(back.get("login").is_none());
    }

    #[test]
    fn a_share_keeps_who_and_the_story_key_last() {
        let id = ids::share("per_me0000001", "per_emily0001", "0a1b2c3d4e5f60718293a4b5");
        assert_eq!(ids::last(&id), "0a1b2c3d4e5f60718293a4b5");
        assert_eq!(ids::person(&id), "per_me0000001");
        let v = json!({"kind":"share","title":"Dam levels rise","link":"https://news.example/a","from":"per_me0000001","to":["per_emily0001"],"sharedAt":1,"shared_at":5,"later":true});
        let s: Share = from_value(&v).unwrap();
        assert_eq!(
            (s.from.as_str(), s.to.len(), s.shared_at),
            ("per_me0000001", 1, 5)
        );
        let back = to_value("share", &s);
        assert_eq!(back["later"], json!(true));
        assert_eq!(kind_of(&back), "share");
    }

    #[test]
    fn every_kind_round_trips() {
        let folder = Folder {
            name: "Local news".into(),
            icon: "pin".into(),
            colour: "#2E8B57".into(),
            order: 2,
            ..Folder::default()
        };
        assert_eq!(
            from_value::<Folder>(&to_value("folder", &folder)),
            Some(folder)
        );
        let saved = Saved {
            title: "T".into(),
            link: "https://e.com/".into(),
            feed: None,
            saved_at: 5,
            text_hash: "ab".into(),
            position: 40.0,
            ..Saved::default()
        };
        assert_eq!(from_value::<Saved>(&to_value("saved", &saved)), Some(saved));
        let today = Today::default();
        assert_eq!(from_value::<Today>(&to_value("today", &today)), Some(today));
        let h = History {
            opened: vec![Opened {
                key: "k".into(),
                title: "t".into(),
                link: String::new(),
                feed: "f".into(),
                time: 9,
            }],
            ..History::default()
        };
        assert_eq!(from_value::<History>(&to_value("history", &h)), Some(h));
    }

    #[test]
    fn ids() {
        assert_eq!(ids::feed("p1", "abc"), "p1.feed.abc");
        assert_eq!(ids::folder("p1", "d7", 3), "p1.folder.d73");
        assert_eq!(ids::history("p1", "20261214"), "p1.history.20261214");
        assert_eq!(ids::last("p1.saved.k9"), "k9");
    }
}
