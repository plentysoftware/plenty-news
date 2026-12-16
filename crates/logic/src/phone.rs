//! What Plenty News' logic asks of the phone and the network. On Android the app answers through Plenty Core's shell;
//! in tests a fake answers. Everything has a harmless default.

use std::net::IpAddr;
use std::path::PathBuf;

/// A notification (Plenty Core's `notify::Notice` on the phone).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    /// The app's own number for it: showing the same number again replaces it.
    pub id: i32,
    /// Its channel (`news.new`, `news.watch`, `news.reading`).
    pub channel: String,
    /// Its title.
    pub title: String,
    /// Its words.
    pub text: String,
    /// The place a tap opens (`story:<key>`, `today`).
    pub open: String,
    /// Up to three buttons, each (its id, its words): `save:<story>`, `read:<story>,<story>…` (see
    /// [`crate::fetch::button`]).
    pub actions: Vec<(String, String)>,
}

/// The notification channels: (id, words key).
pub const CHANNELS: [(&str, &str); 3] = [
    ("news.new", "nw_channel_new"),
    ("news.watch", "nw_channel_watch"),
    ("news.reading", "nw_channel_reading"),
];

/// The phone, as the logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name).
    fn zone(&self) -> String;
    /// A random number for new ids.
    fn seed(&self) -> u64;
    /// Where the app keeps its store and settings.
    fn data_dir(&self) -> Option<PathBuf>;
    /// Shows a notification.
    fn show(&self, _notice: &Notice) {}
    /// Takes a notification away.
    fn hide(&self, _id: i32) {}
    /// Runs a background job soon (`sync` a few seconds after a change).
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job once, in `secs` seconds (the day's notification at its time), replacing one already
    /// waiting.
    fn run_in(&self, _job: &str, _secs: i64) {}
    /// Stops a background job planned with [`Phone::run_in`] (one running now is stopped too: never ask for that).
    fn cancel_job(&self, _job: &str) {}
    /// A quiet wake-up at `at` (ms), handed back as the job `id` also with the app closed (Plenty Core's
    /// `alarm::plan_due`, Android's alarm, allowed while the phone sleeps); `None` takes it away. News has one.
    fn wake_at(&self, _id: &str, _at: Option<i64>) {}
    /// Runs a background job every `minutes` (0 stops it), only on Wi-Fi or while charging when asked.
    fn every(&self, _job: &str, _minutes: i64, _wifi: bool, _charging: bool) {}
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// Seals bytes with the phone's Keystore (feed logins).
    fn seal(&self, _plain: &[u8]) -> Option<Vec<u8>> {
        None
    }
    /// Opens bytes the Keystore sealed.
    fn open_sealed(&self, _sealed: &[u8]) -> Option<Vec<u8>> {
        None
    }
    /// A line in the phone's log: ids and counts only.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    jiff::tz::TimeZone::get(&phone.zone()).unwrap_or(jiff::tz::TimeZone::UTC)
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// Checking feeds.
    pub const CHECK: &str = "check";
    /// The daily backup and clean-up.
    pub const DAILY: &str = "daily";
    /// The day's notification of new stories (Settings › Notifications › When: Once a day).
    pub const DIGEST: &str = "digest";
}

/// One answer from the network: never followed, every hop checked by the logic.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reply {
    /// The status (200, 304, 301…).
    pub status: u16,
    /// `Location` for a redirect.
    pub location: Option<String>,
    /// The body (2xx only).
    pub body: Vec<u8>,
    /// `Content-Type`.
    pub content_type: String,
    /// `ETag`.
    pub etag: Option<String>,
    /// `Last-Modified`.
    pub last_modified: Option<String>,
    /// `Retry-After` in seconds.
    pub retry_after: Option<i64>,
}

/// The network (Plenty Core's `fetch_answer` and the system's look-up on the phone; a fake in tests).
pub trait Net: Send + Sync {
    /// Fetches one address, never following a redirect. `plain_host`: the one host plain http may reach. None: no
    /// answer at all (timed out, refused, cut off, not allowed).
    fn get(
        &self,
        url: &str,
        max_bytes: u64,
        plain_host: Option<&str>,
        headers: &[(&str, &str)],
    ) -> Option<Reply>;
    /// Looks a host up (None: the name doesn't exist).
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>>;
}
