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
    // The longest-waiting feed first (never checked first of all): two feeds on one website take turns under the
    // 15 minutes, instead of the first always winning and the second never being read (the Pixel check, 17 Dec)
    let mut order: Vec<&_> = all.feeds.iter().collect();
    {
        let cache = k.cache();
        order.sort_by_key(|r| cache.checks.get(&r.key).map(|s| s.checked).unwrap_or(0));
    }
    for row in order {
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

/// The notifications for new stories (handover 5.31): feeds chosen in Change feed, and watch words. With
/// Notifications › When: Once a day, the chosen feeds' new stories wait for the day's notification ([`digest`]);
/// watch words always tell straight away.
fn notify(k: &Kept, phone: &dyn Phone, fresh: &[(String, Vec<Cached>)]) {
    let all = k.all();
    let s = &k.settings;
    let watch = s.words("watch_words");
    let daily = s.text("notify_when") == "daily";
    let mut waiting: Vec<String> = Vec::new();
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
                    actions: one_story_buttons(&c.key),
                });
            }
        }
        if !(row.feed.notify && s.on("notify_new")) {
            continue;
        }
        if daily {
            waiting.extend(new.iter().map(|c| c.key.clone()));
            continue;
        }
        let refs: Vec<&Cached> = new.iter().collect();
        if let Some(n) = feed_notice(feed, &name, &refs) {
            phone.show(&n);
        }
    }
    if !waiting.is_empty() {
        k.change_cache(|c| {
            for key in waiting {
                if !c.digest.contains(&key) {
                    c.digest.push(key);
                }
            }
        });
    }
}

/// Save · Mark as read, for a notification about one story.
fn one_story_buttons(key: &str) -> Vec<(String, String)> {
    vec![
        (format!("save:{key}"), crate::w("nw_save")),
        (format!("read:{key}"), crate::w("nw_mark_read")),
    ]
}

/// At most this many stories are named in a Mark all as read button.
const MAX_IN_BUTTON: usize = 100;

/// A feed's notification of its new stories: "New from ABC News" / the headline · Save · Mark as read; or "3 new
/// stories from LWN.net" / "[first headline] and 2 more" · Mark all as read.
fn feed_notice(feed: &str, name: &str, new: &[&Cached]) -> Option<Notice> {
    let first = new.first()?;
    Some(if new.len() == 1 {
        Notice {
            id: note_id(feed),
            channel: "news.new".into(),
            title: crate::fill("nw_note_new", &[name]),
            text: first.title.clone(),
            open: format!("story:{}", first.key),
            actions: one_story_buttons(&first.key),
        }
    } else {
        let keys: Vec<&str> = new
            .iter()
            .take(MAX_IN_BUTTON)
            .map(|c| c.key.as_str())
            .collect();
        Notice {
            id: note_id(feed),
            channel: "news.new".into(),
            title: crate::fill("nw_note_new_many", &[&new.len().to_string(), name]),
            text: crate::fill(
                "nw_note_and_more",
                &[&first.title, &(new.len() - 1).to_string()],
            ),
            open: format!("feed:{feed}"),
            actions: vec![(format!("read:{}", keys.join(",")), crate::w("nw_mark_all"))],
        }
    })
}

/// The day's notification (Notifications › When: Once a day): the chosen feeds' new stories since the last one, still
/// unread, one notification a feed. How many were shown.
///
/// It runs once for each day's time: the quiet wake-up and the background job planned for the same time (whichever
/// comes first) both ask, and the second finds it done. A run up to [`DIGEST_EARLY_MS`] before the time counts as
/// that day's.
pub fn digest(k: &Kept, phone: &dyn Phone) -> usize {
    let s = &k.settings;
    let daily = s.on("notify_new") && s.text("notify_when") == "daily";
    if daily {
        let slot = slot_before(
            phone.now() + DIGEST_EARLY_MS,
            &crate::phone::tz(phone),
            &s.text("notify_time"),
        );
        if k.cache().digest_at >= slot {
            return 0;
        }
    }
    let mut waiting = Vec::new();
    let now = phone.now();
    k.change_cache(|c| {
        waiting = std::mem::take(&mut c.digest);
        if daily {
            c.digest_at = now;
        }
    });
    if !daily {
        return 0;
    }
    let all = k.all();
    let cache = k.cache();
    let mut shown = 0;
    for row in &all.feeds {
        if !row.feed.notify {
            continue;
        }
        let mut new: Vec<&Cached> = waiting
            .iter()
            .filter_map(|key| cache.story(key))
            .filter(|c| c.feed == row.key && !all.read.is_read(&c.feed, &c.key))
            .collect();
        new.sort_by_key(|c| std::cmp::Reverse(c.time));
        if let Some(n) = feed_notice(&row.key, &row.feed.name, &new) {
            phone.show(&n);
            shown += 1;
        }
    }
    shown
}

