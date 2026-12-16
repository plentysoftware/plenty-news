//! What's been read (design handover §8.2, §9.2): story keys kept per feed per month, in `read` records
//! (`<personId>.read.<feedHash>.<yyyymm>`), split at 20,000 keys so a record stays well under 2 MB. Mark all as read
//! hands back exactly what it marked, so Undo puts back only that. Places in stories (newest 200) ride in a small
//! `positions` record.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

/// The most keys in one `read` record.
pub const SPLIT_AT: usize = 20_000;
/// How many places in stories are kept.
pub const POSITIONS_KEPT: usize = 200;

/// A story, as reading sees it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mark {
    /// The feed's key.
    pub feed: String,
    /// The story's key.
    pub key: String,
    /// The month it was read, `yyyymm`.
    pub month: String,
}

/// Everything read, by feed, then month.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadBook {
    by_feed: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    /// The newest story read in order, per feed (`up_to`).
    up_to: BTreeMap<String, String>,
}

/// What Mark all as read did, for Undo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marked(pub Vec<Mark>);

impl Marked {
    /// "42 marked as read".
    pub fn words(&self) -> String {
        format!("{} marked as read", self.0.len())
    }
}

/// `yyyymm` for a time, in a time zone.
pub fn month_of(ms: i64, tz: &jiff::tz::TimeZone) -> String {
    jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(tz.clone()).strftime("%Y%m").to_string())
        .unwrap_or_else(|_| "197001".into())
}

impl ReadBook {
    /// Whether a story is read.
    pub fn is_read(&self, feed: &str, key: &str) -> bool {
        self.by_feed
            .get(feed)
            .is_some_and(|m| m.values().any(|s| s.contains(key)))
    }

    /// Marks one story read. True when it wasn't before.
    pub fn mark(&mut self, m: &Mark) -> bool {
        if self.is_read(&m.feed, &m.key) {
            return false;
        }
        self.by_feed
            .entry(m.feed.clone())
            .or_default()
            .entry(m.month.clone())
            .or_default()
            .insert(m.key.clone())
    }

    /// Marks one story unread (Mark as unread).
    pub fn unmark(&mut self, feed: &str, key: &str) -> bool {
        let mut changed = false;
        if let Some(months) = self.by_feed.get_mut(feed) {
            for s in months.values_mut() {
                changed |= s.remove(key);
            }
        }
        changed
    }

    /// Marks many (Mark all as read, Mark everything above), handing back only the ones that changed.
    pub fn mark_all(&mut self, marks: &[Mark]) -> Marked {
        Marked(marks.iter().filter(|m| self.mark(m)).cloned().collect())
    }

    /// Undoes [`ReadBook::mark_all`].
    pub fn undo(&mut self, marked: &Marked) {
        for m in &marked.0 {
            self.unmark(&m.feed, &m.key);
        }
    }

    /// Sets the newest story read in order for a feed.
    pub fn set_up_to(&mut self, feed: &str, key: &str) {
        self.up_to.insert(feed.to_string(), key.to_string());
    }

    /// How many stories are read in all.
    pub fn count(&self) -> usize {
        self.by_feed
            .values()
            .flat_map(|m| m.values())
            .map(BTreeSet::len)
            .sum()
    }

    /// The `read` records: `(id, data)`. Ids are `<person>.read.<feed>.<yyyymm>`, then `…<yyyymm>-2` and on for
    /// each further 20,000 keys.
    pub fn records(&self, person: &str) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        for (feed, months) in &self.by_feed {
            for (month, keys) in months {
                let keys: Vec<&String> = keys.iter().collect();
                for (i, part) in keys.chunks(SPLIT_AT).enumerate() {
                    let id = if i == 0 {
                        format!("{person}.read.{feed}.{month}")
                    } else {
                        format!("{person}.read.{feed}.{month}-{}", i + 1)
                    };
                    let mut data =
                        json!({"kind": "read", "feed": feed, "month": month, "keys": part});
                    if let (0, Some(u)) = (i, self.up_to.get(feed)) {
                        if let Some(m) = data.as_object_mut() {
                            m.insert("up_to".into(), json!(u));
                        }
                    }
                    out.push((id, data));
                }
            }
        }
        out
    }

    /// Takes in a `read` record (from the store or Plenty Connect), adding its keys.
    pub fn take(&mut self, data: &Value) {
        let (Some(feed), Some(month)) = (
            data.get("feed").and_then(Value::as_str),
            data.get("month").and_then(Value::as_str),
        ) else {
            return;
        };
        let set = self
            .by_feed
            .entry(feed.to_string())
            .or_default()
            .entry(month.to_string())
            .or_default();
        for k in data
            .get("keys")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            set.insert(k.to_string());
        }
        if let Some(u) = data.get("up_to").and_then(Value::as_str) {
            self.up_to.insert(feed.to_string(), u.to_string());
        }
    }
}

