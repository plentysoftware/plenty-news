//! What Plenty News keeps on the phone: its records in Plenty Core's store (one collection, `news`), the settings file
//! (`news-settings.json`), the app's own state (`news-app.json`: first open done, this phone's own person id, the
//! shared look settings, feed logins sealed by the Keystore) and the story cache (`news-cache.json`: stories, how each
//! feed was last checked, never sent anywhere, design handover §9.1). Every read of the records is fresh from the
//! store, so a sync or another thread's change is always seen.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use news::model::{self, Folder, History, Like, Saved, Share, Today};
use news::read::ReadBook;
use news::COLLECTION;
use plenty_store::Store;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// The settings (handover §7), with their starting values from the engine.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Settings {
    /// The values set.
    pub values: Map<String, Value>,
}

impl Settings {
    /// From kept values.
    pub fn from_map(values: Map<String, Value>) -> Settings {
        Settings { values }
    }

    /// A value (its starting value when not set).
    pub fn get(&self, key: &str) -> Value {
        self.values
            .get(key)
            .cloned()
            .unwrap_or_else(|| news::settings::default_of(key))
    }

    /// A word value.
    pub fn text(&self, key: &str) -> String {
        match self.get(key) {
            Value::String(s) => s,
            Value::Null => String::new(),
            v => v.to_string(),
        }
    }

    /// A switch.
    pub fn on(&self, key: &str) -> bool {
        self.get(key).as_bool().unwrap_or(false)
    }

    /// A number.
    pub fn num(&self, key: &str) -> i64 {
        let v = self.get(key);
        v.as_i64()
            .or_else(|| v.as_f64().map(|f| f as i64))
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            .unwrap_or(0)
    }