/// A run of the day's notification this long before its time counts as that day's (a job rounded to the second).
pub const DIGEST_EARLY_MS: i64 = 5 * 60_000;

/// "07:00" as (hour, minute); 7 am when it can't be read.
fn hour_minute(time: &str) -> (i8, i8) {
    time.split_once(':')
        .and_then(|(h, m)| Some((h.trim().parse::<i8>().ok()?, m.trim().parse::<i8>().ok()?)))
        .filter(|(h, m)| (0..24).contains(h) && (0..60).contains(m))
        .unwrap_or((7, 0))
}

/// `time` on the day `d`, in ms (a time a clock change skips: the next that exists).
fn time_on(d: jiff::civil::Date, zone: &jiff::tz::TimeZone, time: &str) -> Option<i64> {
    let (h, m) = hour_minute(time);
    d.at(h, m, 0, 0)
        .to_zoned(zone.clone())
        .map(|z| z.timestamp().as_millisecond())
        .ok()
}

/// The next `time` ("07:00", the phone's time zone) after `now` (ms) — later today, else tomorrow — in ms.
pub fn next_time(now: i64, zone: &jiff::tz::TimeZone, time: &str) -> i64 {
    let Ok(t) = jiff::Timestamp::from_millisecond(now) else {
        return now + 24 * 3_600_000;
    };
    let here = t.to_zoned(zone.clone());
    let today = time_on(here.date(), zone, time).filter(|ms| *ms > now);
    today
        .or_else(|| {
            here.date()
                .tomorrow()
                .ok()
                .and_then(|d| time_on(d, zone, time))
        })
        .unwrap_or(now + 24 * 3_600_000)
}

/// The last `time` at or before `now` (ms) — today's, else yesterday's — in ms.
pub fn slot_before(now: i64, zone: &jiff::tz::TimeZone, time: &str) -> i64 {
    let Ok(t) = jiff::Timestamp::from_millisecond(now) else {
        return now;
    };
    let here = t.to_zoned(zone.clone());
    let today = time_on(here.date(), zone, time).filter(|ms| *ms <= now);
    today
        .or_else(|| {
            here.date()
                .yesterday()
                .ok()
                .and_then(|d| time_on(d, zone, time))
        })
        .unwrap_or(now)
}

/// Seconds from `now` (ms) to the next `time` ("07:00", the phone's time zone) — later today, else tomorrow —
/// rounded up, at least a minute.
pub fn secs_until(now: i64, zone: &jiff::tz::TimeZone, time: &str) -> i64 {
    let ms = next_time(now, zone, time) - now;
    (ms / 1000 + i64::from(ms % 1000 > 0)).max(60)
}

/// The background job's name for the day's notification at `at` (ms): `digest.0` and `digest.1` take turns by the
/// day, so planning tomorrow's from inside today's never replaces (and so cancels) the job that is running.
pub fn digest_job(at: i64, zone: &jiff::tz::TimeZone) -> String {
    let day = jiff::Timestamp::from_millisecond(at)
        .ok()
        .map(|t| t.to_zoned(zone.clone()).date())
        .and_then(|d| d.to_zoned(jiff::tz::TimeZone::UTC).ok())
        .map_or(0, |z| z.timestamp().as_second().div_euclid(86_400));
    format!("{}.{}", crate::phone::jobs::DIGEST, day.rem_euclid(2))
}

