//! Going online (design handover §8.1, answer N1): checking feeds politely, finding a website's feeds, a feed's
//! preview, and the full story. Every hop is looked at before it's taken: never the phone itself or the person's own
//! network unless they typed that address in Add a feed by hand; plain http only to the feed's own website while
//! Settings › Privacy and security › Going online › Feeds without a locked connection is on. Nothing here runs on
//! the screen's thread, and the store is touched only between fetches.

use news::check::{self, Allowed, Answer, FeedProblem, Next};
use news::feed::{Feed, MAX_FEED_BYTES};

use crate::keep::{Cached, FeedInfo, Kept};
use crate::phone::{Net, Notice, Phone, Reply};

/// How a phone's browser names itself, so websites answer as they would a browser.
pub const USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Mobile Safari/537.36";
/// At most this many redirects.
pub const MAX_HOPS: usize = 5;
/// A web page's limit (finding feeds, the full story).
pub const PAGE_BYTES: u64 = 5 * 1024 * 1024;

fn host(url: &str) -> String {
    url::Url::parse(url.trim())
        .ok()
        .and_then(|u| {
            u.host_str()
                .map(|h| h.trim_start_matches("www.").to_ascii_lowercase())
        })
        .unwrap_or_default()
}

fn basic(user: &str, password: &str) -> String {
    use base64::Engine;
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
    )
}

/// One fetch with redirects followed and each hop checked: (the reply, the address it finally came from). `typed`:
/// the person typed this address (their own network and plain http to it are allowed).
pub fn get(
    net: &dyn Net,
    url: &str,
    max: u64,
    typed: bool,
    unlocked_on: bool,
    headers: &[(&str, &str)],
) -> Option<(Reply, String)> {
    let mut address = url.trim().to_string();
    for _ in 0..=MAX_HOPS {
        let allowed = check::may_fetch(&address, typed, unlocked_on);
        let plain = match allowed {
            Allowed::Locked => None,
            Allowed::Unlocked => Some(host_raw(&address)),
            _ => return None,
        };
        if !typed {
            let resolve = |h: &str| net.resolve(h);
            if !plenty_web::is_public(&address, &resolve) {
                return None;
            }
        }
        let r = net.get(&address, max, plain.as_deref(), headers)?;
        if (300..400).contains(&r.status) && r.status != 304 {
            let to = r.location.clone()?;
            address = plenty_web::resolve(&address, &to);
            continue;
        }
        return Some((r, address));
    }
    None
}

fn host_raw(url: &str) -> String {
    url::Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_default()
}

/// What a check round did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Checked {
    /// Feeds checked.
    pub feeds: usize,
    /// New stories.
    pub new: usize,
    /// Feeds with a problem now.
    pub problems: usize,
}

/// Turns a feed's items into cached stories.
pub fn stories_of(feed_key: &str, feed: &Feed, now: i64) -> Vec<Cached> {
    feed.items
        .iter()
        .map(|i| Cached {
            key: news::story::story_key(feed_key, i),
            feed: feed_key.to_string(),
            title: if i.title.trim().is_empty() {
                news::feed::plain(&i.summary).chars().take(80).collect()
            } else {
                i.title.clone()
            },
            summary: news::feed::plain(&i.summary),
            content: i.content.clone(),
            full: None,
            link: i.link.clone(),
            author: i.author.clone(),
            time: i.published.or(i.updated).unwrap_or(now).min(now),
            picture: i.picture.clone(),
            audio: i
                .enclosure
                .as_ref()
                .filter(|e| e.is_audio())
                .map(|e| e.url.clone()),
            duration: i.duration_secs,
            same: news::story::same_story_key(i),
        })
        .collect()
}