    /// A list of words (hidden words, watch words): each `{word, scope}` or a plain word.
    pub fn words(&self, key: &str) -> Vec<news::story::Word> {
        self.get(key)
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| {
                let word = v
                    .get("word")
                    .and_then(Value::as_str)
                    .or_else(|| v.as_str())?
                    .to_string();
                let scope = v.get("scope").and_then(Value::as_str).map(str::to_string);
                Some(news::story::Word { word, scope })
            })
            .collect()
    }

    /// Sets a value.
    pub fn set(&mut self, key: &str, v: Value) {
        self.values.insert(key.to_string(), v);
    }

    /// What goes to other phones: everything but the phone-only keys.
    pub fn to_sync(&self) -> Map<String, Value> {
        self.values
            .iter()
            .filter(|(k, _)| !news::settings::phone_only(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Takes settings from another phone, leaving this phone's own keys alone.
    pub fn take_synced(&mut self, from: &Map<String, Value>) {
        for (k, v) in from {
            if !news::settings::phone_only(k) && news::settings::all().iter().any(|s| s.key == k) {
                self.values.insert(k.clone(), v.clone());
            }
        }
    }

    /// Every setting back to its starting value (Reset all settings).
    pub fn reset(&mut self) {
        self.values.clear();
    }

    /// Minutes between checks (0: only when News is opened).
    pub fn check_minutes(&self) -> i64 {
        news::settings::check_minutes(&self.text("check_every"))
    }
}

/// The app's own state, beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// First open is done.
    pub welcomed: bool,
    /// This phone's own person id while it isn't joined.
    pub me: String,
    /// A count for new ids.
    pub n: u64,
    /// The person's shared Plenty Core settings (look, accessibility, region, App lock), as Plenty Core keeps them.
    pub shared: Map<String, Value>,
    /// The person Plenty Connect knows on this phone, once joined ("" before).
    pub person: String,
    /// The backup folder the person picked (Android's address for it), or "".
    pub backup_tree: String,
    /// Feed logins by feed key: "user\npassword" sealed by the phone's Keystore (base64). Never in a record.
    pub logins: Map<String, Value>,
    /// The bin has explained itself (shown once).
    pub bin_explained: bool,
    /// The last clean-up (ms).
    pub cleaned: i64,
    /// Places in stories (the newest 200).
    pub positions: Value,
}

impl State {
    fn read(v: &Value) -> State {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let m = |k: &str| {
            v.get(k)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        State {
            welcomed: v.get("welcomed").and_then(Value::as_bool).unwrap_or(false),
            me: s("me"),
            n: v.get("n").and_then(Value::as_u64).unwrap_or(0),
            shared: m("shared"),
            person: s("person"),
            backup_tree: s("backupTree"),
            logins: m("logins"),
            bin_explained: v
                .get("binExplained")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            cleaned: v.get("cleaned").and_then(Value::as_i64).unwrap_or(0),
            positions: v.get("positions").cloned().unwrap_or(Value::Null),
        }
    }

    fn to_value(&self) -> Value {
        json!({
            "welcomed": self.welcomed,
            "me": self.me,
            "n": self.n,
            "shared": self.shared,
            "person": self.person,
            "backupTree": self.backup_tree,
            "logins": self.logins,
            "binExplained": self.bin_explained,
            "cleaned": self.cleaned,
            "positions": self.positions,
        })
    }
}

/// Plenty Connect's own small file (`news-sync.json`): when the last sync worked and the last problem.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncInfo {
    /// When the last sync worked (ms since 1970), 0 for never.
    pub last: i64,
    /// What went wrong the last time, or "".
    pub problem: String,
    /// Minutes between syncs (0: the usual 15).
    pub minutes: i64,
}

impl SyncInfo {
    /// Reads the file in `dir`.
    pub fn read(dir: &Path) -> SyncInfo {
        let v: Value = std::fs::read_to_string(dir.join("news-sync.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Value::Null);
        SyncInfo {
            last: v.get("last").and_then(Value::as_i64).unwrap_or(0),
            problem: v
                .get("problem")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            minutes: v.get("minutes").and_then(Value::as_i64).unwrap_or(0),
        }
    }

    /// Changes the file in `dir`.
    pub fn change(dir: &Path, f: impl FnOnce(&mut SyncInfo)) {
        let mut i = SyncInfo::read(dir);
        f(&mut i);
        let v = json!({"last": i.last, "problem": i.problem, "minutes": i.minutes});
        let _ = std::fs::write(dir.join("news-sync.json"), v.to_string());
    }
}

/// A story in the cache (this phone only).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Cached {
    /// Its key (every device agrees).
    pub key: String,
    /// Its feed's key.
    pub feed: String,
    /// The headline.
    pub title: String,
    /// The first lines, plain.
    pub summary: String,
    /// The whole story as the feed sent it (HTML), if it did.
    pub content: Option<String>,
    /// The full story fetched from the website (cleaned HTML), once fetched.
    pub full: Option<String>,
    /// The story's link.
    pub link: Option<String>,
    /// Who wrote it.
    pub author: Option<String>,
    /// When it was posted (or first seen).
    pub time: i64,
    /// Its picture's address.
    pub picture: Option<String>,
    /// A podcast episode's audio.
    pub audio: Option<String>,
    /// The episode's length in seconds.
    pub duration: Option<i64>,
    /// The key that finds it in another feed.
    pub same: Option<String>,
}

/// What's known about a feed from its last good check (this phone only).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FeedInfo {
    /// The feed's own title.
    pub title: String,
    /// Posts a day.
    pub per_day: f64,
    /// A podcast.
    pub podcast: bool,
    /// The newest post (ms).
    pub newest: i64,
}

/// The story cache and the checks (`news-cache.json`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cache {
    /// The stories.
    pub stories: Vec<Cached>,
    /// How each feed was last checked, by feed key.
    pub checks: BTreeMap<String, news::check::State>,
    /// The last check of each website (host → ms).
    pub sites: BTreeMap<String, i64>,
    /// What each feed's last good check said, by feed key.
    pub info: BTreeMap<String, FeedInfo>,
    /// New stories waiting for the day's notification (Notifications › When: Once a day), by key.
    pub digest: Vec<String>,
    /// When the day's notification last ran (ms; 0 never): it runs once for each day's time.
    pub digest_at: i64,
}

/// At most this many stories are cached.
pub const MAX_CACHED: usize = 6000;

impl Cache {
    /// A story by its key.
    pub fn story(&self, key: &str) -> Option<&Cached> {
        self.stories.iter().find(|s| s.key == key)
    }

    /// A feed's stories, newest first.
    pub fn of_feed(&self, feed: &str) -> Vec<&Cached> {
        let mut v: Vec<&Cached> = self.stories.iter().filter(|s| s.feed == feed).collect();
        v.sort_by_key(|s| std::cmp::Reverse(s.time));
        v
    }
}

