//! Plenty News' Settings (design handover §7): the main page's own section, **News** (Feeds and updates with Hidden
//! words, Reading, Today, Clean-up), Notifications, Your data's own rows, Going online and the widgets, built from
//! Plenty Core's rows in the family order. Every other page is Plenty Core's.

use news::model::Today;
use plenty_ui::settings::make::{action, choice, note, opens, page, section, toggle};
use plenty_ui::settings::{ids, App, Page, Row, Section, Value};

use crate::keep::Settings;
use crate::{fill, w};

/// The day's notification time (Notifications › Time), in minutes after midnight (7 am when unreadable).
pub fn notify_minutes(s: &Settings) -> u32 {
    s.text("notify_time")
        .split_once(':')
        .and_then(|(h, m)| Some((h.trim().parse::<u32>().ok()?, m.trim().parse::<u32>().ok()?)))
        .filter(|(h, m)| *h < 24 && *m < 60)
        .map_or(7 * 60, |(h, m)| h * 60 + m)
}

/// Keeps the day's notification time ("07:30").
pub fn set_notify_minutes(s: &mut Settings, minutes: u32) {
    let m = minutes % (24 * 60);
    s.set(
        "notify_time",
        serde_json::json!(format!("{:02}:{:02}", m / 60, m % 60)),
    );
}

/// Feeds and updates.
pub const FEEDS: &str = "nw_feeds_updates";
/// Hidden words.
pub const HIDDEN: &str = "nw_hidden_words";
/// Reading.
pub const READING: &str = "nw_reading";
/// Today.
pub const TODAY: &str = "nw_today_page";
/// Clean-up.
pub const CLEANUP: &str = "nw_cleanup";
/// Watch words (under Notifications).
pub const WATCH: &str = "nw_watch_words";

/// The app, as Plenty Core's Settings sees it.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("nw_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![section(
            Some(&w("app_home_name")),
            vec![
                opens(&w("nw_set_feeds"), "rss", FEEDS),
                opens(&w("nw_set_reading"), "book", READING),
                opens(&w("nw_set_today"), "home", TODAY),
                opens(&w("nw_set_cleanup"), "tidy", CLEANUP),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-news#help".into()),
        version: crate::VERSION.into(),
        home_assistant: false,
        widgets: widgets(),
        bottom_bar: true,
        export: Default::default(),
    }
}

