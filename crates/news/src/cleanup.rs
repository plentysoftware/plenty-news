//! Clean-up (design handover §8.3): once a day, read stories older than Keep read stories and unread ones older than
//! Keep unread stories go from this phone. Liked and saved stories never go. History follows Keep history. This only
//! tidies the phone's cache: read marks keep syncing, so a story that has gone isn't fetched again as unread.

const DAY: i64 = 86_400_000;

/// Whether a cached story goes. `keep_read` and `keep_unread`: days, or None for Always. `kept`: liked or saved.
pub fn goes(
    time: i64,
    read: bool,
    kept: bool,
    now: i64,
    keep_read: Option<i64>,
    keep_unread: Option<i64>,
) -> bool {
    if kept {
        return false;
    }
    let keep = if read { keep_read } else { keep_unread };
    keep.is_some_and(|days| now - time > days * DAY)
}

/// How many days of History are kept: `same` follows Keep read stories; a number of days; None for Always.
pub fn history_days(keep_history: &serde_json::Value, keep_read: Option<i64>) -> Option<i64> {
    match keep_history {
        serde_json::Value::String(s) if s == "same" => keep_read,
        serde_json::Value::Number(n) => n.as_i64().filter(|d| *d > 0),
        _ => None,
    }
}

/// Whether a day of History (its start, ms) goes.
pub fn history_goes(day_start: i64, now: i64, days: Option<i64>) -> bool {
    days.is_some_and(|d| now - day_start > d * DAY)
}

/// Whether Clean-up is due (once a day).
pub fn due(last: i64, now: i64) -> bool {
    now - last >= DAY
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: i64 = 1_797_205_200_000;

    #[test]
    fn clean_up_dates() {
        assert!(!goes(NOW - 30 * DAY, true, false, NOW, Some(30), Some(90)));
        assert!(goes(
            NOW - 30 * DAY - 1,
            true,
            false,
            NOW,
            Some(30),
            Some(90)
        ));
        assert!(!goes(NOW - 60 * DAY, false, false, NOW, Some(30), Some(90)));
        assert!(goes(NOW - 91 * DAY, false, false, NOW, Some(30), Some(90)));
        // liked and saved never go; Always keeps
        assert!(!goes(NOW - 9999 * DAY, true, true, NOW, Some(7), Some(30)));
        assert!(!goes(NOW - 9999 * DAY, true, false, NOW, None, None));
    }

    #[test]
    fn history() {
        assert_eq!(history_days(&json!("same"), Some(30)), Some(30));
        assert_eq!(history_days(&json!(7), Some(30)), Some(7));
        assert_eq!(history_days(&json!("always"), Some(30)), None);
        assert!(history_goes(NOW - 8 * DAY, NOW, Some(7)));
        assert!(!history_goes(NOW - 8 * DAY, NOW, None));
        assert!(due(NOW - DAY, NOW) && !due(NOW - 1000, NOW));
    }
}
