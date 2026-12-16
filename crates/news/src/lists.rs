//! What Today, a feed's screen and Hidden today show (design handover §5.3, §5.5, §8.2): the same story from two
//! feeds once ("· also in …"), the chips (Unread, All, a folder), hidden words and feeds hidden from Today, the
//! three sorts, and the day labels ("Today · Monday 14 December", "Yesterday", "Saturday 12 December").

use std::collections::HashMap;

use crate::story::{hidden_by, Word};

/// A story as kept in the phone's cache.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Story {
    /// Its key.
    pub key: String,
    /// Its feed's key.
    pub feed: String,
    /// The feed's folder.
    pub folder: Option<String>,
    /// The headline.
    pub title: String,
    /// The short version.
    pub summary: String,
    /// The key that finds it in another feed (its cleaned link).
    pub same: Option<String>,
    /// When it was posted (or first seen, when the feed gives no date).
    pub time: i64,
    /// It's read.
    pub read: bool,
}

/// A row on Today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The story shown.
    pub story: Story,
    /// The other feeds that posted it ("· also in SBS News").
    pub also_in: Vec<String>,
}

/// Which chip is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chip {
    /// Unread only.
    Unread,
    /// Everything.
    All,
    /// One folder (its id).
    Folder(String),
}

/// The order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// Newest first.
    Newest,
    /// Oldest first.
    Oldest,
    /// Grouped by feed (feeds in `feed_order`, newest first within each).
    ByFeed,
}

impl Sort {
    /// From the stored key.
    pub fn from_key(k: &str) -> Sort {
        match k {
            "oldest" => Sort::Oldest,
            "feed" => Sort::ByFeed,
            _ => Sort::Newest,
        }
    }
}

/// What Today is asked to show.
#[derive(Debug, Clone)]
pub struct Ask<'a> {
    /// The chip.
    pub chip: Chip,
    /// The order.
    pub sort: Sort,
    /// Show a story once when two feeds post it.
    pub one_per_link: bool,
    /// Hidden words.
    pub hidden: &'a [Word],
    /// Feeds hidden from Today.
    pub hidden_feeds: &'a [String],
    /// Feeds in the person's order (for Grouped by feed).
    pub feed_order: &'a [String],
    /// Search words (empty: no search).
    pub search: &'a str,
}

/// Today's rows. `stories` in any order. Hidden stories are left out (see [`hidden_today`]).
pub fn today(stories: &[Story], ask: &Ask<'_>) -> Vec<Row> {
    let shown: Vec<&Story> = stories
        .iter()
        .filter(|s| !ask.hidden_feeds.contains(&s.feed))
        .filter(|s| {
            hidden_by(
                ask.hidden,
                &s.feed,
                s.folder.as_deref(),
                &s.title,
                &s.summary,
            )
            .is_none()
        })
        .filter(|s| ask.search.trim().is_empty() || matches_search(s, ask.search))
        .collect();
    let mut rows: Vec<Row> = once_per_link(shown, ask.one_per_link)
        .into_iter()
        .filter(|r| match &ask.chip {
            Chip::Unread => !r.story.read,
            Chip::All => true,
            Chip::Folder(f) => r.story.folder.as_deref() == Some(f.as_str()),
        })
        .collect();
    sort_rows(&mut rows, ask.sort, ask.feed_order);
    rows
}

fn matches_search(s: &Story, words: &str) -> bool {
    let hay = format!("{} {}", s.title, crate::feed::plain(&s.summary)).to_lowercase();
    words
        .split_whitespace()
        .all(|w| hay.contains(&w.to_lowercase()))
}

/// The same story from two feeds becomes one row: the earliest feed in the list keeps it, the others are "also in".
/// Read in any feed counts as read.
fn once_per_link(stories: Vec<&Story>, on: bool) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut by_same: HashMap<String, usize> = HashMap::new();
    for s in stories {
        if let (true, Some(same)) = (on, &s.same) {
            if let Some(&i) = by_same.get(same) {
                if let Some(r) = rows.get_mut(i) {
                    if r.story.feed != s.feed && !r.also_in.contains(&s.feed) {
                        r.also_in.push(s.feed.clone());
                    }
                    r.story.read |= s.read;
                }
                continue;
            }
            by_same.insert(same.clone(), rows.len());
        }
        rows.push(Row {
            story: s.clone(),
            also_in: Vec::new(),
        });
    }
    rows
}

