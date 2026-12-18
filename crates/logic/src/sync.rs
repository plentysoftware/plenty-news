//! Plenty Connect (design handover §7.2): one round of push and pull for the `news` collection through Plenty Core's
//! engine, following Settings › Plenty Connect › What this app sends (a kind turned off stays on this phone, waiting),
//! then the settings copy (Plenty Core's `settings_copy`), without this phone's own keys (Only on Wi-Fi, Only while
//! charging). Feed logins are never in a record.

use std::cell::RefCell;
use std::io::Read;

use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_sync::{Client, Engine};
use serde_json::Value;

use crate::keep::{Kept, Settings};
use crate::phone::Phone;

/// The setting that sends a kind of record.
pub fn send_key(kind: &str) -> &'static str {
    match kind {
        "feed" | "folder" | "share" => "send_feeds",
        "read" | "history" => "send_read",
        "like" | "saved" => "send_saved",
        "today" => "send_today",
        _ => "send_feeds",
    }
}

/// The store, as the engine sees it.
pub struct Source<'a> {
    /// What's kept.
    pub k: &'a Kept,
}

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        vec![news::COLLECTION.to_string()]
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        let list = self.k.store.pending(collection)?;
        let s = &self.k.settings;
        Ok(list
            .into_iter()
            .filter(|p| {
                let kind = p
                    .change
                    .data
                    .as_ref()
                    .map(|d| news::model::kind_of(d).to_string())
                    .unwrap_or_default();
                // a delete always goes; a change only when its kind is sent
                kind.is_empty() || s.on(send_key(&kind))
            })
            .collect())
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.k.store.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        self.k.store.apply(record)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.k.store.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.k.store.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.k.store.stays_here(change)
    }
}

/// The settings file, as the settings copy sees it.
struct Copy {
    settings: RefCell<Settings>,
    send: bool,
}

impl plenty_sync::settings_copy::SettingsFile for Copy {
    fn settings_json(&self) -> Value {
        if self.send {
            Value::Object(self.settings.borrow().to_sync())
        } else {
            Value::Object(Default::default())
        }
    }
    fn take_copy(&self, settings: &Value) {
        if let Some(m) = settings.as_object() {
            self.settings.borrow_mut().take_synced(m);
        }
    }
}

/// A record's id once the phone has joined, for one made before (`plenty_store::rekey`): News keeps everything by person, so
/// `<this phone's own id>.…` (`before`, `crate::act::me` before joining) becomes the person's, and a folder made here
/// (`<person>.folder.<n>`) takes the phone's prefix before its number, as one made after joining does.
pub fn joined_id(id: &str, before: &str, person: &str, prefix: &str) -> Option<String> {
    if before.is_empty() || person.is_empty() || before == person {
        return None;
    }
    let rest = id.strip_prefix(before)?.strip_prefix('.')?;
    let rest = match rest.strip_prefix("folder.") {
        Some(n) if plenty_store::rekey::device_part(n).is_none() => format!("folder.{prefix}{n}"),
        _ => rest.to_string(),
    };
    Some(format!("{person}.{rest}"))
}

/// Records made before joining take the person's ids (`plenty_store::rekey`).
pub fn own_ids(k: &Kept, prefix: &str) -> Result<plenty_store::rekey::Moves, String> {
    let (before, person) = (k.state.me.clone(), k.state.person.clone());
    plenty_store::rekey::on_join(&k.store, news::COLLECTION, prefix, |id, _| {
        joined_id(id, &before, &person, prefix)
    })
}

/// One round with the server: what was sent and fetched, or the problem in plain words.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let dir = k.dir().to_path_buf();
    if let Some(id) = client.person_id() {
        if k.state.person != id {
            k.state.person = id;
            let _ = k.save();
        }
    }
    // before the first push what's there comes down first (the person's records from their other phones) and the
    // records made before joining take the person's ids (Plenty Core's `Engine::ready_to_push`); then your own things
    // come back after a reinstall or on a new phone (`Engine::sync_restoring`), and what's waiting goes and comes
    let prefix = client.prefix().unwrap_or_default();
    let result = {
        let source = Source { k };
        let engine = Engine::new(client, &source);
        let restore = plenty_store::StoreRestore::new(&k.store, &prefix, &[news::COLLECTION]);
        engine
            .ready_to_push(
                plenty_store::rekey::due(&k.store, news::COLLECTION, &prefix),
                || own_ids(k, &prefix).map(|_| ()),
            )
            .and_then(|()| engine.sync_restoring(&restore))
            .map(|(r, _)| r)
    };
    let report = match result {
        Ok(r) => r,
        Err(e) => {
            crate::keep::SyncInfo::change(&dir, |i| i.problem = e.message.clone());
            return Err(e.message);
        }
    };
    let copy = Copy {
        settings: RefCell::new(k.settings.clone()),
        send: k.settings.on("send_settings"),
    };
    if client.settings_copy(&copy).is_ok() {
        let taken = copy.settings.into_inner();
        if taken != k.settings {
            k.settings = taken;
            let _ = k.save();
        }
    }
    let now = phone.now();
    crate::keep::SyncInfo::change(&dir, |i| {
        i.last = now;
        i.problem.clear();
    });
    phone.widgets_changed();
    phone.log(&format!(
        "sync: sent {} got {}",
        report.sent, report.received
    ));
    Ok((report.sent, report.received))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn records_made_before_joining_sync_under_the_persons_ids() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        k.state.me = "p1a2b3c".into();
        k.state.person = "per_aaaaaaaa".into();
        k.put("p1a2b3c.folder.1", json!({"name": "Tech"}), 1)
            .unwrap();
        k.put(
            "p1a2b3c.feed.k1",
            json!({"url": "https://example.org/feed", "name": "Example", "folder": "p1a2b3c.folder.1"}),
            1,
        )
        .unwrap();
        let p = "dev_abcdefgh.";
        own_ids(&k, p).unwrap();
        let mut sent: Vec<String> = k
            .store
            .pending(news::COLLECTION)
            .unwrap()
            .into_iter()
            .map(|x| x.change.id)
            .collect();
        sent.sort();
        let folder = format!("per_aaaaaaaa.folder.{p}1");
        assert_eq!(
            sent,
            vec!["per_aaaaaaaa.feed.k1".to_string(), folder.clone()]
        );
        // the feed is still in its folder
        let feed = k
            .store
            .get(news::COLLECTION, "per_aaaaaaaa.feed.k1")
            .unwrap()
            .unwrap();
        assert_eq!(feed.data["folder"], json!(folder));
        assert_eq!(
            joined_id("per_bbbbbbbb.feed.k2", "p1a2b3c", "per_aaaaaaaa", p),
            None
        );
    }

    #[test]
    fn every_kind_has_its_switch() {
        assert_eq!(send_key("feed"), "send_feeds");
        assert_eq!(send_key("read"), "send_read");
        assert_eq!(send_key("saved"), "send_saved");
        assert_eq!(send_key("today"), "send_today");
        for k in [
            "send_feeds",
            "send_read",
            "send_saved",
            "send_today",
            "send_settings",
        ] {
            assert!(news::settings::all().iter().any(|s| s.key == k), "{k}");
        }
    }
}
