# Plenty News: status

## Version

Not released. Building **0.1.0 (beta)** in Rust on Plenty Core, branch `rust`. App ID `org.plentysoftware.news`, VERSION_CODE 10 (APKs 101, 102, 103). A new app in the Plenty Apps family (its F-Droid repo: plenty-fdroid).
- **Plenty Software row (17 Dec):** Settings › Help's Plenty Software row opens plentysoftware.org (it only logged "not here yet"); `rust` 152d4ac, Build 49861729852 green. Core's `housekeeping-core` makes it work without the case (`Tapped::Open`); add `Tapped::Open(url) => phone.open_link(&url)` when this app takes that Core.

## Part A (laptop, 17 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the design handover 2.0.0 and the pictures (`docs/handovers/`, `docs/designs/`).
- **Pass 2 (done, Build green at 504e62a):** the engine `crates/news` (74 tests: 67 unit, 7 doc): RSS 0.9x/1.0/2.0, Atom (with XHTML content) and JSON Feed 1.0/1.1 on our own forgiving reader (`quick-xml`; a stray `&`, HTML entities, Latin-1 and cut-off feeds keep what's readable, with the problem in plain words; 10 MB at most); dates as feeds really write them; finding feeds (`<link rel="alternate">`, the usual places, YouTube channel pages); polite checks (`ETag`/`Last-Modified`, 304, `Retry-After` and 429, back-off 1 h/3 h/6 h/12 h, 15 minutes per website, a moved feed taking over after 3 checks, Feeds with problems' words); the plain-http rule (answer N1); story keys (pinned vectors), link cleaning, the same story in two feeds, hidden and watch words; read state (per feed per month, split at 20,000, Mark all as read and Undo, places in stories); Today's lists, chips, sorts and day labels; OPML both ways (Feedly, Inoreader, Nextcloud News); `PLENTYNEWS1:`; the bundles (`data/bundles.json`); clean-up; the records and the settings. Test feeds are made-up stories in the real feeds' shapes (no one's articles copied in).
- **Pass 3 (done, Core `news-core` a93f690, Check green):** `plenty_ui::things` (ThingLook: 13 colours, 48 icons `thing-<key>.svg`, words, the Slint `ThingLookPicker`), `plenty_sync::http::fetch_answer` (status, `ETag`, `Last-Modified`, `Retry-After`, permanent moves, 304 as an answer), `plenty_shell::background::{Needs, schedule_needing}` (Only on Wi-Fi, Only while charging), `plenty_links::pixels` (tracking pixels) and `ref_src` among the tracking keys, `news` in Core's collections and package list. The submodule here still points at `bookmarks-core` 8e59feb (the engine needs nothing newer); move it to `news-core` when the app starts.
- **Pass 5 (done, Plenty Connect PR #9 at f2230a5, draft, not for merging, Rust server and Test green):** on `news-connect` (Rust server): the `news` collection, app entry and feature; feeds follow their folder; `read`, `like`, `saved`, `history`, `today` always private; sealed logins kept as they came; nothing on the web page; Download with `news.json` and `news.opml`; `test/news.test.mjs` (4 tests), and the News icon for the web page's app rail.
- **Pass 4 (done, the app half of part A, 17 Dec; Build green at ec93d42, run 49840348539, three debug APKs; Core Check green on news-core f455435, run 49840339009):**
  - Plenty Core submodule on `news-core` f455435 (News' pieces, Bookmarks' ReaderView fix, and Core `main` 0.29.0 d353a3c merged in; version not bumped).
  - `crates/logic` (20 tests): the store and the story cache (`news-cache.json`, this phone only), changes with Undo and the bin (unsubscribe, a folder goes and comes back with its feeds), Mark all as read with Undo, Like, Save (the text kept as a file by hash), History and Clear history, hidden and watch words; polite checks through `Net` (Core's `fetch_answer` on the phone: ETag, 304, Retry-After, back-off, moved feeds, the plain-http rule, 15 minutes per website even when asked), finding feeds, the full story (`readable::copy`, pixels dropped), notifications for chosen feeds and watch words, clean-up; Plenty Connect's round following What this app sends, plus Core's settings copy; other-device sync; the Plenty News file, a backup a day keeping 7, OPML both ways, bundles and `PLENTYNEWS1:`; News' Settings pages; the widgets' rows.
  - `crates/app`: Today (chips with the unread count, day labels, the big top story, "· Read", "· also in", the round Mark all as read, the empty screen), Feeds (folders with ThingLook tiles opening to their feeds, Not in a folder, the problem card, three sorts, selecting with Move to folder / Check now / Hide from Today / Share / Change folder / Move earlier and later / Unsubscribe / Delete folder), Saved (Saved · Liked · Shared with me, full-text search offline), History (day labels, Clear history); a story in Core's `ReaderView` with the `ActionBar` (Like · Save · Text · Website · Share; Play in Music for a podcast), the Text panel (Core's `ReaderPanel`), ⋮ (Mark as unread, Read aloud with the screen off through Core's speech service, Copy link, Go to, Hide from Today), Couldn't get the full story; a feed's own screen; Add a feed (paste, scan, names searched in your own feeds and the bundles only), Several feeds, the preview with the http warning and Subscribe anyway, a bundle, YouTube channel or podcast, Add a feed by hand with a login, Shared into News, Share a feed (the `PLENTYNEWS1:` QR code), Feeds with problems, Hidden today; Change feed, New / Change folder with `ThingLookPicker`; first open; Settings in the family order with What this app sends, Your data, Backups, Recycle bin, Permissions, Other ways to sync; the Today and unread widgets, the shortcuts Add a feed and Saved, three notification channels; `feed:`/`rss:` links and OPML files opened with News.
  - build.yml: Bookmarks' app steps; Build makes three debug APKs.

- **Pass 6 (done, part A's gaps, 17 Dec; Build green at d687db0, run 49845764017, debug APKs):**
  - **Pictures** in stories and on Today's top story (Cards with pictures): `news_logic::pictures` (Going online › Pictures in stories, then the feed's own Pictures choice, else Settings › Pictures: Always · Only on Wi-Fi · Never; 15 MB a picture; tracking pixels never fetched; each hop checked as a feed's; cached in `pictures/` beside the store, kept under 200 MB oldest first, never sent) and the app's `pics` (decoded with Core's `plenty_ui::picture`, at most 1200 px, a 2 × 2 or smaller picture never shown, put in place without moving the page). The story's own picture comes first unless the story shows it already. Clean-up › Clear stored pictures now clears the pictures (it cleared the story cache before), and Space used counts them.
  - **Pull to refresh** on Today (from the top of the list; the strip says "Let go to check for new stories"): a check now that still never reaches one website more than once in 15 minutes.
  - **Swipes:** a row swiped right or left does Settings › Reading's Swipe right / Swipe left (Mark as read or unread again, Save, Like, Nothing), with the action's word showing under the finger; **sideways in a story** opens the next or previous story of the list it came from (Swipe sideways in a story for the next one). Accessibility › No swiping turns both off.
  - **Mark as read when I scroll past** (off by default): a story is marked when it leaves the top of Today's or a feed's list, dimmed where it is.
  - **Notifications:** Once a day at Notifications › Time (the shared `TimePicker`; 7 am at first): the chosen feeds' new stories wait in the cache and come as one notification a feed at that time (a `digest` job planned when News opens, when the setting changes, and again after it runs); watch words still tell straight away. **Save** and **Mark as read** on a one-story notification, **Mark all as read** on a grouped one (Core's notification buttons; the notification goes once pressed).
  - **Shared with me:** `share` records (`<person>.share.<to>.<story>`, shared `people:<to>=view`) from other people show under Saved › Shared with me with who shared them, open in the reader with their kept text; a story's ⋮ has Share with someone on Plenty Connect when the household has other people.
  - **"Same as Settings"** for a feed's Pictures (Change feed) is now honoured by pictures (Open stories in already was).
  - Play in Music: Plenty Music has no hand-off through the family door yet (its door answers only Plenty Connect's questions), so Play in Music keeps opening the audio with Android. Written below.
  - Plenty Core: `main` hasn't moved since 0.29.0 (d353a3c), already in `news-core` f455435; nothing to merge.

## Next (part B, on the Pixel; the main session releases)

1. Install the debug APK from the latest green Build (`gh run download`), check every screen against `docs/designs/` (read the screen as text first).
2. Check pass 6 on the phone (none of it has been seen on a screen yet):
   - pictures in a story and on the top story; Pictures › Only on Wi-Fi on mobile data, Never, a feed's own choice over Settings, Going online › Pictures in stories off; Clear stored pictures and Space used; no tracking pixel fetched (watch the network during a story with one);
   - pull to refresh at the top of Today (the strip, the message, a second pull within 15 minutes checks nothing), and that pulling down further down the list still just scrolls;
   - swipes on rows (each of Mark as read, Save, Like, Nothing, both ways; a hold still selects, a tap still opens), sideways in a story (next and previous, the ends' messages), Accessibility › No swiping;
   - Mark as read when I scroll past on Today and a feed's screen (rows dim when they leave the top; nothing marked when off);
   - the day's notification at a time two minutes ahead; Save, Mark as read and Mark all as read on notifications with News closed;
   - Shared with me with two phones in the household (Share with someone on Plenty Connect on one, the story on the other, opened offline).
3. The bundles' feeds on the phone (drop any that fail, write it here), read aloud with the screen off, two-phone sync, screenshots (made-up data), then release notes.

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

- 17 Dec: feed logins are sealed by the phone's Keystore and kept only on that phone (never in a record, a backup or an export, and not sent); another phone asks for the login once. The handover's "sealed so only your own devices can open it" waits for a Core piece that shares a key between your own devices; the login line on screen says it stays on this phone.
- 17 Dec: the story cache, how each feed was last checked and places in stories stay on the phone (`news-cache.json`, `news-app.json`); read marks, likes, saves, History and How Today looks sync as records.
- 17 Dec: the Text panel is Core's `ReaderPanel` (size, spacing, font; its theme chip follows the app), saving into Settings › Reading, so it applies to every story.
- 17 Dec: Unsubscribe and Delete folder say "… moved to the bin" with Undo; the first time, the message also says things you remove go to the bin (the bin explains itself once).
- 17 Dec: the feed tile is the feed's first letter in a colour from its key (the same on every device) until site icons are fetched.

- 17 Dec: pictures cache in `pictures/` beside the store (this phone only, never sent, not in backups), at most 200 MB (oldest go first at the daily clean-up), a picture at most 15 MB, shown at most 1200 px on its longest side. Clean-up › Clear stored pictures clears only pictures, as its words say (it used to clear the story cache).
- 17 Dec: pictures over plain http follow the same switch as feeds (Feeds without a locked connection).
- 17 Dec: the top story's picture shows with Show as › Cards with pictures and Big top story on; compact and titles-only lists have no pictures.
- 17 Dec: a row swipe toggles: Mark as read on a read story marks it unread again; Save and Like on one already saved or liked take it out. A short message says what happened (no Undo: swiping back undoes it).
- 17 Dec: swiping sideways in a story steps through the list it was opened from (Today, a feed, Saved), and stops reading aloud.
- 17 Dec: Mark as read when I scroll past works on Today and a feed's own screen; the list isn't redrawn under the finger (the row dims; "· Read" shows at the next refresh).
- 17 Dec: Once a day: one notification a feed at the time chosen (not one for all feeds), so each keeps its Mark all as read; stories read meanwhile are left out. Watch words still tell straight away.
- 17 Dec: Save on a notification saves without marking the story as read (the design shows them as two buttons).
- 17 Dec: a story is shared with one person at a time (⋮ › Share with someone on Plenty Connect, a list of the household's people), view only, as a `share` record with its text kept as a file; the person's Saved › Shared with me shows it with "Shared by [name]". Your own shares don't show under your Shared with me.
- 17 Dec: Play in Music keeps Android's hand-off (the audio link opened with Android) until Plenty Music's family door takes episodes; Music's door has no such method today (checked `plenty-music` `rust` and Core's `family`).

## Held (each with the suggestion being built)

- The reading font Source Serif 4 in `plenty-ui` (handover §12.1 #4): not bundled in this pass. Suggested and to build: Serif uses the phone's own serif in `ReaderView` until Core bundles Source Serif 4 (OFL 1.1, credited) in a later Core pass.
- Bundle feeds the design chat couldn't check (Guardian Australia, The Conversation, BoM, ACSC, Queensland alerts): tested on the phone in part B; any that fail come out of `data/bundles.json`, written here.

## Open questions

None new.
