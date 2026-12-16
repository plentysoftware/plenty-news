//! Plenty News' engine: everything the app knows and works out, without screens or a phone, so it's all tested on a
//! computer. Times are ms since 1970 (UTC); dates in words use the phone's time zone, handed in. News is its own
//! reader: it fetches straight from each website and never asks a feed or search service (design handover §1).
//!
//! - [`xml`]: a forgiving XML tree on `quick-xml`; [`dates`]: the dates feeds write.
//! - [`feed`]: RSS, Atom and JSON Feed (§8.1); [`find`]: a website's feeds, YouTube channels.
//! - [`check`]: checking politely, back-off, moved feeds, the plain-http rule (answer N1).
//! - [`story`]: story keys, link cleaning, reading time, hidden and watch words (§8.2).
//! - [`read`]: read state, Mark all as read with Undo, places in stories.
//! - [`lists`]: what Today and a feed's screen show; [`cleanup`]: Clean-up (§8.3).
//! - [`opml`], [`share`] (`PLENTYNEWS1:`), [`bundles`], [`model`] (the records), [`settings`].

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod bundles;
pub mod check;
pub mod cleanup;
pub mod dates;
pub mod feed;
pub mod find;
pub mod lists;
pub mod model;
pub mod opml;
pub mod read;
pub mod settings;
pub mod share;
pub mod story;
pub mod xml;

/// The collection every Plenty News record lives in.
pub const COLLECTION: &str = "news";
/// The app key Plenty Connect sees.
pub const APP_KEY: &str = "news";
/// The app ID on Android.
pub const APP_ID: &str = "org.plentysoftware.news";
