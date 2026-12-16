//! Checking feeds politely (design handover §8.1): conditional requests (`ETag`, `Last-Modified`), `Retry-After`
//! and 429 honoured, back-off on errors (1 h, 3 h, 6 h, then every 12 h), never one website more than once every
//! 15 minutes, a moved feed taking over its new address after three checks in a row, and the rule for plain http
//! (answer N1: allowed while "Feeds without a locked connection" is on). The fetching itself is the app's (through
//! Plenty Core's network piece); this decides what to ask and what an answer means.

use serde::{Deserialize, Serialize};

/// Never one website more than once in this long (ms).
pub const MIN_GAP_MS: i64 = 15 * 60_000;
/// How many permanent redirects to the same place, in a row, before the feed takes the new address.
pub const MOVED_AFTER: u32 = 3;
const HOUR: i64 = 3_600_000;

/// What's kept about checking one feed (on the phone only; it isn't synced).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// The last `ETag`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// The last `Last-Modified`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    /// When it was last checked (ms), answer or not.
    #[serde(default)]
    pub checked: i64,
    /// When it last answered well.
    #[serde(default)]
    pub ok_at: i64,
    /// Failures in a row.
    #[serde(default)]
    pub failures: u32,
    /// Not before this time (Retry-After, 429, back-off).
    #[serde(default)]
    pub not_before: i64,
    /// Where a permanent redirect points, and how many checks in a row it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moving_to: Option<String>,
    /// Checks in a row `moving_to` repeated.
    #[serde(default)]
    pub moving_count: u32,
    /// What's wrong now, shown in Feeds with problems.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<FeedProblem>,
}

/// A feed's problem, shown in Feeds with problems (handover §5.27) in plain words, never a code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FeedProblem {
    /// The website hasn't answered since `since`.
    Down {
        /// Since when (ms).
        since: i64,
    },
    /// The feed moved, and News uses the new address now.
    Moved {
        /// The new address.
        to: String,
    },
    /// The address is an ordinary page now.
    NotAFeed,
    /// It needs a login (or the login is wrong).
    Login,
    /// Plain http while "Feeds without a locked connection" is off.
    Paused,
}

impl FeedProblem {
    /// The first line.
    pub fn title(&self, time_words: &str) -> String {
        match self {
            FeedProblem::Down { .. } => format!("The website hasn't answered since {time_words}."),
            FeedProblem::Moved { .. } => "This feed has moved to a new address.".into(),
            FeedProblem::NotAFeed => {
                "This address isn't a feed any more. It's an ordinary web page now.".into()
            }
            FeedProblem::Login => "This feed needs a login, or its login has changed.".into(),
            FeedProblem::Paused => "Paused: this website doesn't lock its connection".into(),
        }
    }

    /// The second line.
    pub fn detail(&self) -> String {
        match self {
            FeedProblem::Down { .. } => {
                "It's usually back by itself. News keeps trying every hour.".into()
            }
            FeedProblem::Moved { to } => format!("News found it at {}.", short_address(to)),
            FeedProblem::NotAFeed => {
                "The website may have a new feed, or may have stopped posting.".into()
            }
            FeedProblem::Login => "Check the username and password in Change feed.".into(),
            FeedProblem::Paused => {
                "Turn on Feeds without a locked connection in Settings › Privacy and security › Going online to check it again."
                    .into()
            }
        }
    }
}

/// An address without its scheme or a trailing `/` (`f-droid.org/feed.xml`).
pub fn short_address(url: &str) -> String {
    let s = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    s.strip_prefix("www.")
        .unwrap_or(s)
        .trim_end_matches('/')
        .to_string()
}

/// Whether News may fetch an address, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allowed {
    /// Yes, over a locked connection.
    Locked,
    /// Yes, over plain http (answer N1: with the warning and the "not locked" mark).
    Unlocked,
    /// No: plain http while "Feeds without a locked connection" is off. The feed is paused.
    PausedUnlocked,
    /// No: the person's own network or the phone itself, not typed by hand.
    OwnNetwork,
    /// No: not a web address (a file, or anything else).
    NotWeb,
}