/// Checks the feeds that are due (`asked`: pull to refresh or Check now, which skips the interval but never the 15
/// minutes per website); `only`: one feed's key. New stories go into the cache; notifications follow Settings ›
/// Notifications. Background checks never show a notification of their own.
pub fn check(
    k: &Kept,
    phone: &dyn Phone,
    net: &dyn Net,
    asked: bool,
    only: Option<&str>,
) -> Checked {
    let all = k.all();
    let now = phone.now();
    let every = k.settings.check_minutes() * 60_000;
    let unlocked_on = k.settings.on("online_unlocked");
    let mut done = Checked::default();
    let mut fresh: Vec<(String, Vec<Cached>)> = Vec::new();
    for row in &all.feeds {
        if only.is_some_and(|o| o != row.key) {
            continue;
        }
        let cache = k.cache();
        let mut state = cache.checks.get(&row.key).cloned().unwrap_or_default();
        let site = host(&row.feed.url);
        let site_checked = cache.sites.get(&site).copied().unwrap_or(0);
        match check::may_fetch(&row.feed.url, row.feed.by_hand, unlocked_on) {
            Allowed::PausedUnlocked => {
                state.problem = Some(FeedProblem::Paused);
                k.change_cache(|c| {
                    c.checks.insert(row.key.clone(), state.clone());
                });
                continue;
            }
            Allowed::OwnNetwork | Allowed::NotWeb => continue,
            Allowed::Locked | Allowed::Unlocked => {}
        }
        if !check::due(&state, now, every, site_checked, asked) {
            continue;
        }
        done.feeds += 1;
        let mut headers: Vec<(String, String)> = check::request_headers(&state);
        headers.push(("User-Agent".into(), USER_AGENT.into()));
        headers.push((
            "Accept".into(),
            "application/rss+xml, application/atom+xml, application/feed+json, application/xml;q=0.9, */*;q=0.8"
                .into(),
        ));
        if let Some((u, p)) = k.login(phone, &row.key) {
            headers.push(("Authorization".into(), basic(&u, &p)));
        }
        let h: Vec<(&str, &str)> = headers
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let mut address = row.feed.url.clone();
        let mut parsed: Option<Feed> = None;
        let mut take_over: Option<String> = None;
        for _ in 0..=MAX_HOPS {
            let answer = match get_one(net, &address, row.feed.by_hand, unlocked_on, &h) {
                None => Answer::NoAnswer,
                Some(r) if r.status == 304 => Answer::NotModified,
                Some(r) if (300..400).contains(&r.status) => match r.location.as_deref() {
                    Some(l) => Answer::Redirect {
                        to: plenty_web::resolve(&address, l),
                        permanent: matches!(r.status, 301 | 308),
                    },
                    None => Answer::NoAnswer,
                },
                Some(r) if (200..300).contains(&r.status) => {
                    match news::feed::parse(&r.body, &address) {
                        Ok(f) => {
                            parsed = Some(f);
                            Answer::Fresh {
                                etag: r.etag.clone(),
                                last_modified: r.last_modified.clone(),
                            }
                        }
                        Err(_) => Answer::NotAFeed,
                    }
                }
                Some(r) if r.status == 401 || r.status == 403 => {
                    Answer::Status(r.status, r.retry_after)
                }
                Some(r) => Answer::Status(r.status, r.retry_after),
            };
            match check::after(&mut state, answer, now) {
                Next::Follow { to, take_over: t } => {
                    if t {
                        take_over = Some(to.clone());
                    }
                    address = to;
                }
                _ => break,
            }
        }
        if let Some(to) = take_over {
            crate::act::change_feed(k, phone, &row.key, |f| f.url = to.clone());
        }
        if state.problem.is_some() {
            done.problems += 1;
        }
        let stories = parsed
            .as_ref()
            .map(|f| stories_of(&row.key, f, now))
            .unwrap_or_default();
        let mut new: Vec<Cached> = Vec::new();
        k.change_cache(|c| {
            c.checks.insert(row.key.clone(), state.clone());
            c.sites.insert(site.clone(), now);
            if let Some(f) = &parsed {
                c.info.insert(
                    row.key.clone(),
                    FeedInfo {
                        title: f.title.clone(),
                        per_day: f.per_day(),
                        podcast: f.is_podcast(),
                        newest: stories.iter().map(|s| s.time).max().unwrap_or(0),
                    },
                );
            }
            for s in &stories {
                if let Some(old) = c.stories.iter_mut().find(|x| x.key == s.key) {
                    // a story changed by its website keeps the full story already fetched
                    let full = old.full.take();
                    *old = Cached { full, ..s.clone() };
                } else {
                    c.stories.push(s.clone());
                    new.push(s.clone());
                }
            }
        });
        done.new += new.len();
        if !new.is_empty() {
            fresh.push((row.key.clone(), new));
        }
    }
    notify(k, phone, &fresh);
    if done.new > 0 {
        phone.widgets_changed();
    }
    phone.log(&format!(
        "check: {} feeds, {} new, {} problems",
        done.feeds, done.new, done.problems
    ));
    done
}

