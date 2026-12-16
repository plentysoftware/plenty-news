//! Every setting (design handover §7): its key (under `news.`), its starting value, and whether it stays on this
//! phone. Settings travel through Plenty Core's settings copy, minus the phone-only keys.

use serde_json::{json, Value};

/// One setting.
#[derive(Debug, Clone, PartialEq)]
pub struct Setting {
    /// Its key, without `news.`.
    pub key: &'static str,
    /// Its starting value.
    pub default: Value,
    /// It stays on this phone (never sent).
    pub phone_only: bool,
}

fn s(key: &'static str, default: Value) -> Setting {
    Setting {
        key,
        default,
        phone_only: false,
    }
}

/// Every setting, in the order the pages show them.
pub fn all() -> Vec<Setting> {
    vec![
        // Feeds and updates
        s("check_every", json!("1h")),
        Setting {
            key: "wifi_only",
            default: json!(false),
            phone_only: true,
        },
        Setting {
            key: "charging_only",
            default: json!(false),
            phone_only: true,
        },
        s("full_story", json!("chosen")),
        s("pictures", json!("always")),
        s("read_on_scroll", json!(false)),
        s("one_per_link", json!(true)),
        s("hidden_words", json!([])),
        // Reading
        s("text_size", json!(110)),
        s("font", json!("serif")),
        s("line_spacing", json!("normal")),
        s("open_in", json!("reader")),
        s("keep_on", json!(false)),
        s("swipe_right", json!("read")),
        s("swipe_left", json!("save")),
        s("double_tap", json!("like")),
        s("swipe_next", json!(true)),
        // Clean-up
        s("keep_read_days", json!(30)),
        s("keep_unread_days", json!(90)),
        s("keep_history", json!("same")),
        // Notifications
        s("notify_new", json!(true)),
        s("notify_when", json!("posted")),
        s("notify_time", json!("07:00")),
        s("watch_words", json!([])),
        s("notify_reading", json!(true)),
        // Plenty Connect: what this app sends
        s("send_feeds", json!(true)),
        s("send_read", json!(true)),
        s("send_saved", json!(true)),
        s("send_today", json!(true)),
        s("send_settings", json!(true)),
        // Privacy and security › Going online
        s("online_full_story", json!(true)),
        s("online_pictures", json!(true)),
        s("online_unlocked", json!(true)),
    ]
}

/// A setting's starting value.
pub fn default_of(key: &str) -> Value {
    all()
        .into_iter()
        .find(|s| s.key == key)
        .map(|s| s.default)
        .unwrap_or(Value::Null)
}

/// Whether a key stays on this phone.
pub fn phone_only(key: &str) -> bool {
    all().iter().any(|s| s.key == key && s.phone_only)
}

/// Check for new stories: the choices, their words, and minutes (0: only when News opens).
pub const CHECK_EVERY: [(&str, &str, i64); 7] = [
    ("15m", "Every 15 min", 15),
    ("30m", "Every 30 min", 30),
    ("1h", "Every hour", 60),
    ("3h", "Every 3 hours", 180),
    ("6h", "Every 6 hours", 360),
    ("12h", "Every 12 hours", 720),
    ("open", "Only when I open News", 0),
];

/// Minutes between checks for a stored choice (an hour when it isn't known).
pub fn check_minutes(choice: &str) -> i64 {
    CHECK_EVERY
        .iter()
        .find(|(k, _, _)| *k == choice)
        .map_or(60, |(_, _, m)| *m)
}

/// Keep read stories: days, or None for Always.
pub fn keep_days(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().filter(|d| *d > 0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_handover() {
        assert_eq!(default_of("check_every"), json!("1h"));
        assert_eq!(default_of("text_size"), json!(110));
        assert_eq!(default_of("swipe_left"), json!("save"));
        assert_eq!(default_of("keep_unread_days"), json!(90));
        assert_eq!(default_of("online_unlocked"), json!(true));
        assert_eq!(default_of("nope"), Value::Null);
        assert!(phone_only("wifi_only") && phone_only("charging_only"));
        assert!(!phone_only("hidden_words"));
        let keys: Vec<&str> = all().iter().map(|s| s.key).collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), keys.len(), "no key twice");
    }

    #[test]
    fn check_every() {
        assert_eq!(check_minutes("15m"), 15);
        assert_eq!(check_minutes("open"), 0);
        assert_eq!(check_minutes("weird"), 60);
        assert_eq!(keep_days(&json!(30)), Some(30));
        assert_eq!(keep_days(&json!("always")), None);
    }
}
