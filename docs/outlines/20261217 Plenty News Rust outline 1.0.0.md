20261217 · Plenty News Rust outline · 1.0.0

# Plenty News 0.1.0 in Rust: the outline

**For:** Declan, and the next helper. **From:** the News helper, 17 December 2026, after reading the design handover 2.0.0 (14 Dec) and its pictures, the family review answers (14 Dec), the new apps and privacy answers 1.2.0 (16 Dec) and the rebuild playbook 1.0.0. **Builds:** Plenty News 0.1.0 (beta), a new app in the Plenty Apps family, on Plenty Core, with its Plenty Core pieces and its Plenty Connect update. Every answer already given is reused; the only new questions are in §11.

## 1. What changes from the handover (answers already given)

| Handover said | Now | Why |
|---|---|---|
| Plain-http feeds allowed with a warning (5.26, 7.14, 8.1) | **Yes**, as designed: the warning card, **Subscribe anyway**, the "not locked" mark, and the switch Privacy and security › Going online › Feeds without a locked connection (**on**). Off pauses those feeds. An agreed exception, for News only, written into the Standard | Answer 7 (N1) |
| Read feeds with `feed-rs` (8.1, 11) | **Our own reader on `quick-xml`** (already in Plenty Core's tree through `plenty-links`) for RSS 0.9x/1.0/2.0 and Atom 1.0, and `serde_json` for JSON Feed 1.0/1.1. Smaller, no new crates, and bad feeds keep what's readable | The job's brief, 17 Dec |
| OPML through `opml` or `quick-xml` (11) | `quick-xml`, both ways | No new crate |
| An article-extraction crate, to be chosen (11) | **`libreadability`**, through Plenty Core's `plenty_links::readable::copy`, which Bookmarks' trial chose on 30 pages (ABC, LWN and others) | Reuse Bookmarks' Core pieces |
| ReaderView, reading panel, link cleaning (12.1) | **Reused from Bookmarks' Core pieces** (`plenty-links`, `plenty_ui::reader`: `ReaderView`, `ReaderPanel`), not written again | The job's brief |
| Privacy pieces | Only those that fit: **link cleaning** (always, on links opened, copied or shared), **tracking pixels never loaded**, App lock, Hide from screenshots (on), Going online with a row per place reached | Answers 11 and 27 |
| News data on Plenty Connect's web page (15.2) | **Nothing shown; Download only, with an OPML file** of the person's feeds | Answer 2 (revised): only what's shared with the family or publicly is shown, and News shares nothing publicly |
| Delete | Unsubscribe and Delete folder go straight to the bin with Undo, never a question; the bin explains itself once | Family answer 36 |
| Mark all as read | One tap, with Undo, never "Are you sure?" | Handover decisions |
| Feed logins | Sealed end to end like Music's sign-ins (`plenty-crypto`), never in plain records, folder-sync files or unlocked exports | Family answer 31, handover 9.2 |
| Notifications | Every kind can be turned off | Family answer 26 |
| Backups | One a day, newest 7 kept | Family answer 20 |
| Settings header | Short name **News**, the icon on its slate tile, no full stop | Family answers 9, 11 |
| Handover 15.1 (slate near Clock's colour), 15.4 (themed icon with the mug cut out) | Built as recommended | Handover recommendations |

## 2. Takeover

None: a new app. App ID `org.plentysoftware.news` (debug `.debug`), app key and collection `news`, version 0.1.0, VERSION_CODE 10 (× 10 + 1/2/3 per processor), the family's release key, the Plenty Apps F-Droid repo (plenty-fdroid).

## 3. The repo

`plentysoftware/plenty-news` (GPL-3.0), branch `rust`, the shape of Bookmarks and Little Joey:

- `crates/news`: **the engine**, plain Rust, no screens (§5).
- `crates/logic`: the app logic through `Phone` and `Net` traits, testable on a computer: the store, every change with Undo and the bin, checking feeds, Plenty Connect's round, Your data, Backups, Settings pages, widgets and notifications as data.
- `crates/app`: the screens (Slint through `plenty-ui`) and the shell's hooks; its own workspace (Slint's screen-reader branch).
- `android/`: the manifest (`org.plentysoftware.shell.PlentyActivity`, the share-sheet entry, `.opml` and `feed:`/`rss:` links, two widgets, two shortcuts) and `proguard-rules.pro`.
- `plenty-core` as a submodule on `news-core` until the main session releases Core.
- `.github/workflows/build.yml` (engine and logic tests, licences, three debug APKs) and `release.yml` (signed APKs per processor, a GitHub release, then plenty-fdroid).

## 4. The screens (handover §5), in build order

1. First open (Core `FirstOpen`, whole-colour logo) and Use Plenty Connect? (Core's).
2. **Today**: search, chips (Unread · n, All, one per folder with its icon in white), day labels, the big top story, compact rows, "· Read", "· also in …", the round **Mark all as read** with "n marked as read · Undo", pull to check, ⋮ Check now · Show hidden stories, the empty screen.
3. **Feeds**: the problem card, folders (coloured icon tiles, unread counts) opening to their feeds, Not in a folder, + Add a feed, ⋮ New folder · Check all now · Bring in feeds · Export feeds, three sorts, selecting feeds and folders, Move earlier / Move later.
4. **A feed**, **Saved** (Saved · Liked · Shared with me, offline full-text search), **History** (day labels, Clear history).
5. **Add a feed**, Several feeds, Feed preview (with the http warning, 5.26), a Bundle, Add a feed by hand (with login), YouTube channel or podcast, Shared into News, Share a feed or folder (QR code `PLENTYNEWS1:`).
6. **The article** (Core `ReaderView` and `ActionBar`: Like · Save · Text · Website · Share), the Text panel (Core `ReaderPanel`), ⋮, Reading aloud, a podcast episode (Play in Music), Couldn't get the full story, swiping sideways to the next story.
7. Selecting stories, the sort pickers, Change feed, New / Change folder (Core's new icon and colour picker), Feeds with problems, Hidden today.
8. **Settings** in the family order (handover §7.1): Plenty Connect · Other ways to sync · Your data · Backups · Recycle bin · News (Feeds and updates with Hidden words, Reading, Today, Clean-up) · Notifications (with watch words) · Permissions · Make it yours · Accessibility · Language and region · Format · Privacy and security (Going online) · Help · Send feedback · About · Plenty Software.
9. The Today widget and the unread widget, the shortcuts Add a feed and Saved, the three notification channels.

The bottom bar (Today · Feeds · Saved · History) follows Back and folder taps to the right tab.

## 5. The engine (`crates/news`), with tests

- **Feeds** (8.1): RSS 0.9x/1.0/2.0, Atom 1.0, JSON Feed 1.0/1.1; bad or partial feeds keep what's readable and say what's wrong in plain words; never a crash; 10 MB at most.
- **Finding feeds**: the address as a feed; else `<link rel="alternate">`; else `/feed`, `/rss`, `/rss.xml`, `/atom.xml`, `/feed.xml`, `/index.xml`; YouTube channel pages to their feed address.
- **Checking**: `ETag` and `Last-Modified`, 304 kept as "nothing new", `Retry-After` and 429 honoured, back-off 1 h, 3 h, 6 h, then every 12 h, never one website more than once every 15 minutes, a 301 or 308 taking over the address after 3 checks.
- **The http rule** (N1): plain http on the internet only while Feeds without a locked connection is on (otherwise the feed is paused, with its words); own-network and file addresses only when typed in Add a feed by hand.
- **Stories**: keys (GUID or Atom id, else the cleaned link, else a hash of title and date, hashed with the feed's key so every device agrees); one story for two feeds ("also in"); reading time; hidden and watch words (whole words, phrases, ignoring case, headline and the first 300 characters).
- **Read state**: `read` records per feed per month (split at 20,000 keys), Mark all as read and Undo, Mark everything above, positions (newest 200).
- **OPML** both ways (folders one level, deeper ones as "Parent › Child", duplicates skipped, "Added 42 feeds in 5 folders. 3 were already here."), Feedly, Inoreader and Nextcloud News exports in the tests.
- **`PLENTYNEWS1:`** both ways; bundles from `bundles.json`; clean-up dates; the records of §9.2 with unknown fields kept.

## 6. Plenty Core pieces (branch `news-core`, from `bookmarks-core`)

Reused, not written again: `plenty-links` (cleaning, readable copies, Markdown), `plenty_ui::reader` (`ReaderView`, `ReaderPanel`), `ActionBar`, `QuickPanel`, `QrCode`, the speech piece and its foreground service (reading aloud with the screen off), the share sheet in, widgets, shortcuts, WorkManager, the family door.

New:
1. **`plenty_ui::things`** (ThingLook): the 13 thing colours with their icon colour and Light-theme edge, the 48-icon pack (`thing-<key>.svg`, drawn for News in Core's style), the words a screen reader says, and the Slint **`ThingLookPicker`** (13 swatches, a 6-column icon grid, the preview). Other apps choose in their own design chats.
2. **`plenty_sync::http::fetch_answer`**: one hop that hands back the status, `ETag`, `Last-Modified`, `Retry-After` and whether a redirect is permanent, and treats 304 as an answer, so conditional requests work.
3. **`plenty_shell::background::schedule_needing`**: WorkManager with "Only on Wi-Fi" (unmetered) and "Only while charging".
4. **`plenty_links::pixels`**: tracking pixels (1 × 1 or 2 × 2, or from known tracking hosts) taken out of cleaned HTML before anything loads.
5. **Reading font**: Source Serif 4 (SIL OFL 1.1) bundled in `plenty-ui` for `ReaderView`, if it fits in this pass; otherwise held with that suggestion.
6. `news` in Core's collections and the shell's package list.

## 7. Plenty Connect (Rust `server/`, branch `news-connect`, a draft PR)

- The `news` collection and app entry (`org.plentysoftware.news`), private by default; folders as containers (a shared folder brings its feeds); `read`, `like`, `history` and `today` always private; sealed feed logins kept as they came.
- **Download**: the person's News data, with `news.opml` of their feeds. Nothing on the web page.
- Black-box tests: the collection, sharing a folder, the OPML download.

## 8. Data (handover §9)

Plenty Core's store; records `feed`, `folder`, `read`, `like`, `saved`, `share`, `history`, `today` in collection `news`; settings through the settings copy minus phone-only keys; saved stories' full text and pictures as files by hash; the story cache never sent.

## 9. Checks

The engine's tests (handover §14) run on GitHub with `cargo fmt --check`, `clippy -D warnings` and `cargo deny`; the app is built only on GitHub. Part B (the Pixel 9a): every screen, the bundles' feeds (dropping any that fail, written in STATUS), screenshots, read aloud with the screen off, two-phone sync.

## 10. How long

Part A: the outline, the engine, the Core pieces, the app and the Plenty Connect pieces, in five pushes with green checks. Part B: one phone session. The main session releases Core, Plenty Connect and the app.

## 11. New questions

None. Anything else follows the approved design and the Standard, and is logged under Decisions made for Declan in STATUS.