fn sort_rows(rows: &mut [Row], sort: Sort, feed_order: &[String]) {
    match sort {
        Sort::Newest => rows.sort_by(|a, b| {
            b.story
                .time
                .cmp(&a.story.time)
                .then(a.story.key.cmp(&b.story.key))
        }),
        Sort::Oldest => rows.sort_by(|a, b| {
            a.story
                .time
                .cmp(&b.story.time)
                .then(a.story.key.cmp(&b.story.key))
        }),
        Sort::ByFeed => {
            let place = |f: &str| feed_order.iter().position(|x| x == f).unwrap_or(usize::MAX);
            rows.sort_by(|a, b| {
                place(&a.story.feed)
                    .cmp(&place(&b.story.feed))
                    .then(b.story.time.cmp(&a.story.time))
            });
        }
    }
}

/// Stories hidden from Today by a word, each with the word that hid it ("Hidden today").
pub fn hidden_today<'a>(stories: &'a [Story], hidden: &'a [Word]) -> Vec<(&'a Story, &'a str)> {
    stories
        .iter()
        .filter_map(|s| {
            hidden_by(hidden, &s.feed, s.folder.as_deref(), &s.title, &s.summary)
                .map(|w| (s, w.word.as_str()))
        })
        .collect()
}

/// The unread count for the Unread chip (once per link when that's on).
pub fn unread_count(stories: &[Story], ask: &Ask<'_>) -> usize {
    let a = Ask {
        chip: Chip::Unread,
        search: "",
        ..ask.clone()
    };
    today(stories, &a).len()
}

/// A day label: "Today · Monday 14 December", "Yesterday", "Saturday 12 December", and the year when it isn't this
/// year.
pub fn day_label(time: i64, now: i64, tz: &jiff::tz::TimeZone) -> String {
    let (Ok(t), Ok(n)) = (
        jiff::Timestamp::from_millisecond(time),
        jiff::Timestamp::from_millisecond(now),
    ) else {
        return String::new();
    };
    let d = t.to_zoned(tz.clone()).date();
    let today = n.to_zoned(tz.clone()).date();
    let words = if d.year() == today.year() {
        d.strftime("%A %-d %B").to_string()
    } else {
        d.strftime("%A %-d %B %Y").to_string()
    };
    if d == today {
        format!("Today · {words}")
    } else if today.yesterday().ok() == Some(d) {
        "Yesterday".into()
    } else {
        words
    }
}

/// The rows grouped under day labels, in the rows' order.
pub fn by_day(rows: &[Row], now: i64, tz: &jiff::tz::TimeZone) -> Vec<(String, Vec<Row>)> {
    let mut out: Vec<(String, Vec<Row>)> = Vec::new();
    for r in rows {
        let label = day_label(r.story.time, now, tz);
        match out.last_mut() {
            Some((l, v)) if *l == label => v.push(r.clone()),
            _ => out.push((label, vec![r.clone()])),
        }
    }
    out
}

