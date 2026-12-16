# Plenty News: status

## Version

Not released. Building **0.1.0 (beta)** in Rust on Plenty Core, branch `rust`. App ID `org.plentysoftware.news`, VERSION_CODE 10 (APKs 101, 102, 103). A new app in the Plenty Apps family (its F-Droid repo: plenty-fdroid).

## Part A (laptop, 17 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the design handover 2.0.0 and the pictures (`docs/handovers/`, `docs/designs/`).
- **Pass 2 (done, Build green at 504e62a):** the engine `crates/news` (74 tests: 67 unit, 7 doc): RSS 0.9x/1.0/2.0, Atom (with XHTML content) and JSON Feed 1.0/1.1 on our own forgiving reader (`quick-xml`; a stray `&`, HTML entities, Latin-1 and cut-off feeds keep what's readable, with the problem in plain words; 10 MB at most); dates as feeds really write them; finding feeds (`<link rel="alternate">`, the usual places, YouTube channel pages); polite checks (`ETag`/`Last-Modified`, 304, `Retry-After` and 429, back-off 1 h/3 h/6 h/12 h, 15 minutes per website, a moved feed taking over after 3 checks, Feeds with problems' words); the plain-http rule (answer N1); story keys (pinned vectors), link cleaning, the same story in two feeds, hidden and watch words; read state (per feed per month, split at 20,000, Mark all as read and Undo, places in stories); Today's lists, chips, sorts and day labels; OPML both ways (Feedly, Inoreader, Nextcloud News); `PLENTYNEWS1:`; the bundles (`data/bundles.json`); clean-up; the records and the settings. Test feeds are made-up stories in the real feeds' shapes (no one's articles copied in).
- **Pass 3 (done, Core `news-core` a93f690, Check green):** `plenty_ui::things` (ThingLook: 13 colours, 48 icons `thing-<key>.svg`, words, the Slint `ThingLookPicker`), `plenty_sync::http::fetch_answer` (status, `ETag`, `Last-Modified`, `Retry-After`, permanent moves, 304 as an answer), `plenty_shell::background::{Needs, schedule_needing}` (Only on Wi-Fi, Only while charging), `plenty_links::pixels` (tracking pixels) and `ref_src` among the tracking keys, `news` in Core's collections and package list. The submodule here still points at `bookmarks-core` 8e59feb (the engine needs nothing newer); move it to `news-core` when the app starts.
- **Pass 5 (done, Plenty Connect PR #9 at f2230a5, draft, not for merging, Rust server and Test green):** on `news-connect` (Rust server): the `news` collection, app entry and feature; feeds follow their folder; `read`, `like`, `saved`, `history`, `today` always private; sealed logins kept as they came; nothing on the web page; Download with `news.json` and `news.opml`; `test/news.test.mjs` (4 tests), and the News icon for the web page's app rail.
- **Pass 4 (started):** `android/` (manifest: the share sheet, `feed:`/`rss:` links, OPML files, the Today and unread widgets; `proguard-rules.pro` keeping `org.plentysoftware.shell.**`, `org.plentysoftware.news.**`, with `-dontwarn androidx.activity.result.contract.ActivityResultContract`), the launcher icon, `gradle.properties` (0.1.0, VERSION_CODE 10), `release.yml` (Plenty Apps, plenty-fdroid). **Not yet:** `crates/logic`, `crates/app` and build.yml's app and APK steps.

## Next (pass 4, for the next helper)

1. Move the submodule to `news-core` (and merge Core main into `news-core` first if it moved).
2. `crates/logic` on Bookmarks' shape (`plenty-bookmarks/crates/logic`: `phone.rs` Phone and Net traits, `keep.rs` the store, `act.rs` changes with Undo and the bin, `sync.rs`, `devices.rs`, `pages.rs` the Settings pages, `jobs.rs`, `fake.rs` for tests): the store of feeds, folders and the story cache; a check round with `news::check` and Core's `fetch_answer` (plain http only to the feed's own host while `online_unlocked` is on); Mark all as read with Undo; unsubscribe and delete folder to the bin; OPML in and out; settings through the settings copy minus `wifi_only` and `charging_only`; sealed logins with `plenty-crypto` like Music's sign-ins; WorkManager with `schedule_needing`.
3. `crates/app` on Bookmarks' shape (`crates/app/src/{lib,screens,forms,settings,android}.rs`, `ui/<app>.slint`): every screen of the outline §4, in order, with Core's `ReaderView`, `ReaderPanel`, `ActionBar`, `QuickPanel`, `QrCode`, `ThingLookPicker`, `FirstOpen` (whole-colour logo); the bottom bar Today · Feeds · Saved · History; `try_borrow` in every handler; the store never called from a store callback.
4. build.yml: Bookmarks' app steps (the Slint download pinned by SHA-256, `cargo deny` for `crates/app`, the app's tests, Clippy for Android, the library for three processors, `./gradlew --no-daemon -p android assembleDebug`, the APK artifact).

## Decisions made for Declan

- 17 Dec: feeds are read by our own reader on `quick-xml` (RSS, Atom) and `serde_json` (JSON Feed), not `feed-rs`; OPML on `quick-xml`.
- 17 Dec: the full story uses `libreadability` through Core's `plenty_links::readable` (Bookmarks' trial).
- 17 Dec: plain-http feeds (answer N1): allowed while Privacy and security › Going online › Feeds without a locked connection is on (default on); off pauses them. The person's own server, typed in Add a feed by hand, is allowed whatever the switch says.
- 17 Dec: "never one website more than once every 15 minutes" holds for pull to refresh and Check now too.
- 17 Dec: story keys are 24 hex characters of SHA-256 (feed key + the GUID, else the cleaned link, else title and date); feed keys hash the address without `www.`, a trailing `/` or the scheme's case. Pinned in the tests.
- 17 Dec: `read` records are `<person>.read.<feed>.<yyyymm>`, then `…-2` and on for each further 20,000 keys; months in the phone's time zone.
- 17 Dec: `saved` records are always private on the server too (stories reach others only as `share` records, Saved › Shared with me).
- 17 Dec: the Queensland emergency alerts feed is left out of the Weather and warnings bundle until its address is found on the phone (handover §8.9).
- 17 Dec: the empty main branch got the licence and a one-line README first, so `main` is the default; work is on `rust`.
- 17 Dec: ThingLook's picker words ("Icon: News", "Colour: Green", ", chosen") are Core words (`plenty_core_thing_*`).

## Held (each with the suggestion being built)

- The reading font Source Serif 4 in `plenty-ui` (handover §12.1 #4): not bundled in this pass. Suggested and to build: Serif uses the phone's own serif in `ReaderView` until Core bundles Source Serif 4 (OFL 1.1, credited) in a later Core pass.
- Bundle feeds the design chat couldn't check (Guardian Australia, The Conversation, BoM, ACSC, Queensland alerts): tested on the phone in part B; any that fail come out of `data/bundles.json`, written here.

## Open questions

None new.