/// A feed with its record id.
#[derive(Debug, Clone, PartialEq)]
pub struct FeedRow {
    /// The record's id.
    pub id: String,
    /// The feed's key (the id's last part).
    pub key: String,
    /// The feed.
    pub feed: model::Feed,
}

/// Everything in the collection, sorted into kinds.
#[derive(Debug, Clone, Default)]
pub struct All {
    /// Feeds, in their order.
    pub feeds: Vec<FeedRow>,
    /// Folders by id, in their order.
    pub folders: Vec<(String, Folder)>,
    /// Liked stories by record id.
    pub likes: Vec<(String, Like)>,
    /// Saved stories by record id.
    pub saved: Vec<(String, Saved)>,
    /// History, a record per day.
    pub history: Vec<(String, History)>,
    /// Stories other people shared with this person (Saved › Shared with me), newest first.
    pub shared: Vec<(String, Share)>,
    /// How Today looks.
    pub today: Today,
    /// What's read.
    pub read: ReadBook,
}

impl All {
    /// A feed by its key.
    pub fn feed(&self, key: &str) -> Option<&FeedRow> {
        self.feeds.iter().find(|f| f.key == key)
    }

    /// A folder by id.
    pub fn folder(&self, id: &str) -> Option<&Folder> {
        self.folders.iter().find(|(i, _)| i == id).map(|(_, f)| f)
    }

    /// A feed's name (its key when it's gone).
    pub fn feed_name(&self, key: &str) -> String {
        self.feed(key)
            .map(|f| f.feed.name.clone())
            .unwrap_or_else(|| key.to_string())
    }

    /// The feeds in a folder (None: not in a folder).
    pub fn in_folder(&self, folder: Option<&str>) -> Vec<&FeedRow> {
        self.feeds
            .iter()
            .filter(|f| f.feed.folder.as_deref() == folder)
            .collect()
    }

    /// Whether a story is liked.
    pub fn liked(&self, story: &str) -> bool {
        self.likes
            .iter()
            .any(|(id, _)| model::ids::last(id) == story)
    }

    /// Whether a story is saved.
    pub fn is_saved(&self, story: &str) -> bool {
        self.saved
            .iter()
            .any(|(id, _)| model::ids::last(id) == story)
    }

    /// The cached stories as the engine's lists take them, with read marks.
    pub fn stories(&self, cache: &Cache) -> Vec<news::lists::Story> {
        cache
            .stories
            .iter()
            .filter_map(|c| {
                let f = self.feed(&c.feed)?;
                Some(news::lists::Story {
                    key: c.key.clone(),
                    feed: c.feed.clone(),
                    folder: f.feed.folder.clone(),
                    title: c.title.clone(),
                    summary: c.summary.clone(),
                    same: c.same.clone(),
                    time: c.time,
                    read: self.read.is_read(&c.feed, &c.key),
                })
            })
            .collect()
    }
}

/// Why something couldn't be kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    /// The settings.
    pub settings: Settings,
    /// The app's own state.
    pub state: State,
    dir: PathBuf,
}