/// "9:40 am" or "12 min ago" for a row's time.
pub fn time_words(time: i64, now: i64, tz: &jiff::tz::TimeZone) -> String {
    let mins = (now - time) / 60_000;
    if (0..60).contains(&mins) {
        return if mins < 1 {
            "Just now".into()
        } else {
            format!("{mins} min ago")
        };
    }
    jiff::Timestamp::from_millisecond(time)
        .map(|t| t.to_zoned(tz.clone()).strftime("%-I:%M %P").to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_797_205_200_000; // Monday 14 December 2026, 9:40 am in Brisbane

    fn st(
        key: &str,
        feed: &str,
        folder: Option<&str>,
        title: &str,
        same: Option<&str>,
        time: i64,
        read: bool,
    ) -> Story {
        Story {
            key: key.into(),
            feed: feed.into(),
            folder: folder.map(String::from),
            title: title.into(),
            summary: String::new(),
            same: same.map(String::from),
            time,
            read,
        }
    }

    fn ask<'a>(
        chip: Chip,
        hidden: &'a [Word],
        hidden_feeds: &'a [String],
        order: &'a [String],
    ) -> Ask<'a> {
        Ask {
            chip,
            sort: Sort::Newest,
            one_per_link: true,
            hidden,
            hidden_feeds,
            feed_order: order,
            search: "",
        }
    }

    fn stories() -> Vec<Story> {
        vec![
            st(
                "a",
                "abc",
                Some("au"),
                "Cyclone nears coast",
                Some("https://x/cyclone"),
                NOW - 1000,
                false,
            ),
            st(
                "b",
                "sbs",
                Some("au"),
                "Cyclone nears coast",
                Some("https://x/cyclone"),
                NOW - 500,
                true,
            ),
            st(
                "c",
                "lwn",
                Some("tech"),
                "Kernel news",
                None,
                NOW - 3000,
                false,
            ),
            st(
                "d",
                "lwn",
                Some("tech"),
                "Cricket scores",
                None,
                NOW - 2000,
                false,
            ),
            st("e", "fdroid", None, "Old one", None, NOW - 90_000_000, true),
        ]
    }

    #[test]
    fn once_per_link_and_also_in() {
        let order = vec!["abc".to_string(), "sbs".into(), "lwn".into()];
        let rows = today(&stories(), &ask(Chip::All, &[], &[], &order));
        let keys: Vec<&str> = rows.iter().map(|r| r.story.key.as_str()).collect();
        assert_eq!(keys, vec!["a", "d", "c", "e"]);
        assert_eq!(rows[0].also_in, vec!["sbs".to_string()]);
        // read in one feed: read in both
        assert!(rows[0].story.read);
        let mut off = ask(Chip::All, &[], &[], &order);
        off.one_per_link = false;
        assert_eq!(today(&stories(), &off).len(), 5);
    }

    #[test]
    fn chips_hidden_words_and_hidden_feeds() {
        let words = vec![Word {
            word: "cricket".into(),
            scope: None,
        }];
        let hidden_feeds = vec!["fdroid".to_string()];
        let unread = today(&stories(), &ask(Chip::Unread, &words, &hidden_feeds, &[]));
        assert_eq!(
            unread
                .iter()
                .map(|r| r.story.key.as_str())
                .collect::<Vec<_>>(),
            vec!["c"]
        );
        let tech = today(&stories(), &ask(Chip::Folder("tech".into()), &[], &[], &[]));
        assert_eq!(tech.len(), 2);
        let all = today(&stories(), &ask(Chip::All, &words, &hidden_feeds, &[]));
        assert_eq!(all.len(), 2);
        let s = stories();
        let h = hidden_today(&s, &words);
        assert_eq!(h.len(), 1);
        assert_eq!((h[0].0.key.as_str(), h[0].1), ("d", "cricket"));
        assert_eq!(unread_count(&s, &ask(Chip::All, &[], &[], &[])), 2);
    }

    #[test]
    fn sorts_and_search() {
        let order = vec!["lwn".to_string(), "abc".into()];
        let mut a = ask(Chip::All, &[], &[], &order);
        a.sort = Sort::Oldest;
        assert_eq!(today(&stories(), &a)[0].story.key, "e");
        a.sort = Sort::ByFeed;
        let keys: Vec<String> = today(&stories(), &a)
            .into_iter()
            .map(|r| r.story.key)
            .collect();
        assert_eq!(keys, vec!["d", "c", "a", "e"]);
        a.search = "KERNEL";
        assert_eq!(today(&stories(), &a).len(), 1);
    }

    #[test]
    fn day_labels() {
        let bris = jiff::tz::TimeZone::get("Australia/Brisbane").unwrap();
        assert_eq!(day_label(NOW, NOW, &bris), "Today · Monday 14 December");
        assert_eq!(day_label(NOW - 86_400_000, NOW, &bris), "Yesterday");
        assert_eq!(
            day_label(NOW - 2 * 86_400_000, NOW, &bris),
            "Saturday 12 December"
        );
        assert_eq!(
            day_label(NOW - 400 * 86_400_000, NOW, &bris),
            "Sunday 9 November 2025"
        );
        let rows = today(&stories(), &ask(Chip::All, &[], &[], &[]));
        let days = by_day(&rows, NOW, &bris);
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].1.len(), 3);
        assert_eq!(time_words(NOW - 12 * 60_000, NOW, &bris), "12 min ago");
        assert_eq!(time_words(NOW - 3 * 3_600_000, NOW, &bris), "6:40 am");
    }
}