/// The http rule (handover §8.1 and answer N1). `typed`: the person typed this address in Add a feed by hand.
/// `unlocked_on`: Settings › Privacy and security › Going online › Feeds without a locked connection.
///
/// ```
/// use news::check::{may_fetch, Allowed};
/// assert_eq!(may_fetch("https://lwn.net/headlines/rss", false, true), Allowed::Locked);
/// assert_eq!(may_fetch("http://www.bom.gov.au/fwo/IDZ00056.warnings_qld.xml", false, true), Allowed::Unlocked);
/// assert_eq!(may_fetch("http://www.bom.gov.au/fwo/IDZ00056.warnings_qld.xml", false, false), Allowed::PausedUnlocked);
/// assert_eq!(may_fetch("http://192.168.1.5/rss", false, true), Allowed::OwnNetwork);
/// assert_eq!(may_fetch("http://192.168.1.5/rss", true, false), Allowed::Unlocked);
/// assert_eq!(may_fetch("file:///sdcard/feed.xml", true, true), Allowed::NotWeb);
/// ```
pub fn may_fetch(address: &str, typed: bool, unlocked_on: bool) -> Allowed {
    let Ok(u) = url::Url::parse(address.trim()) else {
        return Allowed::NotWeb;
    };
    let host = u.host_str().unwrap_or("");
    if host.is_empty() {
        return Allowed::NotWeb;
    }
    let own = plenty_links::details::is_own_network_host(host);
    match u.scheme() {
        "https" if own && !typed => Allowed::OwnNetwork,
        "https" => Allowed::Locked,
        "http" if own && !typed => Allowed::OwnNetwork,
        // the person's own server, typed by hand: allowed whatever the switch says
        "http" if own => Allowed::Unlocked,
        "http" if unlocked_on => Allowed::Unlocked,
        "http" => Allowed::PausedUnlocked,
        _ => Allowed::NotWeb,
    }
}

/// `feed:` and `rss:` links (and `feed://`) as the web address they stand for.
///
/// ```
/// use news::check::from_feed_scheme;
/// assert_eq!(from_feed_scheme("feed://lwn.net/headlines/rss"), "https://lwn.net/headlines/rss");
/// assert_eq!(from_feed_scheme("feed:https://lwn.net/rss"), "https://lwn.net/rss");
/// assert_eq!(from_feed_scheme("rss://e.com/x"), "https://e.com/x");
/// assert_eq!(from_feed_scheme("lwn.net"), "https://lwn.net");
/// ```
pub fn from_feed_scheme(s: &str) -> String {
    let s = s.trim();
    for p in ["feed:", "rss:"] {
        if let Some(rest) = s
            .get(..p.len())
            .filter(|h| h.eq_ignore_ascii_case(p))
            .and(s.get(p.len()..))
        {
            if let Some(r) = rest.strip_prefix("//") {
                return format!("https://{r}");
            }
            return rest.to_string();
        }
    }
    if !s.contains("://") && s.contains('.') && !s.contains(' ') {
        return format!("https://{s}");
    }
    s.to_string()
}

/// The headers for a conditional request.
pub fn request_headers(state: &State) -> Vec<(String, String)> {
    let mut h = Vec::new();
    if let Some(e) = &state.etag {
        h.push(("If-None-Match".to_string(), e.clone()));
    }
    if let Some(m) = &state.last_modified {
        h.push(("If-Modified-Since".to_string(), m.clone()));
    }
    h
}

/// How long to wait after `failures` failures in a row: 1 h, 3 h, 6 h, then 12 h.
pub fn back_off(failures: u32) -> i64 {
    match failures {
        0 => 0,
        1 => HOUR,
        2 => 3 * HOUR,
        3 => 6 * HOUR,
        _ => 12 * HOUR,
    }
}

/// Whether a feed is due: `every_ms` since its last check (0: only when asked), never before `not_before`, and never
/// one website more than once every 15 minutes (`site_checked`: the last check of any feed on the same website).
/// `asked`: the person pulled down or tapped Check now (which skips the interval, not the politeness).
pub fn due(state: &State, now: i64, every_ms: i64, site_checked: i64, asked: bool) -> bool {
    if now < state.not_before || now - site_checked.max(state.checked) < MIN_GAP_MS {
        return false;
    }
    if asked {
        return true;
    }
    every_ms > 0 && now - state.checked >= every_ms
}

/// What the network said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// A feed came back.
    Fresh {
        /// Its `ETag`.
        etag: Option<String>,
        /// Its `Last-Modified`.
        last_modified: Option<String>,
    },
    /// 304: nothing new.
    NotModified,
    /// Sent elsewhere; `permanent` for 301 and 308.
    Redirect {
        /// Where to.
        to: String,
        /// 301 or 308.
        permanent: bool,
    },
    /// A problem status, with `Retry-After` in seconds when given.
    Status(u16, Option<i64>),
    /// It came back but isn't a feed.
    NotAFeed,
    /// No answer at all.
    NoAnswer,
}

