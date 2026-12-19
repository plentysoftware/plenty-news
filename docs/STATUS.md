# Plenty News: status

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-news/releases/tag/v0.22.0 (pre-release, beta), from `main` ab48b6d, Release run 50441516761.
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50443733373 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy.yml 50446206769 green; plentysoftware.org/apps/news/ shows 0.22.0.
- **Old releases:** none deleted (0.1.0 is the only older one, kept as the fallback). Tags kept.

## 0.22.0 ready (18 Dec 2026, the alignment round): on Plenty Core 0.32.0, not released (the main session releases)
- **On Plenty Core 0.33.0 (19 Dec):** submodule at v0.33.0 (b75dbcd). Join through Core's one flow (links opened from outside too); Help and Send feedback pages; the privacy round; ChoiceDialog; the story beside the list on wide screens (its own ⋮). Household check added: **green at 4e3c5a5 (50375261792)**, Build 50375261810 green; Plenty Connect's page uses the family's own line (News' shorter one left Join Plenty Connect as a sliver at the page's foot at large text, where the check's tap missed it). Runs: **all green at d0bd86d** (Build 50430764402, Screens 50430764454, Household 50430764392). Ready to release; the push to `main` is Declan's call (the permission check refused it, 19 Dec).
- **Paused (18 Dec, heat):** 3cc93ac: Build 50246225244 green; Screens 50246225238 was queued. Next: watch it to the end.
- **Version** 0.22.0, VERSION_CODE 11 (APKs 111, 112, 113). Submodule at Core `origin/main` 43bf3ad (0.32.0's content;
  `rust` was on 0.31.1, `main` still fetches `screens.py` from Core's `screens-tool` branch until this release reaches
  it). Release note `.github/release-note.md` for Declan's users.
- **Core 0.32.0 moves:** `Tapped::Move` answered in `settings::moved` (Save to a folder, Share, Send to a device nearby
  with `lan::send` and its QR code, From a file, Scan another device's code with `lan::receive`, What's stored with
  feeds, folders, stories, saved and the cache); Your data's own What's stored row is gone (it would show twice); the
  round uses `Engine::ready_to_push` and `sync_restoring` with `StoreRestore`; `rekey.rs` gone (`plenty_store::rekey`,
  `device_part` too); `plenty-backup` added to the logic for `lan`; Slint from `tools/slint.sh`; licence
  GPL-3.0-only (already); Screens job 150 min. News keeps its own bin in its file.