/// Plans the day's notification at Settings › Notifications › Time (when Once a day is chosen): a quiet wake-up at
/// the time (Android's alarm, which Android lets come while the phone sleeps) and, in case that one is lost, a
/// background job for the same time. `running` is the job running now, if any (the day's notification planning
/// tomorrow's): it is never replaced or cancelled, so the rest of its run (clean-up, the backup) isn't cut short.
pub fn plan_digest(k: &Kept, phone: &dyn Phone, running: Option<&str>) {
    use crate::phone::jobs::DIGEST;
    let s = &k.settings;
    let zone = crate::phone::tz(phone);
    let both = [format!("{DIGEST}.0"), format!("{DIGEST}.1")];
    // the name used before the two took turns
    if running != Some(DIGEST) {
        phone.cancel_job(DIGEST);
    }
    if s.on("notify_new") && s.text("notify_when") == "daily" {
        let now = phone.now();
        let time = s.text("notify_time");
        let at = next_time(now, &zone, &time);
        let job = digest_job(at, &zone);
        if running != Some(job.as_str()) {
            phone.run_in(&job, secs_until(now, &zone, &time));
        }
        for other in both.iter().filter(|o| **o != job) {
            if running != Some(other.as_str()) {
                phone.cancel_job(other);
            }
        }
        phone.wake_at(DIGEST, Some(at));
    } else {
        for job in &both {
            if running != Some(job.as_str()) {
                phone.cancel_job(job);
            }
        }
        phone.wake_at(DIGEST, None);
    }
}

/// What a notification's button asks: Save one story, or mark stories as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Button {
    /// Save this story.
    Save(String),
    /// Mark these stories as read.
    Read(Vec<String>),
}

/// A notification's button, from its id (`save:<story>`, `read:<story>,<story>…`).
pub fn button(id: &str) -> Option<Button> {
    let (what, keys) = id.split_once(':')?;
    let keys: Vec<String> = keys
        .split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(String::from)
        .collect();
    match what {
        "save" => keys.into_iter().next().map(Button::Save),
        "read" if !keys.is_empty() => Some(Button::Read(keys)),
        _ => None,
    }
}