fn get_one(
    net: &dyn Net,
    address: &str,
    typed: bool,
    unlocked_on: bool,
    headers: &[(&str, &str)],
) -> Option<Reply> {
    let plain = match check::may_fetch(address, typed, unlocked_on) {
        Allowed::Locked => None,
        Allowed::Unlocked => Some(host_raw(address)),
        _ => return None,
    };
    if !typed {
        let resolve = |h: &str| net.resolve(h);
        if !plenty_web::is_public(address, &resolve) {
            return None;
        }
    }
    net.get(address, MAX_FEED_BYTES as u64, plain.as_deref(), headers)
}

/// The notifications for new stories (handover 5.31): feeds chosen in Change feed, and watch words.
fn notify(k: &Kept, phone: &dyn Phone, fresh: &[(String, Vec<Cached>)]) {
    let all = k.all();
    let s = &k.settings;
    let watch = s.words("watch_words");
    for (feed, new) in fresh {
        let Some(row) = all.feed(feed) else { continue };
        let name = row.feed.name.clone();
        for c in new {
            if let Some(word) = watch.iter().find(|w| {
                let counts = match w.scope.as_deref() {
                    None => true,
                    Some(x) => x == feed || Some(x) == row.feed.folder.as_deref(),
                };
                counts
                    && news::story::mentions(
                        &news::story::words_text(&c.title, &c.summary),
                        &w.word,
                    )
            }) {
                phone.show(&Notice {
                    id: note_id(&c.key),
                    channel: "news.watch".into(),
                    title: crate::fill("nw_note_watch", &[&word.word, &name]),
                    text: c.title.clone(),
                    open: format!("story:{}", c.key),
                });
            }
        }
        if !(row.feed.notify && s.on("notify_new") && s.text("notify_when") == "posted") {
            continue;
        }
        let Some(first) = new.first() else { continue };
        let (title, text) = if new.len() == 1 {
            (crate::fill("nw_note_new", &[&name]), first.title.clone())
        } else {
            (
                crate::fill("nw_note_new_many", &[&new.len().to_string(), &name]),
                crate::fill(
                    "nw_note_and_more",
                    &[&first.title, &(new.len() - 1).to_string()],
                ),
            )
        };
        phone.show(&Notice {
            id: note_id(feed),
            channel: "news.new".into(),
            title,
            text,
            open: if new.len() == 1 {
                format!("story:{}", first.key)
            } else {
                format!("feed:{feed}")
            },
        });
    }
}

/// A notification's number from a key (the same key, the same notification).
pub fn note_id(key: &str) -> i32 {
    let mut h: u32 = 2166136261;
    for b in key.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16777619);
    }
    (h & 0x3FFF_FFFF) as i32 + 1000
}

/// What Add a feed found at an address.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    /// The address is a feed: its address and what it holds.
    Feed(String, Box<Feed>),
    /// The website names several feeds: (address, title).
    Several(Vec<(String, String)>),
    /// Nothing found, in plain words.
    Nothing(String),
}