/// What the app should do after an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// Read the stories that came back.
    Read,
    /// Nothing new.
    Nothing,
    /// Follow the redirect now (the app checks the hop); `take_over`: save it as the feed's address.
    Follow {
        /// Where to.
        to: String,
        /// The redirect has repeated on three checks: the feed's address changes.
        take_over: bool,
    },
    /// Wait; the problem (if any) is kept on the state.
    Wait,
}

/// Updates `state` after an answer at `now`, and says what to do.
pub fn after(state: &mut State, answer: Answer, now: i64) -> Next {
    state.checked = now;
    match answer {
        Answer::Fresh {
            etag,
            last_modified,
        } => {
            state.etag = etag;
            state.last_modified = last_modified;
            ok(state, now);
            Next::Read
        }
        Answer::NotModified => {
            ok(state, now);
            Next::Nothing
        }
        Answer::Redirect { to, permanent } => {
            if !permanent {
                return Next::Follow {
                    to,
                    take_over: false,
                };
            }
            if state.moving_to.as_deref() == Some(to.as_str()) {
                state.moving_count += 1;
            } else {
                state.moving_to = Some(to.clone());
                state.moving_count = 1;
            }
            let take_over = state.moving_count >= MOVED_AFTER;
            if take_over {
                state.problem = Some(FeedProblem::Moved { to: to.clone() });
                state.moving_to = None;
                state.moving_count = 0;
                state.etag = None;
                state.last_modified = None;
            }
            Next::Follow { to, take_over }
        }
        Answer::Status(429, retry) | Answer::Status(503, retry @ Some(_)) => {
            state.not_before =
                now + retry.map_or(HOUR, |s| (s * 1000).clamp(MIN_GAP_MS, 24 * HOUR));
            Next::Wait
        }
        Answer::Status(401 | 403, _) => {
            failed(state, now);
            state.problem = Some(FeedProblem::Login);
            Next::Wait
        }
        Answer::NotAFeed => {
            failed(state, now);
            state.problem = Some(FeedProblem::NotAFeed);
            Next::Wait
        }
        Answer::Status(_, _) | Answer::NoAnswer => {
            failed(state, now);
            let since = match &state.problem {
                Some(FeedProblem::Down { since }) => *since,
                _ => {
                    if state.ok_at > 0 {
                        state.ok_at
                    } else {
                        now
                    }
                }
            };
            state.problem = Some(FeedProblem::Down { since });
            Next::Wait
        }
    }
}

fn ok(state: &mut State, now: i64) {
    state.ok_at = now;
    state.failures = 0;
    state.not_before = 0;
    if !matches!(state.problem, Some(FeedProblem::Moved { .. })) {
        state.problem = None;
    }
}

fn failed(state: &mut State, now: i64) {
    state.failures = state.failures.saturating_add(1);
    state.not_before = now + back_off(state.failures);
}