/// Mark everything above as read: every story before `index` in the list as shown (newer than it, in the current
/// sort), and the story itself.
pub fn everything_above<T: Clone>(shown: &[T], index: usize) -> Vec<T> {
    shown.get(..=index).map(<[T]>::to_vec).unwrap_or_default()
}

/// Places in stories (0–100 % of the way down), newest last, at most 200.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Positions(pub Vec<(String, f64)>);

impl Positions {
    /// Keeps a story's place, as the newest.
    pub fn set(&mut self, key: &str, at: f64) {
        self.0.retain(|(k, _)| k != key);
        self.0.push((key.to_string(), at.clamp(0.0, 100.0)));
        let extra = self.0.len().saturating_sub(POSITIONS_KEPT);
        self.0.drain(..extra);
    }

    /// A story's place.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    /// As a record's data (`positions{}`).
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        for (k, v) in &self.0 {
            m.insert(k.clone(), json!(v));
        }
        json!({"kind": "read", "positions": m})
    }

    /// From a record's data.
    pub fn from_value(v: &Value) -> Positions {
        Positions(
            v.get("positions")
                .and_then(Value::as_object)
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, v)| Some((k.clone(), v.as_f64()?)))
                        .collect()
                })
                .unwrap_or_default(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(feed: &str, key: &str) -> Mark {
        Mark {
            feed: feed.into(),
            key: key.into(),
            month: "202612".into(),
        }
    }

    #[test]
    fn mark_all_and_undo_only_what_changed() {
        let mut b = ReadBook::default();
        b.mark(&m("f1", "a"));
        let done = b.mark_all(&[m("f1", "a"), m("f1", "b"), m("f2", "c")]);
        assert_eq!(done.0.len(), 2);
        assert_eq!(done.words(), "2 marked as read");
        assert!(b.is_read("f1", "b") && b.is_read("f2", "c"));
        b.undo(&done);
        assert!(b.is_read("f1", "a"), "read before, stays read");
        assert!(!b.is_read("f1", "b") && !b.is_read("f2", "c"));
    }

    #[test]
    fn records_split_and_come_back() {
        let mut b = ReadBook::default();
        let marks: Vec<Mark> = (0..SPLIT_AT + 5)
            .map(|i| m("feedA", &format!("k{i:06}")))
            .collect();
        b.mark_all(&marks);
        b.mark(&Mark {
            feed: "feedA".into(),
            key: "old".into(),
            month: "202611".into(),
        });
        b.set_up_to("feedA", "k000001");
        let recs = b.records("p1");
        let ids: Vec<&str> = recs.iter().map(|(i, _)| i.as_str()).collect();
        assert_eq!(
            ids,
            vec![
                "p1.read.feedA.202611",
                "p1.read.feedA.202612",
                "p1.read.feedA.202612-2"
            ]
        );
        assert_eq!(recs[1].1["keys"].as_array().unwrap().len(), SPLIT_AT);
        let mut back = ReadBook::default();
        for (_, v) in &recs {
            back.take(v);
        }
        assert_eq!(back, b);
        assert_eq!(back.count(), SPLIT_AT + 6);
        // one record stays well under 2 MB
        assert!(serde_json::to_vec(&recs[1].1).unwrap().len() < 2 * 1024 * 1024);
    }

    #[test]
    fn months_in_the_phones_zone() {
        let bris = jiff::tz::TimeZone::get("Australia/Brisbane").unwrap();
        // 30 November 2026, 11 pm in UTC is 1 December in Brisbane
        let t = 1_796_079_600_000;
        assert_eq!(month_of(t, &jiff::tz::TimeZone::UTC), "202611");
        assert_eq!(month_of(t, &bris), "202612");
    }

    #[test]
    fn everything_above_includes_the_story() {
        assert_eq!(
            everything_above(&["a", "b", "c", "d"], 2),
            vec!["a", "b", "c"]
        );
        assert!(everything_above(&["a"], 5).is_empty());
    }

    #[test]
    fn positions_keep_the_newest_200() {
        let mut p = Positions::default();
        for i in 0..250 {
            p.set(&format!("s{i}"), i as f64 / 3.0);
        }
        p.set("s100", 150.0);
        assert_eq!(p.0.len(), POSITIONS_KEPT);
        assert_eq!(p.get("s10"), None);
        assert_eq!(p.get("s100"), Some(100.0));
        assert_eq!(Positions::from_value(&p.to_value()), p);
    }
}
