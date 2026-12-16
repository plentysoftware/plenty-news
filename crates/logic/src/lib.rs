//! Plenty News' app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (the share sheet,
//! widgets, background checks, notifications) use.
//!
//! - [`phone`]: everything the logic asks of the phone and the network (the shell on Android, fakes in tests).
//! - [`keep`]: what's kept: the records in Plenty Core's store (collection `news`), the story cache and the checks
//!   (on this phone only), the settings and the app's own state.
//! - [`act`]: the changes people make, with Undo and the bin.
//! - [`fetch`]: checking feeds politely, finding feeds on a website, the full story; [`pictures`]: pictures in
//!   stories and their cache.
//! - [`sync`]: Plenty Connect's round and the settings copy; [`devices`]: Sync with another device.
//! - [`rekey`]: records made before joining Plenty Connect take the person's ids when the phone joins.
//! - [`data`]: Your data, Backups, OPML in and out.
//! - [`pages`]: News' own Settings pages; [`widgets`]: the Today and unread widgets and the notifications.
//! - [`words`]: every word a person sees.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod act;
pub mod data;
pub mod devices;
#[cfg(test)]
pub mod fake;
pub mod fetch;
pub mod keep;
pub mod pages;
pub mod phone;
pub mod pictures;
pub mod rekey;
pub mod sync;
pub mod widgets;
pub mod words;

/// The app colour (handover 15.1): slate, near Clock's.
pub const BAR: u32 = 0x2F4A5E;
/// The accent: amber, the unread dot and the feed symbol.
pub const ACCENT: u32 = 0xF0A93B;
/// The app's key (Plenty Connect, backups, the Keystore key).
pub const APP: &str = news::APP_KEY;
/// The app's ID.
pub const APP_ID: &str = news::APP_ID;
/// The version.
pub const VERSION: &str = "0.1.0";

/// A word: News' own, else Plenty Core's.
pub fn w(key: &str) -> String {
    if words::has(key) {
        words::w(key)
    } else {
        plenty_ui::words::word(key).to_string()
    }
}

/// A word with its blanks filled (`%1$s`…).
pub fn fill(key: &str, args: &[&str]) -> String {
    let mut s = w(key);
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("%{}$s", i + 1), a);
    }
    s
}