/// Does what a notification's button asks (away from the screen): true when something changed.
pub fn press(k: &Kept, phone: &dyn Phone, id: &str) -> bool {
    match button(id) {
        Some(Button::Save(key)) => {
            crate::act::set_saved(k, phone, &key, true);
            true
        }
        Some(Button::Read(keys)) => {
            crate::act::mark_read(k, phone, &keys, true);
            true
        }
        None => false,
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
    if matches!(
        check::may_fetch(&url, typed, unlocked_on),
        Allowed::PausedUnlocked
    ) {
        return Found::Nothing(crate::w("nw_find_paused"));
    }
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
    crate::pictures::trim(
        &crate::pictures::dir_of(k),
        crate::pictures::MAX_CACHE_BYTES,
    );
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
    fn notifications_have_buttons_and_once_a_day_waits() {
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
        k.settings.set("notify_when", serde_json::json!("daily"));
        k.settings.set("notify_time", serde_json::json!("18:30"));
        assert_eq!(check(&k, &p, &net, true, None).new, 2);
        // nothing yet: the two stories wait for the day's notification
        assert!(p.shown.borrow().iter().all(|n| n.channel != "news.new"));
        assert_eq!(k.cache().digest.len(), 2);
        plan_digest(&k, &p, None);
        // 1_797_375_600_000 is 9 am in Brisbane: 18:30 is 9.5 hours away
        let zone = crate::phone::tz(&p);
        let at = p.now() + (9 * 3600 + 1800) * 1000;
        let job = digest_job(at, &zone);
        assert!(p.jobs().contains(&format!("{job}@{}", 9 * 3600 + 1800)));
        assert!(p.jobs().contains(&format!("wake digest@{at}")));
        // one story read meanwhile is left out
        let first = k.cache().stories[0].key.clone();
        crate::act::mark_read(&k, &p, std::slice::from_ref(&first), true);
        assert_eq!(digest(&k, &p), 1);
        let n = p.shown.borrow().last().cloned().unwrap();
        assert_eq!(n.channel, "news.new");
        assert_eq!(n.actions.len(), 2);
        assert_eq!(
            button(&n.actions[0].0),
            Some(Button::Save(n.open[6..].to_string()))
        );
        assert!(k.cache().digest.is_empty());
        // its buttons: Save, then Mark as read
        assert!(press(&k, &p, &n.actions[0].0));
        assert!(k.all().is_saved(&n.open[6..]));
        assert!(press(&k, &p, &n.actions[1].0));
        assert!(k.all().read.is_read(&key, &n.open[6..]));
        assert!(!press(&k, &p, "open:x"));
        assert_eq!(digest(&k, &p), 0);
    }

    #[test]
    fn the_days_notification_plans_tomorrows_without_cancelling_itself() {
        let (_d, mut k, p) = Fake::kept();
        k.settings.set("notify_when", serde_json::json!("daily"));
        k.settings.set("notify_time", serde_json::json!("09:00"));
        let zone = crate::phone::tz(&p);
        // 9 am in Brisbane: today's job is running, tomorrow's is planned under the other name
        let today = digest_job(p.now(), &zone);
        let tomorrow = digest_job(p.now() + 24 * 3_600_000, &zone);
        assert_ne!(today, tomorrow);
        assert_eq!(
            digest_job(p.now() + 48 * 3_600_000, &zone),
            today,
            "the names take turns by the day"
        );
        plan_digest(&k, &p, Some(&today));
        let jobs = p.jobs();
        assert!(
            jobs.contains(&format!("{tomorrow}@{}", 24 * 3600)),
            "{jobs:?}"
        );
        assert!(
            jobs.iter().all(|j| !j.contains(&today)),
            "the running job is neither replaced nor cancelled: {jobs:?}"
        );
        assert!(jobs.contains(&format!("wake digest@{}", p.now() + 24 * 3_600_000)));
        // planned from the app (nothing running): the other day's job goes
        p.clear_jobs();
        plan_digest(&k, &p, None);
        assert!(p.jobs().contains(&format!("cancel {today}")));
        assert!(p.jobs().contains(&"cancel digest".to_string()));
        // Once a day turned off: both names go, and the wake-up
        k.settings.set("notify_when", serde_json::json!("posted"));
        p.clear_jobs();
        plan_digest(&k, &p, Some(&today));
        let jobs = p.jobs();
        assert!(jobs.contains(&format!("cancel {tomorrow}")));
        assert!(!jobs.contains(&format!("cancel {today}")));
        assert!(jobs.contains(&"wake digest@none".to_string()));
    }

    #[test]
    fn the_days_notification_comes_once_for_each_time() {
        let (_d, mut k, p) = Fake::kept();
        crate::act::me(&mut k, &p, None);
        k.settings.set("notify_when", serde_json::json!("daily"));
        k.settings.set("notify_time", serde_json::json!("09:00"));
        // the wake-up and the job both ask at 9 am: the second finds it done and keeps what waits for tomorrow
        assert_eq!(digest(&k, &p), 0);
        let ran = k.cache().digest_at;
        assert_eq!(ran, p.now());
        k.change_cache(|c| c.digest.push("later".into()));
        p.now.set(p.now.get() + 3 * 3_600_000);
        assert_eq!(digest(&k, &p), 0);
        assert_eq!(k.cache().digest, vec!["later".to_string()]);
        assert_eq!(k.cache().digest_at, ran);
        // a job a few seconds early for tomorrow's 9 am counts as tomorrow's
        p.now.set(ran + 24 * 3_600_000 - 2_000);
        digest(&k, &p);
        assert!(k.cache().digest.is_empty());
        // and the time moved later the same day runs again at the new time
        k.settings.set("notify_time", serde_json::json!("10:00"));
        p.now.set(ran + 25 * 3_600_000);
        k.change_cache(|c| c.digest.push("more".into()));
        digest(&k, &p);
        assert!(k.cache().digest.is_empty());
    }

    #[test]
    fn times_of_day_across_days() {
        let zone = jiff::tz::TimeZone::get("Australia/Brisbane").unwrap();
        let nine = 1_797_375_600_000;
        assert_eq!(slot_before(nine, &zone, "09:00"), nine);
        assert_eq!(slot_before(nine - 1, &zone, "09:00"), nine - 24 * 3_600_000);
        assert_eq!(next_time(nine, &zone, "09:00"), nine + 24 * 3_600_000);
        assert_eq!(next_time(nine - 1, &zone, "09:00"), nine);
        assert_eq!(secs_until(nine - 1500, &zone, "09:01"), 62);
    }

    #[test]
    fn buttons_and_times_read_safely() {
        assert_eq!(
            button("read:a1,b2"),
            Some(Button::Read(vec!["a1".into(), "b2".into()]))
        );
        assert_eq!(button("read:"), None);
        assert_eq!(button("save"), None);
        let z = jiff::tz::TimeZone::get("Australia/Brisbane").unwrap();
        // 9 am in Brisbane
        let nine = 1_797_375_600_000;
        assert_eq!(secs_until(nine, &z, "09:00"), 24 * 3600);
        assert_eq!(secs_until(nine, &z, "10:15"), 3600 + 900);
        assert_eq!(secs_until(nine, &z, "08:00"), 23 * 3600);
        // a broken time is 7 am
        assert_eq!(secs_until(nine, &z, "soon"), 22 * 3600);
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