- **Phone findings fixed** (click-through 1.2.0 §6): **Read aloud is on the reader's bar** (Like, Save, Text, Read
  aloud, Website, Share; a podcast's bar is as before); no feed found on a website asks with **Add a feed by hand**
  (a passing message before); an empty Today says the quickest start is a bundle; Settings search's box shows what the
  list is searched for after a page is opened and left (only set when they differ, so typing isn't disturbed).
- **Alignment findings** (part 3 §4): the digest's setting says it gathers what arrives from now on.
- **Left, and why:**
  - Join Plenty Connect's QR scan and "use the Plenty Connect on this phone": Core 0.33.0's Join flow, per the brief.
  - A Household check (part 3 §0.2): written with Core 0.33.0's join flow.
  - Stories showing in Today about 8 seconds after the first subscribe, with progress only as a message (finding 2),
    the bare Paste button and the bundles' preview (finding 4): the design's; for Declan's look on the phone.
  - Core's `ReaderPanel` in the design's form, Source Serif 4 bundled (Held below): Core items.
  - "Notifications" and "Pictures, Always" doing nothing in one walk: a dialog still in front in that walk; checked in
    this round's Screens.

### Feature parity (0.22.0)
News is new (no Kotlin app): parity is the design handover 2.0.0, the outline, the README and its F-Droid description,
and what was decided since.
- [x] Four tabs: Today (Unread, All, a chip per folder, by day, Mark all as read), Feeds, Saved (Saved, Liked, Shared with me), History
- [x] Its own reader (full story fetched once, text size, font, line spacing, keep the screen on), **Read aloud on the bar (0.22.0)**, swipe to the next story
- [x] Folders, Add a feed (address, website search, a bundle, QR code, OPML, YouTube and podcasts), **Add by hand offered when nothing's found (0.22.0)**
- [x] Hidden and watch words, notifications (as posted or a day's digest, **its words, 0.22.0**)
- [x] Bring in and take out (OPML, the News file)
- [x] Widgets, shortcuts
- [x] Plenty Connect (shared with me), Sync with your other phone
- [x] Your data: backups (with the bin); **Transfer between devices and What's stored (0.22.0)**
- [x] Make it yours, Privacy and security, Send feedback, About
- [ ] Source Serif 4 for the reader: a Core item (Held below; the phone's own serif meanwhile).

## Version
- **On Plenty Core 0.31.1 (17 Dec):** the `plenty-core` submodule is at the released `v0.31.1` (488bed2; a text box opens the keyboard only on a tap), not this app's own Core branch; 0.30.0's changes are in (Help's Plenty Software row answered with `Tapped::Open`, privacy and export at their defaults, Slint's private keyboard patch after the download); the Screens check uses the submodule's own `tools/screens.py` (it carries on after a form's Save) instead of the `screens-tool` branch's. Gradle gets 4 GB on GitHub on the command line (with `-p android` it never read the repo's `gradle.properties`, so packaging ran on the 512 MB default and sometimes ran out). The bin stays in the Plenty News file (its own format, so `binfile` doesn't fit). `rust` b2d7e35: Build 50003505228 green; Screens 50003505518 green (61 pictures on the phone; the normal screen once lost the Settings button on the emulator and passed when run again). `main` (0.1.0) still fetches screens.py from `screens-tool` until the next release.

**Released: 0.1.0 (beta), 17 December 2026**, built in Rust on Plenty Core 0.29.0 with News's pieces (`news-core` f455435, not yet in Core `main`). App ID `org.plentysoftware.news`, VERSION_CODE 10 (APKs 101 armeabi-v7a, 102 x86_64, 103 arm64-v8a). In the Plenty Apps family and its F-Droid repo (plenty-fdroid); on the website under Everything else. Syncs with another phone; **Syncs through Plenty Connect 0.34.0 or newer** (released 17 Dec with the `news` collection; PR #9 merged through Connect's PR #11). No older GitHub releases to delete (the first release).
- **Plenty Software row (17 Dec):** Settings › Help's Plenty Software row opens plentysoftware.org (it only logged "not here yet"); `rust` 152d4ac, Build 49861729852 green. Core's `housekeeping-core` makes it work without the case (`Tapped::Open`); add `Tapped::Open(url) => phone.open_link(&url)` when this app takes that Core.
- **Screens fix (17 Dec, second pass):** Settings › Today › Folders shown as chips is a tick list (dialog 16) with All and each folder; unticking the last folder, or ticking them all, is All again. `rust` 7b8c2ec, Build 49944114381 and Screens 49944114400 green; the picture shows All and Open source ticked.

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

## Part B (Pixel 9a, 17 Dec 2026; debug build of rust 6b57f3b, Build 49873408821)

**Checked on the phone (read as text first, screenshots of public stories only):**
- First open, Add a feed, all five bundles (every feed of every bundle subscribed and read; all 15 also answered from the laptop), Today, Feeds (folders, tiles, counts, selecting, Sort and More menus), Saved (Saved, Liked, Shared with me tabs), History, a story (Reader view, the picture in the story, Like, Save, Text panel, ⋮ menu, Copy link, Go to, Hide), sideways swipes to the next and previous story, New folder with the colour and icon picker, Add a feed by hand, a feed's Change feed, Unsubscribe with Undo and the bin's Bring it back.
- Settings: every page opened (Plenty Connect, Other ways to sync, Your data, Backups, Recycle bin, Feeds and updates, Reading, Today, Clean-up, Notifications, Permissions, Make it yours, Accessibility, Language and region, Format, Privacy and security, About). App lock: the setup screen opens, no PIN entered, Cancel. Going online: the plain-http switch off pauses the BoM feed and says so in Feeds with problems; back on, it checks again.
- Pictures in stories (on Wi-Fi), pull to refresh (49 new stories; a second pull within 15 minutes said "Nothing new"), row swipes (right Mark as read, left Save, with the message), holding a row selects, Mark as read when I scroll past (Unread fell as the list scrolled).
- Read aloud: it started (Core's speech service bound, "Reading aloud" with Stop) and stopped with Stop inside about 4 seconds.
- The day's notification: two feeds chosen (ABC Just In and Guardian Australia), Once a day at 5:29, fired on time with one notification a feed; **Save** on one and **Mark all as read** on the other worked from the shade with News closed (Saved went to 3).
- `feed:https://...` link opens the preview in News directly. Widgets (Today, Unread) and shortcuts (Add a feed, Saved) are registered; not put on the home screen.
- Bundles: **no feed failed.** All 15 addresses answer (the BoM warnings feed over plain http too). `bundles.json`'s checked date is now 2026-12-17. The Queensland emergency alerts feed's address could not be found (the usual getready.qld.gov.au, disaster.qld.gov.au, qfes.qld.gov.au and qld.gov.au places have no feed page or answer 404), so it stays out of Weather and warnings.

**Found and fixed (cb5f232, 3c88dfb, 5a3c103, 213551d, dff6f50; re-checked on the phone):**
1. **Story rows were all one fixed height, so a picture, a long headline or the top story's first lines were drawn over the row below** (seen worst on the top story's picture): the row has other children (the swipe and touch handlers), so it took no height from its own layout. It now takes `lay.min-height` as Core's `Row` does (dff6f50). Re-checked on the phone: the top story and every row sit apart.
2. **Text panel's bottom button had no word.** It says Close now.
3. **Two feeds on one website never both got read:** ABC Top Stories and ACSC Advisories stayed "Not checked yet" for ever because the first feed of the website always won the 15 minutes. The longest-waiting feed (never checked first) now goes first, so they take turns.
4. Typing a name in Add a feed didn't narrow your own feeds and the bundles (the typed text wasn't redrawn); it does now.
5. Words: "1 new stories" is "1 new story"; "About 0 posts a day" is "Fewer than one post a day", "About 1 post a day" is singular.
6. Finding an http feed while Feeds without a locked connection is off said "That website didn't answer"; it now says the switch is off and where to turn it on.

**Found, not changed in part B (the first five are fixed below, in "Follow-ups from part B"):**
- Subscribing to the weather bundle over plain http shows no warning (the bundle list shows the address without its `http://`); the warning shows in Feeds with problems when the switch is off and on a feed found by address. Suggested: a line under a bundle feed that has no locked connection.
- Enter on the keyboard doesn't start Find feeds in Add a feed (the button does).
- The Text panel is Core's `ReaderPanel` (size, spacing, theme, font), not the design's list with Font, Line spacing and Keep the screen on rows; Settings › Reading has the same choices.
- The digest's worker re-plans tomorrow's job while it runs, and WorkManager replaces itself, so the worker is logged as cancelled after it has shown the notifications (the rest of that run, clean-up and backup, is cut short). Harmless today; Core's `run_in` could keep the running job.
- A timed job set two minutes ahead once ran late (the phone's job scheduler holds it until the app is next seen); the second one ran on time.
- The Help row opens github.com/plentysoftware/plenty-news#help, which the phone hands to the GitHub app when it is installed.

**Not checked, and why:**
- Two-phone sync and Shared with me with a second phone: they need a server and a second phone.
- OPML import by opening a file: News takes OPML only as a `content:` link (Android doesn't pass `file:` links on), and on this phone two other apps also answer an OPML link, so it could not be opened straight into News; rely on the tests (74 engine tests include OPML both ways).
- Pictures › Only on Wi-Fi on mobile data, Never, a feed's own choice, and the picture cache's Clear stored pictures and Space used: only Always on Wi-Fi was tried (mobile data stays untouched); the rules are in the logic's tests.
- Tracking pixels not fetched: not watched on the network; in the logic's tests.
- Sideways swipe's end messages, Accessibility › No swiping, the Clear history dialog, Mark as unread, Hidden words and Watch words, Share a feed's QR code, the podcast screen, first open's Bring in a backup and Join Plenty Connect (they open the file picker or need a server).
- Not compared screen by screen against `docs/designs/` beyond Today, Feeds, the Text panel, New folder, Settings and the Privacy page: the app was checked in the phone's light theme, the designs are dark.

**After the fixes:** `rust` dff6f50, Build 49891633763 green (debug APKs), installed on the Pixel and re-checked: rows, the Text panel's Close, typing a name in Add a feed, and ABC's second feed being read in turn. The debug app was then uninstalled and the test files removed.

## Follow-ups from part B (laptop, 17 Dec 2026; `rust` da91a91, Build 49900314580 green; checked on the phone 17 Dec, see the end of this section)

1. **The day's notification no longer cancels its own run.** Tomorrow's job is planned under the other of two names (`digest.0` and `digest.1` take turns by the day), so planning it from inside today's job never replaces, and so never cancels, the job that is running; its clean-up and backup finish. Planned from the app (nothing running), the other day's job and the old `digest` name are cancelled. Tests: `the_days_notification_plans_tomorrows_without_cancelling_itself`, `the_days_notification_comes_once_for_each_time`, `times_of_day_across_days` (`crates/logic/src/fetch.rs`).
2. **On time, as far as Android allows without asking for anything.** The day's notification now comes from a quiet wake-up (Core's `alarm::plan_due`: Android's alarm with `setAndAllowWhileIdle`, through the shell's `PlentyAlarm` receiver, now in News' manifest for boot, update, clock and time-zone changes; set again after a restart) **and** a background job for the same time in case the wake-up is lost; whichever comes first shows it, the other finds it done (the cache keeps when it last ran: once for each day's time; a run up to 5 minutes early counts). The job's seconds are rounded up, so it never comes a moment before the time. What's possible:
   - **To the minute** needs exact alarms: `SCHEDULE_EXACT_ALARM` (the person turns on Alarms and reminders for News) or `USE_EXACT_ALARM` (meant for alarm-clock and calendar apps). News declares neither (no extra permissions). Adding `SCHEDULE_EXACT_ALARM` later would need nothing else: Core's wake-up already uses exact alarms whenever Android allows them.
   - **Without them** (now): an alarm allowed while the phone sleeps. Android may hold it a little in deep sleep (Doze lets one through about every 9 minutes, and an inexact alarm can come somewhat after its time), but it no longer waits until News is next opened, as a WorkManager job in a rarely-used app can.
   - **WorkManager alone** (before): fine on a phone in use; on a phone left idle, or News in a low standby bucket, it can run hours late. It stays as the backup.
3. **The bundle screen warns about plain http:** a card at the top ("One of these websites doesn't lock its connection" / "N of these websites don't…", with the preview's words) and "not locked · address" under each such feed (the weather bundle's BoM warnings).
4. **Enter starts Find feeds** in Add a feed (and YouTube channel or podcast): the keyboard's Enter does what the page's main button does (a `FocusScope` catching Enter round Core's `TextBox`, which has no "accepted" of its own).
5. **The Text panel is the design's (5.17):** Text size as a percentage with A … A (Settings › Reading's 80 to 200%), Font (Serif, Sans) and Line spacing (Tight, Normal, Loose) rows that open their choices inside the panel, Keep the screen on while reading, and "The same as Settings › Reading. Changes here apply to every story." No theme switch, no main button. Built in News (`TextPanel` in `crates/app/ui/news.slint`) from plenty-ui pieces on `ReaderPanel`'s sheet look, because Core's `ReaderPanel` always shows Theme and 1-to-5 sliders. **For the Core chat:** `ReaderPanel` could take the design's form (sizes as a list in per cent, Font and Line spacing as rows, an optional Keep the screen on row and a line under it, Theme and the main button optional) so News can go back to it; and `TextBox` could have an `accepted` callback for Enter.

**Phone re-check of the five follow-ups (17 Dec 2026, Pixel 9a, debug APK of Build 49917100209 on `rust` 286efc1, which adds only the Screens workflow to da91a91; nothing fixed, no release):**
- Day's notification: set 2 to 3 minutes ahead (8:50), it arrived at 8:50:00 once; the count stayed at one for the next 4 minutes, and tomorrow's alarm (`DUE`, 18 Dec 8:50) was planned. The Work job ran once at 8:50:00; the log cannot tell whether the alarm or the job showed it first. A first try at 8:27 showed nothing because the digest only holds stories that arrive after the feed is chosen and Once a day is set (the feeds had been read before); it needed a feed with new stories (ABC Just In, Check now after the 15 minutes). Not a fault, but the screen doesn't say so.
- The weather bundle shows the card ("One of these websites doesn't lock its connection", with its sentence) and "not locked · bom.gov.au/..." under the BoM feed.
- Enter in Add a feed started Find feeds (the "didn't answer" message came; the list of bundles hides while a name is typed, as before).
- Text panel: Text size 110%, Font, Line spacing, Keep the screen on while reading, "The same as Settings › Reading. Changes here apply to every story.", Close; no theme switch and no main button.
- Story rows on Today and in LWN.net, It's FOSS and ABC feeds: one line each, titles, source and time, nothing drawn over each other (read as text; screenshots are locked in the debug build).
- Allow notifications was tapped once on Android's own dialog for News (the debug app's own permission). The debug app was then uninstalled.

## Release (17 Dec 2026)

- In it since the phone re-check: Hidden today goes back to Settings and says when nothing was hidden (5d460bd, f61f2c6), Settings › Today › Folders shown as chips is a tick list with All (7b8c2ec), backups carry the bin (da165e9), and the Screens check (286efc1). Build and Screens green on `rust` da165e9 (runs 49950399197, 49950399200).
- **Published:** main ff9cf51, tag `v0.1.0` (Release run 49971909962, its `tell-fdroid` job green; Build 49967356783 and Screens 49967356787 green on that commit). The three APKs show the family key's SHA-256 1a5e1a45…45d83b (apksigner). Listing: plenty-fdroid adbcb90 (category Reading); F-Droid run 49974064110 put 0.1.0 (codes 101, 102, 103) in the live index at apps.plentysoftware.org; the website's deploy then showed News under Plenty Apps › Everything else (plentysoftware.org/apps/news/, 0.1.0), and plentysoftware.org 7447ac6 adds libreadability and Feeder and Read You to About and counts 25 apps. All checked live on 17 Dec.
- Still to do elsewhere: merge `news-core` into Plenty Core `main` (at Core's next release). (Plenty Connect's release with News: done, 0.34.0, 17 Dec.)
- Done 17 Dec: the README's (and the website's) words that Plenty Connect sync waits for the Connect release now say it syncs through Plenty Connect 0.34.0 or newer (plenty-fdroid `tools/apps.py` intro; this README regenerated). The 0.1.0 release note keeps its words as written.