impl Kept {
    /// The folder everything is kept in.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Opens (or makes) what's kept in `dir`.
    pub fn open(dir: &Path) -> Result<Kept, Problem> {
        std::fs::create_dir_all(dir).map_err(|e| Problem(e.to_string()))?;
        let store = Store::open(&dir.join("store")).map_err(|e| Problem(e.to_string()))?;
        let settings = std::fs::read_to_string(dir.join("news-settings.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .map(Settings::from_map)
            .unwrap_or_default();
        let state = std::fs::read_to_string(dir.join("news-app.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .map(|v| State::read(&v))
            .unwrap_or_default();
        Ok(Kept {
            store,
            settings,
            state,
            dir: dir.to_path_buf(),
        })
    }

    /// Writes the settings file and the state (each whole, through a temporary file).
    pub fn save(&self) -> Result<(), Problem> {
        write_whole(
            &self.dir.join("news-settings.json"),
            &Value::Object(self.settings.values.clone()).to_string(),
        )?;
        write_whole(
            &self.dir.join("news-app.json"),
            &self.state.to_value().to_string(),
        )
    }

    /// The story cache and the checks.
    pub fn cache(&self) -> Cache {
        std::fs::read_to_string(self.dir.join("news-cache.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// Writes the story cache, keeping the newest [`MAX_CACHED`] stories.
    pub fn keep_cache(&self, cache: &mut Cache) {
        if cache.stories.len() > MAX_CACHED {
            cache.stories.sort_by_key(|s| std::cmp::Reverse(s.time));
            cache.stories.truncate(MAX_CACHED);
        }
        if let Ok(t) = serde_json::to_string(cache) {
            let _ = write_whole(&self.dir.join("news-cache.json"), &t);
        }
    }

    /// Changes the cache.
    pub fn change_cache(&self, f: impl FnOnce(&mut Cache)) {
        let mut c = self.cache();
        f(&mut c);
        self.keep_cache(&mut c);
    }

    /// The person on this phone: Plenty Connect's id once joined, else this phone's own.
    pub fn me(&self) -> String {
        if self.state.person.is_empty() {
            self.state.me.clone()
        } else {
            self.state.person.clone()
        }
    }

    /// Every record in the collection: (id, data).
    pub fn records(&self) -> Vec<(String, Value)> {
        self.store
            .list(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| !s.deleted)
            .map(|s| (s.id, s.data))
            .collect()
    }

    /// Everything, sorted into kinds.
    pub fn all(&self) -> All {
        let mut all = All::default();
        let me = self.me();
        for (id, data) in self.records() {
            match model::kind_of(&data) {
                "feed" => {
                    if let Some(feed) = model::from_value::<model::Feed>(&data) {
                        all.feeds.push(FeedRow {
                            key: model::ids::last(&id).to_string(),
                            id,
                            feed,
                        });
                    }
                }
                "folder" => {
                    if let Some(f) = model::from_value::<Folder>(&data) {
                        all.folders.push((id, f));
                    }
                }
                "like" => {
                    if let Some(l) = model::from_value::<Like>(&data) {
                        all.likes.push((id, l));
                    }
                }
                "saved" => {
                    if let Some(s) = model::from_value::<Saved>(&data) {
                        all.saved.push((id, s));
                    }
                }
                "history" => {
                    if let Some(h) = model::from_value::<History>(&data) {
                        all.history.push((id, h));
                    }
                }
                // only what others shared: the ones this person sent stay theirs
                "share" if model::ids::person(&id) != me => {
                    if let Some(s) = model::from_value::<Share>(&data) {
                        if s.from != me {
                            all.shared.push((id, s));
                        }
                    }
                }
                "today" if id == model::ids::today(&me) => {
                    if let Some(t) = model::from_value::<Today>(&data) {
                        all.today = t;
                    }
                }
                "read" => all.read.take(&data),
                _ => {}
            }
        }
        all.feeds.sort_by(|a, b| {
            a.feed
                .order
                .cmp(&b.feed.order)
                .then(a.feed.name.cmp(&b.feed.name))
        });
        all.folders
            .sort_by(|a, b| a.1.order.cmp(&b.1.order).then(a.1.name.cmp(&b.1.name)));
        all.likes
            .sort_by_key(|(_, l)| std::cmp::Reverse(l.liked_at));
        all.saved
            .sort_by_key(|(_, s)| std::cmp::Reverse(s.saved_at));
        all.history.sort_by(|a, b| b.0.cmp(&a.0));
        all.shared
            .sort_by_key(|(_, s)| std::cmp::Reverse(s.shared_at));
        all
    }

    /// One record's data.
    pub fn record(&self, id: &str) -> Option<Value> {
        self.store
            .get(COLLECTION, id)
            .ok()
            .flatten()
            .filter(|s| !s.deleted)
            .map(|s| s.data)
    }

    /// Keeps a record (it's marked to be sent).
    pub fn put(&self, id: &str, data: Value, now: i64) -> Result<(), Problem> {
        self.store
            .put(COLLECTION, id, data, now)
            .map_err(|e| Problem(e.to_string()))
    }

    /// Who a record is shared with ("" or `private` for nobody).
    pub fn share_of(&self, id: &str) -> String {
        self.store
            .get(COLLECTION, id)
            .ok()
            .flatten()
            .map(|s| s.share)
            .unwrap_or_default()
    }

    /// What's in the bin from News (feeds and folders): (id, data, when it went).
    pub fn bin(&self) -> Vec<(String, Value, i64)> {
        self.store
            .bin(COLLECTION)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| matches!(model::kind_of(&s.data), "feed" | "folder"))
            .map(|s| (s.id, s.data, s.deleted_at.unwrap_or(0)))
            .collect()
    }

    /// Keeps bytes as a file by their hash: the hash.
    pub fn keep_bytes(&self, bytes: &[u8]) -> Option<String> {
        let mut r = std::io::Cursor::new(bytes);
        self.store
            .keep_file(&mut r, 64 * 1024 * 1024)
            .ok()
            .map(|(h, _)| h.as_str().to_string())
    }

    /// A kept file's bytes.
    pub fn file_bytes(&self, hash: &str) -> Option<Vec<u8>> {
        let h = plenty_model::source::FileHash::parse(hash)?;
        let mut f = self.store.open_kept(&h).ok()?;
        let mut v = Vec::new();
        std::io::Read::read_to_end(&mut f, &mut v).ok()?;
        Some(v)
    }

    /// A feed's login (user, password), opened with the phone's Keystore.
    pub fn login(&self, phone: &dyn crate::phone::Phone, feed: &str) -> Option<(String, String)> {
        use base64::Engine;
        let sealed = self.state.logins.get(feed)?.as_str()?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(sealed)
            .ok()?;
        let plain = String::from_utf8(phone.open_sealed(&bytes)?).ok()?;
        let (u, p) = plain.split_once('\n')?;
        Some((u.to_string(), p.to_string()))
    }

    /// Keeps a feed's login sealed by the phone's Keystore (None takes it away). False when the phone can't seal.
    pub fn set_login(
        &mut self,
        phone: &dyn crate::phone::Phone,
        feed: &str,
        login: Option<(&str, &str)>,
    ) -> bool {
        use base64::Engine;
        match login {
            None => {
                self.state.logins.remove(feed);
            }
            Some((u, p)) => {
                let Some(sealed) = phone.seal(format!("{u}\n{p}").as_bytes()) else {
                    return false;
                };
                self.state.logins.insert(
                    feed.to_string(),
                    Value::String(base64::engine::general_purpose::STANDARD.encode(sealed)),
                );
            }
        }
        self.save().is_ok()
    }
}

fn write_whole(path: &Path, text: &str) -> Result<(), Problem> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| Problem(e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| Problem(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;

    #[test]
    fn records_state_and_cache_round_trip() {
        let (d, mut k, p) = Fake::kept();
        let feed = model::Feed {
            url: "https://lwn.net/headlines/rss".into(),
            name: "LWN.net".into(),
            ..Default::default()
        };
        k.put("me.feed.abc", model::to_value("feed", &feed), 1)
            .unwrap();
        assert_eq!(k.all().feeds.len(), 1);
        assert_eq!(k.all().feeds[0].key, "abc");
        k.state.welcomed = true;
        k.settings.set("check_every", json!("3h"));
        assert!(k.set_login(&p, "abc", Some(("dec", "kettle"))));
        k.save().unwrap();
        k.change_cache(|c| {
            c.stories.push(Cached {
                key: "s1".into(),
                feed: "abc".into(),
                title: "Kernel news".into(),
                ..Default::default()
            })
        });
        drop(k);
        let back = Kept::open(d.path()).unwrap();
        assert!(back.state.welcomed);
        assert_eq!(back.settings.text("check_every"), "3h");
        assert_eq!(back.settings.text("font"), "serif", "a starting value");
        assert_eq!(back.login(&p, "abc"), Some(("dec".into(), "kettle".into())));
        assert!(!serde_json::to_string(&back.state.to_value())
            .unwrap()
            .contains("kettle"));
        assert_eq!(back.cache().stories.len(), 1);
        assert_eq!(back.all().stories(&back.cache()).len(), 1);
    }

    #[test]
    fn phone_only_settings_stay() {
        let mut s = Settings::default();
        s.set("wifi_only", json!(true));
        s.set("font", json!("sans"));
        assert!(!s.to_sync().contains_key("wifi_only"));
        let mut other = Settings::default();
        other.take_synced(&s.values);
        assert!(!other.on("wifi_only"));
        assert_eq!(other.text("font"), "sans");
    }
}
