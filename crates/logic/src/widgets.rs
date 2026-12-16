//! What Today shows, worked out once for the screens and the widgets (design handover 5.3, 5.30): the rows for a
//! chip, hidden words and feeds hidden from Today, the unread count, and the Today and unread widgets' words.

use news::lists::{self, Ask, Chip, Row, Sort};
use news::story::Word;

use crate::keep::{All, Cache, Kept};
use crate::phone::{tz, Phone};

/// What Today needs that's owned (the engine's `Ask` borrows from it).
#[derive(Debug, Clone, Default)]
pub struct Asking {
    /// Hidden words.
    pub hidden: Vec<Word>,
    /// Feeds hidden from Today.
    pub hidden_feeds: Vec<String>,
    /// Feeds in order.
    pub order: Vec<String>,
    /// One story when two feeds post it.
    pub one_per_link: bool,
    /// The sort.
    pub sort: String,
}

impl Asking {
    /// From what's kept.
    pub fn of(k: &Kept, all: &All) -> Asking {
        Asking {
            hidden: k.settings.words("hidden_words"),
            hidden_feeds: all
                .feeds
                .iter()
                .filter(|f| f.feed.hidden_from_today)
                .map(|f| f.key.clone())
                .collect(),
            order: all.feeds.iter().map(|f| f.key.clone()).collect(),
            one_per_link: k.settings.on("one_per_link"),
            sort: all.today.sort.clone(),
        }
    }

    /// The engine's question.
    pub fn ask<'a>(&'a self, chip: Chip, search: &'a str) -> Ask<'a> {
        Ask {
            chip,
            sort: Sort::from_key(&self.sort),
            one_per_link: self.one_per_link,
            hidden: &self.hidden,
            hidden_feeds: &self.hidden_feeds,
            feed_order: &self.order,
            search,
        }
    }
}

/// Today's rows for a chip, and the unread count.
pub fn today(k: &Kept, all: &All, cache: &Cache, chip: Chip, search: &str) -> (Vec<Row>, usize) {
    let a = Asking::of(k, all);
    let stories = all.stories(cache);
    let rows = lists::today(&stories, &a.ask(chip, search));
    let unread = lists::unread_count(&stories, &a.ask(Chip::Unread, ""));
    (rows, unread)
}

/// One row of the Today widget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidgetStory {
    /// The story's key (a tap opens it).
    pub key: String,
    /// "ABC News · 12 min ago".
    pub line: String,
    /// The headline.
    pub title: String,
}

/// The Today widget: its title ("Today · 42 unread") and the newest unread stories.
pub fn today_widget(k: &Kept, phone: &dyn Phone, max: usize) -> (String, Vec<WidgetStory>) {
    let all = k.all();
    let cache = k.cache();
    let (rows, unread) = today(k, &all, &cache, Chip::Unread, "");
    let zone = tz(phone);
    let now = phone.now();
    let list = rows
        .iter()
        .take(max)
        .map(|r| WidgetStory {
            key: r.story.key.clone(),
            line: format!(
                "{} · {}",
                all.feed_name(&r.story.feed),
                lists::time_words(r.story.time, now, &zone)
            ),
            title: r.story.title.clone(),
        })
        .collect();
    (crate::fill("nw_widget_title", &[&unread.to_string()]), list)
}

/// The unread widget's number.
pub fn unread(k: &Kept) -> usize {
    let all = k.all();
    let cache = k.cache();
    today(k, &all, &cache, Chip::Unread, "").1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::Fake;
    use crate::keep::Cached;

    #[test]
    fn the_widget_counts_unread_and_leaves_hidden_out() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        let key =
            crate::act::subscribe(&mut k, &p, "https://lwn.net/rss", "LWN", None, false, false)
                .unwrap();
        k.change_cache(|c| {
            for (s, t) in [
                ("a", "Kernel 7.0 out"),
                ("b", "Cricket scores"),
                ("c", "Rust in the kernel"),
            ] {
                c.stories.push(Cached {
                    key: s.into(),
                    feed: key.clone(),
                    title: t.into(),
                    time: p.now() - 60_000,
                    ..Default::default()
                });
            }
        });
        crate::act::add_word(&mut k, "hidden_words", "cricket", None);
        crate::act::mark_read(&k, &p, &["c".into()], true);
        assert_eq!(unread(&k), 1);
        let (title, rows) = today_widget(&k, &p, 10);
        assert!(title.contains('1'));
        assert_eq!(rows.len(), 1);
        assert!(rows[0].line.starts_with("LWN · "));
    }
}