/// Finds the feeds at an address the person pasted or typed (handover 5.8): the address as a feed; else the page's
/// own `<link rel="alternate">`; else the usual places; YouTube channel pages to their feed. Nothing is asked of
/// anyone but the website.
pub fn find(net: &dyn Net, address: &str, typed: bool, unlocked_on: bool) -> Found {
    let url = check::from_feed_scheme(address.trim());
    let h = [("User-Agent", USER_AGENT)];
    let Some((r, at)) = get(net, &url, MAX_FEED_BYTES as u64, typed, unlocked_on, &h) else {
        return Found::Nothing(crate::w("nw_find_no_answer"));
    };
    if !(200..300).contains(&r.status) {
        return Found::Nothing(crate::w("nw_find_no_answer"));
    }
    if let Ok(f) = news::feed::parse(&r.body, &at) {
        return Found::Feed(at, Box::new(f));
    }
    let html = plenty_web::page_text(&r.body, &r.content_type);
    let mut candidates: Vec<(String, String)> = Vec::new();
    if news::find::is_youtube(&at) {
        if let Some(f) = news::find::youtube_feed(&at, &html) {
            candidates.push((f, String::new()));
        }
    }
    for f in news::find::in_page(&html, &at) {
        if !candidates.iter().any(|(u, _)| *u == f.url) {
            candidates.push((f.url, f.title));
        }
    }
    if candidates.len() > 1 {
        return Found::Several(candidates);
    }
    if candidates.is_empty() {
        candidates = news::find::usual_places(&at)
            .into_iter()
            .map(|u| (u, String::new()))
            .collect();
    }
    for (u, _) in candidates {
        if let Some((r, at2)) = get(net, &u, MAX_FEED_BYTES as u64, typed, unlocked_on, &h) {
            if (200..300).contains(&r.status) {
                if let Ok(f) = news::feed::parse(&r.body, &at2) {
                    return Found::Feed(at2, Box::new(f));
                }
            }
        }
    }
    Found::Nothing(crate::w("nw_find_nothing"))
}

/// The full story from the website (handover 5.28): the readable part of its page, cleaned, tracking pixels taken
/// out, kept in the cache. None when the website didn't let News have it.
pub fn full_story(k: &Kept, net: &dyn Net, key: &str) -> Option<String> {
    let c = k.cache().story(key).cloned()?;
    if let Some(f) = c.full {
        return Some(f);
    }
    if !k.settings.on("online_full_story") {
        return None;
    }
    let link = c.link?;
    let (r, at) = get(
        net,
        &link,
        PAGE_BYTES,
        false,
        k.settings.on("online_unlocked"),
        &[("User-Agent", USER_AGENT)],
    )?;
    if !(200..300).contains(&r.status) {
        return None;
    }
    let html = plenty_web::page_text(&r.body, &r.content_type);
    let copy = plenty_links::readable::copy(&at, &html)?;
    let clean = plenty_links::pixels::drop_pixels(&copy.html);
    // the copy starts with its title as <h1>; the reader shows the title itself
    let body = match clean.find("</h1>") {
        Some(i) if clean.starts_with("<h1>") => clean.get(i + 5..).unwrap_or("").to_string(),
        _ => clean,
    };
    k.change_cache(|cache| {
        if let Some(s) = cache.stories.iter_mut().find(|s| s.key == key) {
            s.full = Some(body.clone());
        }
    });
    Some(body)
}

/// Whether a story gets its full story: Settings › Feeds and updates › Get the full story, or the feed's own switch.
pub fn wants_full(k: &Kept, feed: &str) -> bool {
    match k.settings.text("full_story").as_str() {
        "always" => true,
        "never" => false,
        _ => k.all().feed(feed).is_some_and(|f| f.feed.full_story),
    }
}

/// Clean-up (handover §8.3), once a day: read stories older than Keep read stories and unread ones older than Keep
/// unread stories go from the cache; liked and saved ones stay; History follows Keep history.
pub fn clean_up(k: &mut Kept, phone: &dyn Phone) -> usize {
    let now = phone.now();
    if !news::cleanup::due(k.state.cleaned, now) {
        return 0;
    }
    let all = k.all();
    let keep_read = news::settings::keep_days(&k.settings.get("keep_read_days"));
    let keep_unread = news::settings::keep_days(&k.settings.get("keep_unread_days"));
    let mut gone = 0;
    k.change_cache(|c| {
        let before = c.stories.len();
        c.stories.retain(|s| {
            let kept = all.liked(&s.key) || all.is_saved(&s.key);
            !news::cleanup::goes(
                s.time,
                all.read.is_read(&s.feed, &s.key),
                kept,
                now,
                keep_read,
                keep_unread,
            )
        });
        // stories of feeds no longer followed go too
        c.stories.retain(|s| all.feed(&s.feed).is_some());
        gone = before - c.stories.len();
    });
    let days = news::cleanup::history_days(&k.settings.get("keep_history"), keep_read);
    for (id, h) in &all.history {
        let start = h.opened.iter().map(|o| o.time).max().unwrap_or(0);
        if news::cleanup::history_goes(start, now, days) {
            let _ = k.store.delete(news::COLLECTION, id, now);
        }
    }
    k.state.cleaned = now;
    let _ = k.save();
    gone
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, FakeNet};

    const RSS: &str = r#"<?xml version="1.0"?><rss version="2.0"><channel><title>Made-up News</title><link>https://news.example/</link>