/// The crates and projects About thanks (handover §7.15).
pub fn credits() -> Vec<String> {
    [
        "Plenty Core (GPL-3.0)",
        "Slint (GPL-3.0)",
        "quick-xml (MIT)",
        "url (MIT or Apache-2.0)",
        "scraper and html5ever (ISC, MIT or Apache-2.0)",
        "libreadability (MIT), a port of readeck's readability and Mozilla's Readability",
        "ammonia (MIT or Apache-2.0)",
        "serde, serde_json, sha2, base64 and jiff (MIT, Apache-2.0 or Unlicense)",
        "rusqlite and SQLite (MIT, public domain)",
        "Source Serif 4 (SIL OFL 1.1), when bundled",
        "Ideas from Feeder and Read You (GPL-3.0)",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// Make it yours' widget rows (handover 7.13).
pub fn widgets() -> Vec<Row> {
    vec![
        action(
            &w("nw_widget_today_add"),
            None,
            "add_widget_today",
            None,
            false,
        ),
        action(
            &w("nw_widget_unread_add"),
            None,
            "add_widget_unread",
            None,
            false,
        ),
        note(&w("nw_shortcuts_line")),
    ]
}

fn t(s: &Settings, title: &str, key: &'static str, info: Option<&str>) -> Row {
    toggle(&w(title), None, key, s.on(key), info.map(w).as_deref())
}

fn c(s: &Settings, title: &str, key: &'static str, options: &[(&str, &str)]) -> Row {
    choice(
        &w(title),
        None,
        key,
        options
            .iter()
            .map(|(v, words)| (Value::Text((*v).into()), w(words)))
            .collect(),
        Value::Text(s.text(key)),
    )
}

/// A choice of numbers (`-1` stands for Always).
fn n(s: &Settings, title: &str, key: &'static str, options: &[(i64, &str)]) -> Row {
    let now = s.get(key);
    let chosen = now.as_i64().unwrap_or(-1);
    choice(
        &w(title),
        None,
        key,
        options
            .iter()
            .map(|(v, words)| (Value::Int(*v), w(words)))
            .collect(),
        Value::Int(chosen),
    )
}

/// What the own pages need besides the settings.
pub struct Extra<'a> {
    /// How Today looks.
    pub today: &'a Today,
    /// Folders by id and name (the chips).
    pub folders: &'a [(String, String)],
    /// Feeds and folders by key and name (a word's scope).
    pub scopes: &'a [(String, String)],
    /// "212 MB".
    pub space: String,
    /// Feeds that tell of new stories.
    pub notifying: usize,
    /// Hidden stories today.
    pub hidden_today: usize,
    /// Times on a 24-hour clock (Format).
    pub h24: bool,
}

fn word_rows(s: &Settings, key: &str, x: &Extra<'_>, remove_id: &'static str) -> Vec<Row> {
    s.words(key)
        .iter()
        .map(|wd| {
            let where_ = match &wd.scope {
                None => w("nw_everywhere"),
                Some(sc) => fill(
                    "nw_only_in",
                    &[&x.scopes
                        .iter()
                        .find(|(k, _)| k == sc)
                        .map(|(_, n)| n.clone())
                        .unwrap_or_else(|| sc.clone())],
                ),
            };
            action(
                &wd.word,
                Some(&where_),
                remove_id,
                Some(&w("nw_remove")),
                false,
            )
        })
        .collect()
}

/// News' own pages (and Notifications), or None for Plenty Core's.
pub fn own_page(id: &str, s: &Settings, x: &Extra<'_>) -> Option<Page> {
    Some(match id {
        FEEDS => page(
            FEEDS,
            &w("nw_set_feeds"),
            &w("nw_feeds_line"),
            vec![
                section(
                    Some(&w("nw_g_checking")),
                    vec![
                        c(
                            s,
                            "nw_check_every",
                            "check_every",
                            &news::settings::CHECK_EVERY
                                .iter()
                                .map(|(k, words, _)| (*k, *words))
                                .collect::<Vec<_>>(),
                        ),
                        t(s, "nw_wifi_only", "wifi_only", None),
                        t(s, "nw_charging_only", "charging_only", None),
                    ],
                ),
                section(
                    Some(&w("nw_g_fetching")),
                    vec![
                        c(
                            s,
                            "nw_full_story",
                            "full_story",
                            &[
                                ("always", "nw_always"),
                                ("chosen", "nw_feeds_i_choose"),
                                ("never", "nw_never"),
                            ],
                        ),
                        c(
                            s,
                            "nw_pictures",
                            "pictures",
                            &[
                                ("always", "nw_always"),
                                ("wifi", "nw_only_wifi"),
                                ("never", "nw_never"),
                            ],
                        ),
                    ],
                ),
                section(
                    Some(&w("nw_g_your_stories")),
                    vec![
                        t(s, "nw_read_on_scroll", "read_on_scroll", None),
                        t(s, "nw_one_per_link", "one_per_link", None),
                        opens(&w("nw_set_hidden"), "block", HIDDEN),
                    ],
                ),
            ],
        ),
        HIDDEN => {
            let mut rows = vec![action(
                &w("nw_add_word"),
                None,
                "nw_add_hidden",
                None,
                false,
            )];
            rows.extend(word_rows(s, "hidden_words", x, "nw_remove_hidden"));
            page(
                HIDDEN,
                &w("nw_set_hidden"),
                &w("nw_hidden_line"),
                vec![
                    section(None, rows),
                    section(
                        None,
                        vec![
                            action(
                                &w("nw_see_hidden"),
                                None,
                                "nw_see_hidden",
                                Some(&x.hidden_today.to_string()),
                                false,
                            ),
                            note(&w("nw_hidden_note")),
                        ],
                    ),
                ],
            )
        }
        WATCH => {
            let mut rows = vec![action(&w("nw_add_word"), None, "nw_add_watch", None, false)];
            rows.extend(word_rows(s, "watch_words", x, "nw_remove_watch"));
            page(
                WATCH,
                &w("nw_watch"),
                &w("nw_watch_line"),
                vec![section(None, rows)],
            )
        }
        READING => page(
            READING,
            &w("nw_set_reading"),
            &w("nw_reading_line"),
            vec![
                section(
                    None,
                    vec![
                        n(
                            s,
                            "nw_text_size",
                            "text_size",
                            &[
                                (80, "nw_pc_80"),
                                (90, "nw_pc_90"),
                                (100, "nw_pc_100"),
                                (110, "nw_pc_110"),
                                (125, "nw_pc_125"),
                                (150, "nw_pc_150"),
                                (200, "nw_pc_200"),
                            ],
                        ),
                        c(
                            s,
                            "nw_font",
                            "font",
                            &[("serif", "nw_serif"), ("sans", "nw_sans")],
                        ),
                        c(
                            s,
                            "nw_line_spacing",
                            "line_spacing",
                            &[
                                ("tight", "nw_tight"),
                                ("normal", "nw_normal"),
                                ("loose", "nw_loose"),
                            ],
                        ),
                        c(
                            s,
                            "nw_open_in",
                            "open_in",
                            &[("reader", "nw_reader_view"), ("website", "nw_website")],
                        ),
                        t(s, "nw_keep_on", "keep_on", None),
                        action(
                            &w("nw_voice"),
                            None,
                            "nw_voice",
                            Some(&w("nw_phone_voice")),
                            false,
                        ),
                    ],
                ),
                section(
                    Some(&w("nw_g_taps")),
                    vec![
                        c(s, "nw_swipe_right", "swipe_right", SWIPES),
                        c(s, "nw_swipe_left", "swipe_left", SWIPES),
                        c(
                            s,
                            "nw_double_tap",
                            "double_tap",
                            &[
                                ("like", "nw_like"),
                                ("save", "nw_save"),
                                ("nothing", "nw_nothing"),
                            ],
                        ),
                        t(s, "nw_swipe_next", "swipe_next", None),
                        note(&w("nw_no_swiping_note")),
                    ],
                ),
            ],
        ),
        TODAY => {
            let chips_words = if x.today.chips.is_empty() {
                w("nw_all")
            } else {
                x.folders
                    .iter()
                    .filter(|(id, _)| x.today.chips.contains(id))
                    .map(|(_, n)| n.clone())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            page(
                TODAY,
                &w("nw_set_today"),
                &w("nw_today_line"),
                vec![section(
                    None,
                    vec![
                        choice(
                            &w("nw_show_as"),
                            None,
                            "today.show_as",
                            vec![
                                (Value::Text("cards".into()), w("nw_cards")),
                                (Value::Text("compact".into()), w("nw_compact")),
                                (Value::Text("titles".into()), w("nw_titles")),
                            ],
                            Value::Text(x.today.show_as.clone()),
                        ),
                        toggle(
                            &w("nw_big_top"),
                            None,
                            "today.big_top",
                            x.today.big_top,
                            None,
                        ),
                        choice(
                            &w("nw_sort"),
                            None,
                            "today.sort",
                            vec![
                                (Value::Text("newest".into()), w("nw_newest")),
                                (Value::Text("oldest".into()), w("nw_oldest")),
                                (Value::Text("feed".into()), w("nw_by_feed")),
                            ],
                            Value::Text(x.today.sort.clone()),
                        ),
                        action(&w("nw_chips"), None, "nw_chips", Some(&chips_words), false),
                        toggle(
                            &w("nw_mark_all_button"),
                            None,
                            "today.mark_all_button",
                            x.today.mark_all_button,
                            Some(&w("nw_mark_all_button_line")),
                        ),
                    ],
                )],
            )
        }
        CLEANUP => page(
            CLEANUP,
            &w("nw_set_cleanup"),
            &w("nw_cleanup_line"),
            vec![
                section(
                    None,
                    vec![
                        n(
                            s,
                            "nw_keep_read",
                            "keep_read_days",
                            &[
                                (7, "nw_7_days"),
                                (14, "nw_14_days"),
                                (30, "nw_30_days"),
                                (90, "nw_90_days"),
                                (-1, "nw_always"),
                            ],
                        ),
                        n(
                            s,
                            "nw_keep_unread",
                            "keep_unread_days",
                            &[
                                (30, "nw_30_days"),
                                (90, "nw_90_days"),
                                (365, "nw_1_year"),
                                (-1, "nw_always"),
                            ],
                        ),
                        choice(
                            &w("nw_keep_history"),
                            None,
                            "keep_history",
                            vec![
                                (Value::Text("same".into()), w("nw_same_as_read")),
                                (Value::Int(7), w("nw_7_days")),
                                (Value::Int(90), w("nw_90_days")),
                                (Value::Int(-1), w("nw_always")),
                            ],
                            match s.get("keep_history") {
                                serde_json::Value::Number(v) => {
                                    Value::Int(v.as_i64().unwrap_or(-1))
                                }
                                serde_json::Value::Null => Value::Int(-1),
                                other => Value::Text(other.as_str().unwrap_or("same").to_string()),
                            },
                        ),
                        note(&w("nw_never_cleared")),
                    ],
                ),
                section(
                    Some(&w("nw_g_on_phone")),
                    vec![
                        action(&w("nw_space"), None, "nw_space", Some(&x.space), false),
                        action(
                            &w("nw_clear_pictures"),
                            Some(&w("nw_clear_pictures_line")),
                            "nw_clear_cache",
                            None,
                            false,
                        ),
                    ],
                ),
            ],
        ),
        ids::NOTIFICATIONS => page(
            ids::NOTIFICATIONS,
            &w("nw_notifications"),
            &w("nw_notifications_line"),
            vec![
                section(
                    None,
                    vec![
                        toggle(
                            &w("nw_notify_new"),
                            None,
                            "notify_new",
                            s.on("notify_new"),
                            Some(&fill("nw_notify_new_line", &[&x.notifying.to_string()])),
                        ),
                        c(
                            s,
                            "nw_notify_when",
                            "notify_when",
                            &[("posted", "nw_as_posted"), ("daily", "nw_once_a_day")],
                        ),
                    ]
                    .into_iter()
                    .chain((s.text("notify_when") == "daily").then(|| {
                        plenty_ui::settings::make::time(
                            &w("nw_notify_time"),
                            None,
                            "nw_notify_time",
                            notify_minutes(s),
                            x.h24,
                        )
                    }))
                    // the digest gathers what arrives from now on (nothing said so, and the first day's was empty)
                    .chain(
                        (s.text("notify_when") == "daily")
                            .then(|| plenty_ui::settings::make::note(&w("nw_digest_from_now"))),
                    )
                    .chain([
                        opens(&w("nw_watch"), "bell", WATCH),
                        toggle(
                            &w("nw_notify_reading"),
                            None,
                            "notify_reading",
                            s.on("notify_reading"),
                            Some(&w("nw_notify_reading_line")),
                        ),
                    ])
                    .collect(),
                ),
                section(
                    None,
                    vec![action(
                        &w("nw_android_notifications"),
                        None,
                        "android_notifications",
                        None,
                        false,
                    )],
                ),
            ],
        ),
        _ => return None,
    })
}

const SWIPES: &[(&str, &str)] = &[
    ("read", "nw_mark_read"),
    ("save", "nw_save"),
    ("like", "nw_like"),
    ("nothing", "nw_nothing"),
];

/// Your data's own section (handover §7.3): other apps and files, and what's stored.
pub fn your_data() -> Vec<Section> {
    vec![
        section(
            Some(&w("nw_g_other_apps")),
            vec![
                action(
                    &w("nw_in_opml"),
                    Some(&w("nw_in_opml_line")),
                    "nw_in_opml",
                    None,
                    false,
                ),
                action(&w("nw_out_opml"), None, "nw_out_opml", None, false),
            ],
        ),
        section(
            Some(&w("nw_g_on_phone")),
            vec![
                // What's stored is Plenty Core's own row on Your data (it would be there twice)
                action(&w("nw_reset"), None, "reset_settings", None, true),
            ],
        ),
    ]
}

/// Going online's rows (Privacy and security; family answer 27, answer N1).
pub fn online(s: &Settings, unlocked_feeds: usize) -> Vec<Row> {
    vec![
        action(
            &w("nw_online_feeds"),
            Some(&w("nw_online_feeds_line")),
            "nw_needed",
            Some(&w("nw_needed")),
            false,
        ),
        action(
            &w("nw_online_finding"),
            None,
            "nw_needed",
            Some(&w("nw_needed")),
            false,
        ),
        t(s, "nw_online_full", "online_full_story", None),
        t(s, "nw_online_pictures", "online_pictures", None),
        toggle(
            &w("nw_online_unlocked"),
            None,
            "online_unlocked",
            s.on("online_unlocked"),
            Some(&fill(
                "nw_online_unlocked_line",
                &[&unlocked_feeds.to_string()],
            )),
        ),
    ]
}

/// Sets one of News' own settings from a row; false when it isn't one.
pub fn set(s: &mut Settings, key: &str, v: &Value) -> bool {
    if !news::settings::all().iter().any(|k| k.key == key) {
        return false;
    }
    let json = match v {
        Value::Bool(b) => serde_json::Value::Bool(*b),
        // -1 stands for Always
        Value::Int(-1) => serde_json::Value::Null,
        Value::Int(i) => serde_json::Value::from(*i),
        Value::Text(t) => serde_json::Value::String(t.clone()),
    };
    s.set(key, json);
    true
}

/// Sets How Today looks from a row (`today.*`); false when it isn't one.
pub fn set_today(t: &mut Today, key: &str, v: &Value) -> bool {
    match (key, v) {
        ("today.show_as", Value::Text(x)) => t.show_as = x.clone(),
        ("today.sort", Value::Text(x)) => t.sort = x.clone(),
        ("today.big_top", Value::Bool(b)) => t.big_top = *b,
        ("today.mark_all_button", Value::Bool(b)) => t.mark_all_button = *b,
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_pages_build_and_keep() {
        let mut s = Settings::default();
        let today = Today::default();
        let x = Extra {
            today: &today,
            folders: &[],
            scopes: &[],
            space: "0 MB".into(),
            notifying: 0,
            hidden_today: 0,
            h24: false,
        };
        for id in [
            FEEDS,
            HIDDEN,
            WATCH,
            READING,
            TODAY,
            CLEANUP,
            ids::NOTIFICATIONS,
        ] {
            assert!(own_page(id, &s, &x).is_some(), "{id}");
        }
        assert!(own_page(ids::ABOUT, &s, &x).is_none());
        assert!(set(&mut s, "font", &Value::Text("sans".into())));
        assert_eq!(s.text("font"), "sans");
        assert!(set(&mut s, "keep_read_days", &Value::Int(-1)));
        assert_eq!(news::settings::keep_days(&s.get("keep_read_days")), None);
        assert!(
            !set(&mut s, "plenty_bold", &Value::Bool(true)),
            "Plenty Core's own"
        );
        let mut t = Today::default();
        assert!(set_today(&mut t, "today.big_top", &Value::Bool(false)));
        assert!(!t.big_top);
        assert_eq!(app().own.len(), 1);
        // Once a day brings its Time row, 7 am at first
        let has_time = |s: &Settings| {
            own_page(ids::NOTIFICATIONS, s, &x)
                .into_iter()
                .flat_map(|p| p.sections)
                .flat_map(|x| x.rows)
                .any(|r| {
                    matches!(
                        r,
                        Row::Action {
                            id: "nw_notify_time",
                            ..
                        }
                    )
                })
        };
        assert!(!has_time(&s));
        assert!(set(&mut s, "notify_when", &Value::Text("daily".into())));
        assert!(has_time(&s));
        assert_eq!(notify_minutes(&s), 7 * 60);
        set_notify_minutes(&mut s, 18 * 60 + 5);
        assert_eq!(s.text("notify_time"), "18:05");
        assert_eq!(notify_minutes(&s), 18 * 60 + 5);
        for key in [
            "nw_set_feeds",
            "nw_set_reading",
            "nw_set_today",
            "nw_set_cleanup",
            "nw_check_every",
        ] {
            assert!(crate::words::has(key), "{key}");
        }
    }
}