/// "It has been down since this morning" and the like, for the Feeds card.
pub fn down_words(problems: usize) -> String {
    match problems {
        0 => String::new(),
        1 => "1 feed couldn't be reached".into(),
        n => format!("{n} feeds couldn't be reached"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_797_205_200_000;

    #[test]
    fn conditional_headers() {
        let s = State {
            etag: Some("\"abc\"".into()),
            last_modified: Some("Mon, 14 Dec 2026 09:00:00 GMT".into()),
            ..State::default()
        };
        assert_eq!(
            request_headers(&s),
            vec![
                ("If-None-Match".into(), "\"abc\"".into()),
                (
                    "If-Modified-Since".into(),
                    "Mon, 14 Dec 2026 09:00:00 GMT".into()
                )
            ]
        );
        assert!(request_headers(&State::default()).is_empty());
    }

    #[test]
    fn fresh_keeps_validators_and_304_is_nothing_new() {
        let mut s = State::default();
        let n = after(
            &mut s,
            Answer::Fresh {
                etag: Some("e1".into()),
                last_modified: None,
            },
            NOW,
        );
        assert_eq!(n, Next::Read);
        assert_eq!(s.etag.as_deref(), Some("e1"));
        assert_eq!(
            after(&mut s, Answer::NotModified, NOW + HOUR),
            Next::Nothing
        );
        assert_eq!(s.etag.as_deref(), Some("e1"));
        assert_eq!(s.ok_at, NOW + HOUR);
    }

    #[test]
    fn back_off_timing() {
        let mut s = State::default();
        let waits: Vec<i64> = (0..6)
            .map(|i| {
                let t = NOW + i * 100 * HOUR;
                after(&mut s, Answer::NoAnswer, t);
                s.not_before - t
            })
            .collect();
        assert_eq!(
            waits,
            vec![HOUR, 3 * HOUR, 6 * HOUR, 12 * HOUR, 12 * HOUR, 12 * HOUR]
        );
        // down since the first failure
        assert_eq!(s.problem, Some(FeedProblem::Down { since: NOW }));
        after(&mut s, Answer::NotModified, NOW + 1000 * HOUR);
        assert_eq!((s.failures, s.not_before, s.problem.clone()), (0, 0, None));
    }

    #[test]
    fn retry_after_and_429() {
        let mut s = State::default();
        after(&mut s, Answer::Status(429, Some(7200)), NOW);
        assert_eq!(s.not_before, NOW + 2 * HOUR);
        after(&mut s, Answer::Status(429, None), NOW);
        assert_eq!(s.not_before, NOW + HOUR);
        // a Retry-After of a few seconds still waits 15 minutes
        after(&mut s, Answer::Status(503, Some(5)), NOW);
        assert_eq!(s.not_before, NOW + MIN_GAP_MS);
        assert_eq!(s.failures, 0);
    }

    #[test]
    fn never_one_website_more_than_once_every_15_minutes() {
        let s = State {
            checked: NOW - 2 * HOUR,
            ..State::default()
        };
        assert!(due(&s, NOW, HOUR, 0, false));
        assert!(!due(&s, NOW, HOUR, NOW - 10 * 60_000, false));
        assert!(due(&s, NOW, HOUR, NOW - 16 * 60_000, false));
        // Only when I open News: never by itself
        assert!(!due(&s, NOW, 0, 0, false));
        // asked: yes, unless it's waiting or the website was checked in the last 15 minutes
        assert!(due(&s, NOW, 0, 0, true));
        assert!(!due(&s, NOW, 0, NOW - 60_000, true));
        let waiting = State {
            not_before: NOW + 1,
            ..s
        };
        assert!(!due(&waiting, NOW, HOUR, 0, true));
    }

    #[test]
    fn moved_after_three_checks() {
        let mut s = State::default();
        let to = "https://feed.itsfoss.com/".to_string();
        for i in 1..=2 {
            let n = after(
                &mut s,
                Answer::Redirect {
                    to: to.clone(),
                    permanent: true,
                },
                NOW + i,
            );
            assert_eq!(
                n,
                Next::Follow {
                    to: to.clone(),
                    take_over: false
                }
            );
        }
        // a temporary one in between doesn't count, or reset
        after(
            &mut s,
            Answer::Redirect {
                to: "https://x/".into(),
                permanent: false,
            },
            NOW,
        );
        let n = after(
            &mut s,
            Answer::Redirect {
                to: to.clone(),
                permanent: true,
            },
            NOW + 3,
        );
        assert_eq!(
            n,
            Next::Follow {
                to: to.clone(),
                take_over: true
            }
        );
        assert_eq!(s.problem, Some(FeedProblem::Moved { to: to.clone() }));
        assert_eq!(
            s.problem.as_ref().unwrap().detail(),
            "News found it at feed.itsfoss.com."
        );
        // a different place starts again
        let mut s = State::default();
        after(
            &mut s,
            Answer::Redirect {
                to: "https://a/".into(),
                permanent: true,
            },
            NOW,
        );
        after(
            &mut s,
            Answer::Redirect {
                to: "https://b/".into(),
                permanent: true,
            },
            NOW,
        );
        assert_eq!(s.moving_count, 1);
    }

    #[test]
    fn login_and_not_a_feed() {
        let mut s = State::default();
        after(&mut s, Answer::Status(401, None), NOW);
        assert_eq!(s.problem, Some(FeedProblem::Login));
        after(&mut s, Answer::NotAFeed, NOW);
        assert_eq!(s.problem, Some(FeedProblem::NotAFeed));
        assert!(!FeedProblem::NotAFeed.title("").contains("404"));
    }

    #[test]
    fn the_http_rule() {
        assert_eq!(
            may_fetch("http://nas.local/rss", true, false),
            Allowed::Unlocked
        );
        assert_eq!(
            may_fetch("https://nas.local/rss", false, true),
            Allowed::OwnNetwork
        );
        assert_eq!(
            may_fetch("http://localhost/rss", false, true),
            Allowed::OwnNetwork
        );
        assert_eq!(may_fetch("ftp://e.com/rss", true, true), Allowed::NotWeb);
        assert_eq!(may_fetch("not an address", true, true), Allowed::NotWeb);
    }
}