<item><title>Dam levels rise</title><link>https://news.example/a?utm_source=x</link><guid>a1</guid><pubDate>Mon, 14 Dec 2026 09:40:00 +1000</pubDate><description>The first lines.</description></item>
<item><title>Cyclone watch issued</title><link>https://news.example/b</link><guid>b1</guid><pubDate>Mon, 14 Dec 2026 08:00:00 +1000</pubDate><description>Coast warned.</description></item>
</channel></rss>"#;

    #[test]
    fn a_check_brings_stories_once_and_tells_of_watch_words() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        let mut net = FakeNet::default();
        net.page("https://news.example/feed", RSS, "application/rss+xml");
        let key = crate::act::subscribe(
            &mut k,
            &p,
            "https://news.example/feed",
            "Made-up",
            None,
            false,
            false,
        )
        .unwrap();
        crate::act::change_feed(&k, &p, &key, |f| f.notify = true);
        crate::act::add_word(&mut k, "watch_words", "cyclone", None);
        let c = check(&k, &p, &net, true, None);
        assert_eq!((c.feeds, c.new), (1, 2));
        assert_eq!(k.cache().stories.len(), 2);
        let shown = p.shown.borrow().clone();
        assert!(shown.iter().any(|n| n.channel == "news.watch"));
        assert!(shown.iter().any(|n| n.channel == "news.new"));
        // never one website more than once in 15 minutes, even when asked
        assert_eq!(check(&k, &p, &net, true, None).feeds, 0);
        p.now.set(p.now.get() + 16 * 60_000);
        assert_eq!(check(&k, &p, &net, true, None).new, 0);
    }

    #[test]
    fn plain_http_waits_while_the_switch_is_off() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        let net = FakeNet::default();
        let key = crate::act::subscribe(
            &mut k,
            &p,
            "http://www.bom.gov.au/x.xml",
            "BoM",
            None,
            false,
            false,
        )
        .unwrap();
        k.settings.set("online_unlocked", serde_json::json!(false));
        check(&k, &p, &net, true, None);
        assert_eq!(
            k.cache().checks.get(&key).and_then(|s| s.problem.clone()),
            Some(FeedProblem::Paused)
        );
    }

    #[test]
    fn finding_a_feed_from_a_page() {
        let mut net = FakeNet::default();
        net.page(
            "https://news.example/",
            r#"<html><head><link rel="alternate" type="application/rss+xml" href="/feed"></head></html>"#,
            "text/html",
        );
        net.page("https://news.example/feed", RSS, "application/rss+xml");
        match find(&net, "https://news.example/", false, true) {
            Found::Feed(u, f) => {
                assert_eq!(u, "https://news.example/feed");
                assert_eq!(f.items.len(), 2);
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            find(&net, "https://nothing.example/", false, true),
            Found::Nothing(_)
        ));
    }

    #[test]
    fn clean_up_keeps_liked_and_saved() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        let key = crate::act::subscribe(
            &mut k,
            &p,
            "https://news.example/feed",
            "M",
            None,
            false,
            false,
        )
        .unwrap();
        k.change_cache(|c| {
            for (s, t) in [("old", 0), ("liked", 0), ("new", p.now())] {
                c.stories.push(Cached {
                    key: s.into(),
                    feed: key.clone(),
                    time: t,
                    ..Default::default()
                });
            }
        });
        crate::act::set_like(&k, &p, "liked", true);
        assert_eq!(clean_up(&mut k, &p), 1);
        assert_eq!(clean_up(&mut k, &p), 0, "once a day");
    }
}