## Decisions made for Declan

- **Records made before joining Plenty Connect take this phone's ids (17 Dec):** on joining, before the first push, what's on the server comes down first, then every record this phone made before joining moves to its new id: News keeps everything by person, so `<this phone's own id>.…` becomes `<person>.…`, and a folder made here takes the device prefix before its number (`<person>.folder.<device prefix><n>`, as one made after joining); references between records follow (anywhere in a record, whole values or keys), a feed's folder among them. It runs once per server (the prefix it ran for is kept in the ledger) and only for records the server has never had (rev 0), so anything already sent keeps its id. A copy a paired phone sent across (Sync with another device) goes onto the record that phone already sent under its own prefix, this phone's fields on top, not beside it. Written in the app's logic (`crates/logic/src/rekey.rs`, the same file in every new app) rather than in Plenty Core for now: each app pins Core on its own branch, so a Core helper would have meant seven Core branches and pins moved before any app could use it; Core's STATUS says it moves into Plenty Core next. Test: `sync::tests::records_made_before_joining_*`.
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
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The Plenty News file now has the bin's feeds and folders in their own list (`bin`, each with when it was deleted, so an older News reading the file leaves them out), and bringing it back puts them back in the bin with their days; what has waited 30 days stays out (`data::tests::the_bin_goes_in_the_backup_and_comes_back_to_the_bin`). Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (each with the suggestion being built)

- The reading font Source Serif 4 in `plenty-ui` (handover §12.1 #4): not bundled in this pass. Suggested and to build: Serif uses the phone's own serif in `ReaderView` until Core bundles Source Serif 4 (OFL 1.1, credited) in a later Core pass.
- Bundle feeds the design chat couldn't check (Guardian Australia, The Conversation, BoM, ACSC, Queensland alerts): tested on the phone in part B; any that fail come out of `data/bundles.json`, written here.

## Open questions

None new.
