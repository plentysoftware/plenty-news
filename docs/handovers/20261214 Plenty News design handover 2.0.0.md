20261214 · Plenty News design handover · 2.0.0

# Plenty News: design handover

**For:** Claude Code, building Plenty News in Rust on Plenty Core. **From:** the Plenty News design chat, 14 December 2026, after reading the Plenty Software Standard 3.2.0, the app layout sheet 2.2.0 (PDF and HTML), the new-app starter 3.2.0, the Plenty News design chat starter 1.0.0, the News card and the News handover 1.1.0, and the 10 December design chat. **Replaces:** `20261214 Plenty News handover 1.1.0.md` (move it to `9-Old/`).

## Contents

1. Read this first
2. Decisions Declan made
3. The app: what stays the same
4. Today's app against the Standard (new app: skipped)
5. The screens
6. New in this release
7. Settings
8. Rules the engine must keep
9. Data
10. Inventory
11. Crates (and the shell)
12. For Plenty Core and Plenty Connect
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **The job:** build Plenty News 0.1.0 (beta), a new Android app. It reads RSS, Atom and JSON Feed on its own, straight from each website, with no feed service. People follow feeds in coloured folders, read stories in a reader view, like, save (kept offline) and share them, and everything syncs through Plenty Connect.
- **Rust on Plenty Core from the start** (Standard §4). No other app's code is copied in: Feeder and Read You are ideas only, credited as "ideas from".
- **What not to change:** the name, the icon, the colours, the bottom bar, the Settings order and the family's fixed words. Everything a person sees is in §5 and the pictures. If a picture and this text disagree, this text wins. Write the disagreement in `docs/STATUS.md`.
- **Where to ask:** a new screen, a changed design or a new setting goes back to a design chat (STATUS › Open questions). Anything that follows an approved design and the Standard, decide it and log it under Decisions made for Declan.
- **Nothing is built until Declan says go** on your outline (Standard §2).

## 2. Decisions Declan made

| Decision | Why / when |
|---|---|
| Plenty News, an RSS/Atom/JSON Feed reader that is its own reader: never links to Nextcloud News, FreshRSS, Miniflux, Feedly or any feed service; feeds come in and go out as OPML | 10 December 2026 |
| Icon "Paper and a cuppa", option 2, original colours on slate, **light grey steam #B9BDC1** | 10 December 2026 |
| App colour slate #2F4A5E, accent amber #F0A93B, bottom bar Today · Feeds · Saved · History | 10 December 2026 |
| **Everything syncs** to Plenty Connect: feeds and folders, what's read and where you're up to, liked, saved (full text), how Today looks, settings | 10 December 2026 |
| A **Like** feature | 10 December 2026 |
| Rust on Plenty Core; our own code; crates are fine | 12 and 14 December 2026 |
| The layout and all the design chat's recommendations, including: Today's title "Today" with the date in the first label; long-press selects; Sort is the shared picker; chips do the filtering; Mark all as read is Today's main action, with Undo (no "Ask before"); History tab; a feed's own screen; feed logins synced sealed; plain-http feeds allowed with a warning; "Clean-up" kept as the section name | "Add everything with your recommendations", 14 December 2026 |
| **All the recommended features in 0.1.0:** share into News (save a page, or follow a site), hidden words, a story shown once when two feeds post it, icon shortcuts, sharing a feed or folder (QR code and Plenty Connect), new-story notifications for chosen feeds, read aloud, Today widget and small unread widget, offline search of saved stories, a "Staying safe online" bundle, podcast episodes played in Plenty Music | 14 December 2026 |
| **Folders have their own icon and colour,** picked from an icon pack and a colour set that are separate from the app colour and accent; icons all drawn the same way; no country shapes | 14 December 2026 |
| The extra small features from the design chat: per-feed "Open stories in", watch words (a notification when a story mentions a word), swipe sideways in a story for the next one, tracking bits removed from links, tracking pixels never loaded | "Any features that you'd recommend adding, go ahead", 14 December 2026 |
| The designs on the canvas, 14 December 2026, approved | "All looks great", 14 December 2026 |

## 3. The app: what stays the same

| | |
|---|---|
| Name | Plenty News (full) · **News** (home screen) |
| Repo | `plentysoftware/plenty-news` (exists, empty) |
| App ID | `org.plentysoftware.news` (`.debug` for debug builds) |
| Version | **0.1.0**, `VERSION_CODE` per Standard §15 (× 10 + ABI digit) |
| Signing | the family's one release key (`PLENTY_KEYSTORE_B64`, `PLENTY_KEYSTORE_PASSWORD`, `PLENTY_KEY_ALIAS`) |
| Licence | GPL-3.0 |
| Android | 8.0 or newer; Android only (no iPhone work) |
| App colour | slate **#2F4A5E** (bars, icon tile) |
| Accent | amber **#F0A93B**; text on it #1A1206; amber text in the Light theme uses deep amber **#8A5300** |
| Theme | True black by default; Light and Dark in Make it yours |
| Icon | Paper and a cuppa: slate tile, cream paper #F4EFE6 tilted left, amber feed symbol, slate masthead and lines, amber mug #F0A93B with slate outline and coffee band #8A4B2A, steam #B9BDC1. Files: `Plenty News.svg`, `Plenty News.png` (512 × 512), `Plenty News themed icon.svg` (one colour) |
| Bottom bar | Today · Feeds · Saved · History (icons: newspaper, feed symbol, bookmark, clock with a back arrow) |
| Settings header | icon on its slate tile · "News" · "Feeds, reading and how News syncs" |
| Collection | `news` |
| Backups row | shown |
| Plenty Connect | yes |

## 4. Today's app against the Standard

None: this is a new app.

## 5. The screens

Every screen is 390 px wide, true black, built only from `plenty-ui` pieces. "[…]" in a picture is a stand-in for real content. Words in quotes are the exact words.

### 5.1 First open (`first open`)
Icon, "Plenty News", then: "Your feeds, and what you read and save, stay on this phone. News fetches stories straight from each website you add. No ads, no tracking, no account." **Start fresh** (main) · **Bring in a backup** · **Join Plenty Connect** (with the Plenty Connect logo) · "Read the privacy policy". There are no further steps.

### 5.2 Use Plenty Connect? (`first open use Plenty Connect`)
Shown in place of 5.1 when another Plenty app on the phone has joined. "Plenty To Do is already connected to Plenty Family on this phone. Use it here too, and everything of yours comes straight down: no QR code, no backup file." Card: "Connecting as Declan" · "What News syncs:" Feeds and folders · What you've read and where you're up to · Liked and saved stories · How Today looks · Settings. **Yes, use Plenty Connect** · **No, set it up another way**.

### 5.3 Today (`Today`)
- **Top bar:** "Today" · sort · ⋮ · cog. Search bar "Search stories". Chips: "Unread · 42" (chosen) · All · one chip per folder **with the folder's icon in white**, scrolling sideways.
- **Content:** first label "Today · Monday 14 December", then later day labels. The top story is a big card (picture, source tile, source · time, headline, first lines, amber unread dot). Then compact rows in one card: source tile, "Source · time", headline, amber dot when unread. Read stories are dimmed and say "· Read". A story posted by two feeds shows once, with "· also in SBS News".
- **Main action:** round **Mark all as read** (double tick), which marks what the chosen chip shows. Message: "42 marked as read · Undo" (5.24).
- **Pull down** to check now. ⋮: Check now · Show hidden stories (when any).
- **Tap** opens the story. **Long-press** selects (5.20). Swipes follow Settings › Reading.
- **Empty** (`Today empty`): "Stories from the feeds you add show up here." · **Add a feed**. No search, chips or sort while empty.

### 5.4 Feeds (`Feeds`)
- **Top bar:** "Feeds" · sort · ⋮ · cog. Search bar "Search feeds".
- An information warning card when feeds fail: "1 feed couldn't be reached" / "It has been down since this morning." · **See it** (opens 5.30).
- **Folders** in one card: chevron, the folder's coloured icon tile, name, unread count. An opened folder lists its feeds: website icon tile, name, "Checked 6 min ago" or "⚠ Couldn't reach it · Retry", unread count. Then "Not in a folder" with its feeds.
- **Main action:** + **Add a feed**.
- ⋮ (`Feeds menu`): New folder · Check all now · Bring in feeds (OPML) · Export feeds (OPML).
- Sort: A to Z · Most unread · Last updated.
- Long-press selects feeds or folders. The bar shows Move to folder · Check now · Hide from Today · ⋮, and the ⋮ holds Share · Change folder (folders) · Unsubscribe or Delete folder (red, to the bin, Undo). Hold and drag to arrange folders, with Move earlier / Move later for screen readers.

### 5.5 A feed's own screen (`a feed`)
"← ABC News", subtitle "About 30 posts a day · checked 6 min ago", icons: Check now · ⋮. Its stories under day labels. ⋮: Change feed · Mark all as read · Share this feed · Open the website · Unsubscribe (red, to the bin, Undo).

### 5.6 Saved (`Saved`)
"Saved" · sort · cog. Search "Search saved stories" (searches the full text, offline). Chips: "Saved · 14" · "Liked · 31" · "Shared with me · 3". Label "Kept on this phone to read offline"; rows carry a small "kept offline" mark. A page saved from the browser says "· from the web". Long-press: Remove from saved · Share · Send to Notes. Empty lines: "Stories you save are kept on this phone to read offline." / "Stories you like show up here." / "Stories people share with you through Plenty Connect show up here."

### 5.7 History (`History`)
"History" · ⋮ · cog. Search "Search history". Stories you opened, newest first, under day labels (Today · Yesterday · Saturday 12 December), each "Read 10:12 am". ⋮: **Clear history** (5.27). It keeps entries as long as Clean-up says. Clearing history doesn't mark anything unread. Empty: "Stories you open show up here."

### 5.8 Add a feed (`Add a feed`)
"← Add a feed". A box: "Paste a website or feed link, or type a name", with Paste and Scan a QR code buttons. **Find feeds** (main). Under it: "News looks for the feed on the website itself. Nothing is sent to anyone else." "Start with a bundle": five cards, each with its folder's icon tile and "N feeds". "Other ways": Bring in from another reader (OPML) · YouTube channel or podcast · Add a feed by hand ("For feeds with a login, or on your own network").

Typing a name (not a link) searches the person's own feeds and the bundles only. **No search service is used.**

### 5.9 Several feeds (`Add a feed several feeds`)
"This website has 4 feeds" · "Choose one to look at first. You can add the others later." Radio rows with name and "about N a day". Pinned **Look at this feed**.

### 5.10 Feed preview (`feed preview`)
"← SBS News", subtitle the website. Feed tile, title, "About 40 posts a day · last one 12 min ago". "Latest posts" (3). "Before you subscribe": Folder (its icon tile) · Who can see it (Only me) · Get the full story (switch, with "This feed sends only the first lines. News can fetch the rest from the website."). Pinned **Subscribe**.

### 5.11 A bundle (`bundle`)
"← Australian news", subtitle "5 feeds · checked 14 December 2026". "Untick any you don't want. They go into one folder, which you can rename." Each feed ticked. Folder row with the bundle's icon and colour. Pinned **Subscribe to 5**. The verified lists are in §8.9.

### 5.12 Add a feed by hand (`Add a feed by hand`)
Feed address · Name ("Uses the feed's own name if you leave it empty") · Folder · "This feed needs a login" (switch) · Username · Password (with show) · "Your login stays locked on this phone. With Plenty Connect it's sealed so only your own devices can open it." Pinned **Add feed**. Addresses on the person's own network are allowed only here, when typed.

### 5.13 YouTube channel or podcast (`YouTube channel or podcast`)
Box "Paste a YouTube channel or podcast page" · **Find the feed**. A card explains both: YouTube (new videos show up as stories, open in the browser or YouTube app, News never signs in to YouTube) and podcasts (episodes show with their notes and play in Plenty Music).

### 5.14 Shared into News (`shared into News`)
Opened from Android's share sheet with a link. "✕ Shared to News". The page's title and website, then two choice cards: **Save to read later** (chosen; "News keeps the whole story on this phone, under Saved, even though you don't follow this website.") and **Follow this website** ("News looks for the website's feed so its new stories show up in Today."). The pinned button follows the choice: **Save to read later** or **Find its feed**.

### 5.15 Share a feed (`share a feed`)
"← Share ABC News". A QR code (`PLENTYNEWS1:` text, §9.7). "Scan this in Plenty News on another phone to follow ABC News · Just In." Rows: Send to a device nearby · Share the feed's address · Share with people on Plenty Connect ("They see it in their Feeds, and it stays yours"). "A folder can be shared the same way: everyone gets all of its feeds."

### 5.16 Article, reader view (`article`)
"← ABC News", subtitle "Reader view · 4 min read", ⋮. The picture, headline in the reading font (Source Serif 4), "By [Writer] · Monday 14 December, 9:40 am", body in the reading font at the Reading size. **Action bar** (Plenty Core's): Like · Save · Text · Website · Share. Like and Save show amber when on. No main pill. Your place in the story is remembered and synced. Swiping sideways moves to the next or previous story (when the setting is on).

### 5.17 Text quick panel (`article Text panel`)
Quick panel "Text": text size slider (A … A, "110%") · Font (Serif) · Line spacing (Normal) · Keep the screen on while reading. "The same as Settings › Reading. Changes here apply to every story." No theme switch.

### 5.18 Article ⋮ (`article menu`)
Mark as unread · Read aloud · Send to Notes · Copy link · Go to ABC News · Hide ABC News from Today.

### 5.19 Reading aloud (`reading aloud`)
The paragraph being read has an amber tint. A card above the action bar: "Reading aloud" / "Paragraph 2 of 9 · keeps going with the screen off" · Pause (accent) · Stop. It uses Android's text-to-speech with the person's chosen voice, and a "Reading aloud" notification while it runs (§5.40).

### 5.20 A podcast episode (`podcast episode`)
"← [Podcast name]", "Podcast episode · 58 min". Artwork, "Episode 142 · Friday 11 December", title. A card: "Plays in Plenty Music, which keeps your place. News doesn't download it." "Episode notes". Action bar: Like · Save · **Play in Music** (the one accent pill) · Website · Share. Without Plenty Music installed, Play opens the audio link with Android.

### 5.21 Selecting (`selecting`)
After a long-press: "✕ · 1 selected" · Mark as read · Save · Like · ⋮. The ⋮ holds Select all · Mark everything above as read · Share · Send to Notes · Open the website · Hide [feed] from Today. With more than one selected, the one-story items (Mark everything above, Send to Notes, Open the website) are left out.

### 5.22 Sort picker (`sort picker`)
Shared `Choice`: "Sort stories". "Sort by": Newest first · Oldest first · Grouped by feed. "Show as": Cards with pictures · Compact list · Titles only. Cancel · **Sort**.

### 5.23 Change feed (`Change feed`)
Full-screen form: Name · Folder (icon tile) · Who can see it · Get the full story · Pictures (Same as Settings) · Open stories in (Same as Settings) · Hide from Today ("Its stories stay here, in Feeds") · Hidden words for this feed · Tell me about new stories · Feed address (and Login, for hand-added feeds). Pinned **Save**. Leaving with changes asks once (5.33).

### 5.24 New folder / Change folder (`New folder`)
Full-screen form: Name; a preview card ("Local news" · "How it shows in Feeds and on Today"); **Colour**, 13 round swatches with a tick on the chosen one; **Icon**, a grid of the 48 folder icons in 6 columns, the chosen one filled in the folder's colour. Pinned **Add folder** (or **Save** when changing). A new folder starts with the folder icon in the next colour along.

### 5.25 Messages and dialogs
- **Mark all as read** (`Mark all as read`): Today then shows "You're up to date. New stories show up here as your feeds post them." and the message "42 marked as read · Undo".
- **Unsubscribe** (`unsubscribed with Undo`): "ABC News moved to the bin · Undo".
- **First delete** (`first delete`): "Things you remove go to the bin" / "Unsubscribed feeds and deleted folders wait in the recycle bin for 30 days, with their settings and what you'd read. Bring them back from Settings › Recycle bin." · Open the bin · **Got it**. Shown once.
- **Clear history** (`Clear history`): "Clear history?" / "This clears the list of stories you've opened, on every device that syncs News. It can't be brought back. Stories stay marked as read." · Cancel · **Clear history** (red).
- **Leaving with changes** (`Save your changes`): "Save your changes?" / "You changed this feed's name and folder." · Cancel · Don't save · **Save**.

### 5.26 A feed without a locked connection (`feed without a locked connection`)
The preview for an http feed (BoM Queensland warnings) opens with a watch-level warning card: "This website doesn't lock its connection" / "News can still fetch it, but someone on the same Wi-Fi could see or change what comes in. Plenty of official feeds are still like this." The pinned button says **Subscribe anyway**. Under it: "The feed keeps a small "not locked" mark in Feeds. You can turn these feeds off in Settings › Privacy and security › Going online."

### 5.27 Feeds with problems (`feeds with problems`)
"← Feeds with problems". One card per feed, saying what happened and what to do:
- "The website hasn't answered since 7:10 am." / "It's usually back by itself. News keeps trying every hour." · **Try again now**
- "This feed has moved to a new address." / "News found it at f-droid.org/feed.xml." · **Use the new address**
- "This address isn't a feed any more. It's an ordinary web page now." / "The website may have a new feed, or may have stopped posting." · Find feeds on the website · Unsubscribe

Never a raw error code.

### 5.28 Couldn't get the full story (`no full story`)
"Guardian Australia", subtitle "The feed's short version". The lines the feed sent, then an information card: "Couldn't get the full story" / "The website didn't let News fetch the rest. Some websites only show their stories in a browser." Then **Read it on the website**.

### 5.29 Settings
§7 and the Settings pictures.

### 5.30 Widgets and shortcuts (`widgets and shortcuts`)
- **Today widget** (resizable list): a slate header with the icon, "Today · 42 unread" and Check now, then stories (source · time, headline). Tapping a story opens it.
- **Small widget:** the unread count, "unread stories"; tap opens Today.
- **Icon shortcuts:** Add a feed · Saved.
- Style follows Make it yours › Widget style.

### 5.31 Notifications (`notifications`)
- "New from ABC News" / [headline] · **Save** · **Mark as read**.
- Grouped: "3 new stories from LWN.net" / "[first headline] and 2 more" · **Mark all as read**.
- Watch words: "Cyclone mentioned in ABC News" / [headline] · **Save** · **Mark as read**.
- "Reading aloud" with Pause and Stop while reading with the screen off.
- Background checking never shows a notification.

## 6. New in this release

Everything is new: this is 0.1.0. On top of the 10 December design, this release adds:

1. Folder icons and colours: 48 icons, 13 colours, the New folder / Change folder form.
2. The History tab.
3. A feed's own screen.
4. Feeds with problems.
5. Share into News: save a page, or follow its site.
6. Hidden words, everywhere or per feed.
7. Watch words.
8. A story shown once when two feeds post it.
9. Icon shortcuts.
10. Sharing a feed or folder: QR code, device nearby, Plenty Connect.
11. New-story notifications for chosen feeds.
12. Read aloud.
13. The Today widget and the small widget.
14. Offline search of saved stories.
15. The Staying safe online bundle.
16. Podcast episodes played in Plenty Music.
17. YouTube channel feeds.
18. Per-feed "Open stories in".
19. Swipe sideways in a story for the next one.
20. Tracking bits removed from links, and tracking pixels never loaded.
21. Feed logins synced sealed.

## 7. Settings

### 7.1 The main page (Standard §8.1)

1. Plenty Connect · Other ways to sync
2. Your data · Backups · Recycle bin
3. **News:** Feeds and updates · Reading · Today · Clean-up
4. Notifications
5. Permissions
6. Look and feel: Make it yours · Accessibility · Language and region · Format
7. Privacy and security
8. (no Advanced)
9. Help and About: Help · Send feedback · About · Plenty Software

Header: the News icon · "News" · "Feeds, reading and how News syncs".

Keys below are under `news.`; "phone" = phone-only (never sent). Values are the words on screen.

### 7.2 Plenty Connect
Plenty Core's page. **What this app sends** (all on):

| Row | Key |
|---|---|
| Feeds and folders | `send_feeds` |
| What you've read and where you're up to | `send_read` |
| Liked and saved stories ("With their full text, to read on any device") | `send_saved` |
| How Today looks | `send_today` |
| Settings ("Feed logins travel sealed: only your own devices can open them") | `send_settings` |

**Stays on this phone, never sent:** "Only on Wi-Fi, Only while charging and your backup folder." Header line: "Keep News in step on all your devices, through your own server". Sync timing, the addresses, Disconnect and Leave are Plenty Core's.

### 7.3 Your data
Choose what to export (kinds: Feeds and folders · What you've read · Liked and saved stories · How Today looks · Settings · Plenty Connect details) · Choose what to import · Transfer between devices.

**Other apps and files:**
- Bring in feeds (OPML) ("From Feedly, Inoreader, Feeder, Read You, Nextcloud News or any reader")
- Export feeds (OPML)

**On this phone:** What's stored · Reset all settings (red).

Header line: "Take a copy of News, bring one in, or move it to another device".

### 7.4 Backups
Plenty Core's page, defaults per Standard §8.6. Files are named `plenty-news-YYYY-MM-DD-HHmm.<ext>`. Saved stories' full text and pictures are in backups. Stories that are only cached aren't.

### 7.5 Recycle bin
Header line: "Feeds and folders you remove wait here for 30 days". Use the recycle bin (on) · "In the bin · 2" · items with **Bring it back** ("Feed · removed today · 30 days left", "Folder with 3 feeds · 26 days left") · Export the bin · Empty bin (red).

A feed or folder comes back whole: settings, folder, place in the list, read marks.

### 7.6 Feeds and updates
Header line: "How often News checks your feeds, and what it fetches".

| Row | Values · default | Key |
|---|---|---|
| **Checking** | | |
| Check for new stories | Every 15 min · 30 min · **Every hour** · 3 h · 6 h · 12 h · Only when I open News | `check_every` |
| Only on Wi-Fi | **off** | `wifi_only` (phone) |
| Only while charging | **off** | `charging_only` (phone) |
| **Fetching** | | |
| Get the full story | Always · **Only for feeds I choose** · Never | `full_story` |
| Pictures | **Always** · Only on Wi-Fi · Never | `pictures` |
| **Your stories** | | |
| Mark as read when I scroll past | **off** | `read_on_scroll` |
| Show a story once when two feeds post it | **on** | `one_per_link` |
| Hidden words › | **none** (a list) | `hidden_words` |

### 7.7 Hidden words (under Feeds and updates)
Header line: "Stories with these words don't show in Today". "Add a word or phrase" box · **Add**. Each word shows "Everywhere" or "Only in [folder or feed]", with ✕ (removes it, with Undo). Then "See today's hidden stories" with the count, and: "Hidden stories never leave your phone or your server. They're matched by their headline and first lines." Key `hidden_words`: a list of {word, scope}.

### 7.8 Reading
Header line: "How stories look when you open them". A live preview card with the text size slider.

| Row | Values · default | Key |
|---|---|---|
| Text size (slider) | 80% to 200% · **110%** | `text_size` |
| Font | **Serif** · Sans serif | `font` |
| Line spacing | Tight · **Normal** · Loose | `line_spacing` |
| Open stories in | **Reader view** · Website | `open_in` |
| Keep the screen on while reading | **off** | `keep_on` |
| Read aloud voice | **Your phone's voice** (opens Android's text-to-speech settings) | none |
| **Taps and swipes** | | |
| Swipe right | **Mark as read** · Save · Like · Nothing | `swipe_right` |
| Swipe left | Mark as read · **Save** · Like · Nothing | `swipe_left` |
| Double tap a story | **Like** · Save · Nothing | `double_tap` |
| Swipe sideways in a story for the next one | **on** | `swipe_next` |

Note: "To turn swiping off in every Plenty app, use Accessibility › No swiping." That setting wins.

### 7.9 Today
Header line: "How the Today screen looks".

| Row | Values · default | Key |
|---|---|---|
| Show as | **Cards with pictures** · Compact list · Titles only | `today.show_as` |
| Big top story | **on** | `today.big_top` |
| Sort | **Newest first** · Oldest first · Grouped by feed | `today.sort` |
| Folders shown as chips | **All** (tick list) | `today.chips` |
| Mark all as read button ("The round button at the bottom of Today") | **on** | `today.mark_all_button` |

These ride in the `today` record (§9), so "How Today looks" can be switched separately from Settings.

### 7.10 Clean-up
Header line: "How long News keeps stories".

| Row | Values · default | Key |
|---|---|---|
| Keep read stories | 7 · 14 · **30 days** · 90 days · Always | `keep_read_days` |
| Keep unread stories | 30 · **90 days** · 1 year · Always | `keep_unread_days` |
| Keep history | **Same as read stories** · 7 days · 90 days · Always | `keep_history` |
| "Liked and saved stories are never cleared." | | |
| **On this phone** | | |
| Space used | e.g. 212 MB | none |
| Clear stored pictures ("They download again when you open a story") | | none |

### 7.11 Notifications
Header line: "What News tells you about, and when".

| Kind | Default | Key |
|---|---|---|
| New stories from feeds you choose ("2 feeds chosen. Choose them in each feed's Change feed screen.") | **on** (no feeds chosen at first) | `notify_new` (channel `news.new`) |
| When | **As they're posted** · Once a day at a time you choose | `notify_when` |
| Watch words ("Tell me when any new story mentions one, such as cyclone") | **none** (a list) | `watch_words` (channel `news.watch`) |
| Reading aloud ("Shows while News reads with the screen off. Turned off, reading stops when you leave News.") | **on** | `notify_reading` (channel `news.reading`) |
| Android's notification settings | last row | |

### 7.12 Permissions
Header line: "What News can use on this phone, and why". Group "For the extras":
- **Camera:** "To scan a QR code with a feed link. Asked the first time you tap Scan."
- **Notifications:** "For new stories from feeds you choose, and while reading aloud."

Then: "News never asks for your location, contacts, files, microphone or photos." · App permissions (Android's page). No Internet row.

### 7.13 Make it yours
Plenty Core's page. **Widgets:** Add the Today widget · Add the unread widget · Widget style (Match the app), then "Hold the News icon for Add a feed and Saved." Then Theme · App colour · Accent · Same colours in every Plenty app · Style · Corners · Spacing · Names under the tabs. (Folder colours live on each folder, not here.)

### 7.14 Privacy and security
Header line: "What stays private, and what News reaches online".

- App lock (**Off**)
- Hide from screenshots (**on**)
- **Going online:**
  - The feed websites you add: **Needed** ("News can't get stories without them")
  - Looking for feeds on a website: **Needed**
  - Pages for the full story (**on**, `online_full_story`)
  - Pictures in stories (**on**, `online_pictures`)
  - Feeds without a locked connection (**on**, `online_unlocked`, "1 of your feeds is one")
- What leaves this phone
- Our promise

Turning off "Feeds without a locked connection" pauses those feeds. They show "Paused: this website doesn't lock its connection" in Feeds.

### 7.15 Help, Send feedback, About
Plenty Core's. Credits list every crate (§11), Source Serif 4 (SIL OFL 1.1), and "Ideas from Feeder and Read You (GPL-3.0)".

## 8. Rules the engine must keep

### 8.1 Feeds
- Read **RSS 0.9x/1.0/2.0, Atom 1.0 and JSON Feed 1.0/1.1** with `feed-rs`. Bad or partial feeds never crash: keep what's readable and say what's wrong in plain words.
- **Finding feeds:** try the address as a feed; otherwise read the page's `<link rel="alternate">` for RSS, Atom and JSON types; otherwise try `/feed`, `/rss`, `/rss.xml`, `/atom.xml`, `/feed.xml`, `/index.xml`. Several found → 5.9.
- **YouTube:** a channel page → `https://www.youtube.com/feeds/videos.xml?channel_id=…`, read from the page's channel id. **Podcasts:** a normal RSS feed with enclosures.
- **Checking:** use `ETag` and `Last-Modified` (conditional requests). Honour `Retry-After` and HTTP 429. Back off on errors: 1 h, 3 h, 6 h, then every 12 h, and say so in Feeds. Never check one website more than once every 15 minutes.
- **Moved feeds:** a 301 or 308 updates the saved address after it has repeated on 3 checks. Show it in Feeds with problems so the person can see it.
- **Fetching:** only through Plenty Core's network piece. **Plain http on the internet is allowed only while `online_unlocked` is on.** Local and file addresses are refused, except ones the person typed in Add a feed by hand.
- Size limits: a feed up to 10 MB, a page for the full story up to 5 MB, a picture up to 15 MB.

### 8.2 Stories
- **Story key:** the item's GUID (or Atom id) when it's present and stable. Otherwise the link without tracking parameters. Otherwise a hash of title + date. Hash it with the feed's key, so the same key works on every device. Never use a local database id.
- **The same story in two feeds:** same link after cleaning → shown once, "· also in [feed]". Reading it marks both.
- **Cleaning links:** remove `utm_*`, `fbclid`, `gclid`, `mc_cid`, `mc_eid`, `igshid`, `ref_src` and similar parameters from links you open, copy or share.
- **Reader view:** HTML from feeds and from the full story is cleaned with `ammonia`: no scripts, iframes, forms, styles or event attributes. Only these are kept: paragraphs, headings, lists, quotes, code, tables, links, pictures and figure captions. **Tracking pixels** (pictures 1 × 1 or 2 × 2, or from known tracking hosts) are never loaded.
- **Get the full story:** fetch the page and pull out the main article (an article-extraction crate, §11). If that fails or comes back shorter than the feed's own text, show 5.28.
- **Reading time:** words ÷ 230, rounded up, at least 1 minute.
- **Mark as read:** opening a story marks it read. "Mark as read when I scroll past" marks a story when it leaves the top of the screen. Mark everything above as read covers everything newer than the story in the current sort.
- **Hidden words:** match the headline and the first 300 characters of the summary, ignoring case. Whole words only. A phrase matches as a phrase. Hidden stories can be seen from Today's ⋮.
- **Watch words:** the same matching, on new stories since the last check. One notification per story. Several at once are grouped.

### 8.3 Clean-up
Once a day, read stories older than `keep_read_days` and unread ones older than `keep_unread_days` go from this phone. Liked and saved never go. History follows `keep_history`. This only tidies the phone's cache. Read marks keep syncing, so a story that has gone isn't fetched again as unread.

### 8.4 Background work
WorkManager, with `check_every`, plus `wifi_only` and `charging_only` as constraints. A check runs when News opens if the last one is older than the interval. Pictures follow `pictures` (Only on Wi-Fi → skipped on mobile data and loaded when opened).

### 8.5 Read aloud
Android's text-to-speech, using the voice chosen in Android. Paragraph by paragraph, highlighting the current one. It keeps going with the screen off through the shell's foreground service with the "Reading aloud" notification. Ask for voices on a thread of their own, never the screen's thread (starter §6).

### 8.6 Folders
13 colours and 48 icons (§8.10). A folder's look is its own data and syncs with it. A feed is in at most one folder. Deleting a folder sends it to the bin with its feeds. Bringing it back restores both.

### 8.7 Sharing
- **Plenty Connect sharing:** private by default; household or chosen people, can edit or view only (Standard §9.6). A shared folder brings its feeds; things inside follow their container.
- **Shared with me:** a story someone shares appears under Saved › Shared with me, with who shared it.
- Read marks, likes and history are never shared.

### 8.8 Plenty Music hand-off
Play in Music opens Plenty Music through the family door with the audio URL, the title, the podcast and the artwork. If Plenty Music isn't installed, News opens the audio link with Android.

### 8.9 The bundles (checked 14 December 2026)

| Bundle (icon · colour) | Feed | Address | Checked |
|---|---|---|---|
| **Australian news** (News · Green) | ABC News · Just In | `https://www.abc.net.au/news/feed/51120/rss.xml` | Working, newest 13 December 2026 |
| | ABC News · Top Stories | `https://www.abc.net.au/news/feed/45910/rss.xml` | Working |
| | SBS News · Latest | `https://www.sbs.com.au/news/topic/latest/feed` | Working, newest 14 December 2026 (the older `sbs.com.au/news/feed` stopped in August 2026, so don't use it) |
| | Guardian Australia | `https://www.theguardian.com/australia-news/rss` | **Test on the phone** (the design chat's checker was blocked) |
| | The Conversation · Australia | `https://theconversation.com/au/articles.atom` | **Test on the phone** |
| **Weather and warnings** (Weather · Sky) | BoM · Weather warnings for Queensland | `http://www.bom.gov.au/fwo/IDZ00056.warnings_qld.xml` | **http only.** Listed in BoM's RSS catalogue. Test on the phone. Pick the state from the region (BoM has one feed per state). BoM asks for attribution and links back to its pages, which the reader view keeps |
| | Queensland emergency alerts | the RSS feed on `disaster.qld.gov.au/warnings` | **Find the exact address on the phone.** Leave it out if there isn't a working feed |
| **Open source** (World · Brick) | LWN.net | `https://lwn.net/headlines/rss` | Working |
| | It's FOSS | `https://itsfoss.com/rss/` (redirects to `https://feed.itsfoss.com/`) | Working |
| | F-Droid | `https://f-droid.org/feed.xml` | Working |
| **Self-hosting** (Servers · Purple) | selfh.st | `https://selfh.st/rss/` | Working |
| | Noted | `https://noted.lol/rss/` (redirects to `https://fossfeed.com/noted/rss.xml`) | Working |
| | Home Assistant | `https://www.home-assistant.io/atom.xml` | Working |
| | Jellyfin | `https://jellyfin.org/posts/rss.xml` | Working |
| **Staying safe online** (Safety · Teal) | ACSC · Alerts | `https://www.cyber.gov.au/rss/alerts` | **Test on the phone** |
| | ACSC · Advisories | `https://www.cyber.gov.au/rss/advisories` | **Test on the phone** |

The bundle list lives in the app as data (`bundles.json`), with the date it was checked. A bundle feed that fails on the phone during the checks is left out of the release, and the change is written in STATUS.

### 8.10 Folder colours and icons
**Colours** (name · hex · icon colour on the tile):

| Name | Hex | Icon on the tile |
|---|---|---|
| Green | #2E8B57 | white |
| Teal | #0F7F8A | white |
| Sky | #2B7BC4 | white |
| Blue | #3B5BDB | white |
| Indigo | #6250D6 | white |
| Purple | #8A44C4 | white |
| Pink | #C23D7E | white |
| Brick | #C0432F | white |
| Orange | #D2601A | white |
| Amber | #E3A21A | **dark #1A1206** |
| Olive | #7C9A2D | white |
| Brown | #8A5A3B | white |
| Grey | #5F6B78 | white |

Each is at least 3:1 against a true-black card, and its icon at least 3:1 on it. In the Light theme the tile gets a 1 px edge 20% darker. Folder colours show only in the content (Feeds, pickers, Bundle, Change feed). On Today's chips the folder's icon is white, because chips sit on the bar.

**Icons** (key · label; all in `Icons/folder-<key>.svg`, 24 × 24, 2-wide round lines, no fills):

folder Folder · newspaper News · globe World · flag Country · landmark Government · pin Local · storm Weather · sun Sunny · flame Fire · shield Safety · lock Privacy · code Code · terminal Terminal · server Servers · chip Hardware · phone Phones · home Home · bolt Energy · rocket Space · flask Science · bulb Ideas · cap Learning · book Books · briefcase Work · chart Markets · coin Money · bag Shopping · car Cars · send Travel · mountain Outdoors · leaf Garden · paw Pets · pram Family · pulse Health · utensils Food · coffee Coffee · trophy Sport · game Games · music Music · mic Podcasts · video Videos · tv TV · camera Photos · palette Art · people People · heart Favourites · star Starred · feed Feeds.

They were drawn for Plenty News in the style of Plenty Core's icon set. If an icon is needed later, add one in the same style. Lucide (ISC licence) draws the same way and can be used as a starting point, credited.

## 9. Data

### 9.1 What's kept on the phone
`plenty-store` (one SQLite file): feeds, folders, stories (cache), read marks, likes, saved stories with full text and pictures (files by hash), history, the Today layout, settings, hidden and watch words. Feed logins are sealed by the Keystore. Pictures for unsaved stories are a cache that can be cleared.

### 9.2 Records (collection `news`, one `kind` per record, private by default)

| Kind | Id | Fields |
|---|---|---|
| `feed` | `<personId>.feed.<urlHash>` | url, name, site, folder (id or null), order, full_story, pictures, open_in, hidden_from_today, hidden_words[], notify, sharing, login (sealed, or null), added |
| `folder` | `<personId>.folder.<devicePrefix><n>` | name, icon (key), colour (hex), order, sharing |
| `read` | `<personId>.read.<feedHash>.<yyyymm>` | keys[] (story keys read that month), up_to (newest key read in order) |
| `like` | `<personId>.like.<storyKey>` | title, link, feed, liked_at |
| `saved` | `<personId>.saved.<storyKey>` | title, link, feed (or null for "from the web"), author, published, saved_at, text_hash (file), picture_hashes[], position |
| `share` | per Plenty Connect sharing | story fields as `saved`, from (person), to |
| `history` | `<personId>.history.<yyyymmdd>` | opened[] (story key, title, link, feed, time) |
| `today` | `<personId>.today` | show_as, big_top, sort, chips[], mark_all_button |

- Unknown fields are kept. `null` clears a field; a missing field is left alone.
- Read records stay well under 2 MB: split at 20,000 keys.
- A story's place in the article (`position`) syncs for saved stories. For other stories it's kept in a small `read` field `positions{}` (newest 200).
- **What syncs:** each kind follows its "What this app sends" switch (§7.2). Settings sync through settings copy, minus phone-only keys (`wifi_only`, `charging_only`, the backup folder).
- **Feed logins** sync only sealed end to end (`plenty-crypto`), the way Music's sign-ins do. Never in plain records, folder-sync files or unlocked exports.
- **Never sent:** the story cache, pictures of unsaved stories, passwords in the clear.

### 9.3 Import and export
- **OPML 2.0 in:** folders become folders (only one level; deeper levels are flattened into "Parent › Child" names). `xmlUrl` is required; `title`/`text` give the name. Duplicates aren't added. It says what it did: "Added 42 feeds in 5 folders. 3 were already here."
- **OPML out:** every feed, in its folder.
- **The app's own export:** Plenty Core's format with the kinds above, password offered.
- **Text format for sharing** (QR codes and Send to a device nearby): `PLENTYNEWS1:` followed by base64url JSON `{"v":1,"feeds":[{"url":…,"name":…}],"folder":{"name":…,"icon":…,"colour":…}}`. A plain feed URL in a QR code also works.

### 9.4 Takeover
None: this is a new app.

## 10. Inventory (the definition of done)

- **Screens:** first open · Use Plenty Connect? · Today (and empty) · Feeds (and empty: "Feeds you follow show up here." · Add a feed) · a feed · Saved (three chips, empties) · History (and empty) · Add a feed · Several feeds · Feed preview · Bundle (×5) · Add a feed by hand · YouTube channel or podcast · Shared into News · Share a feed/folder · Article · Text panel · Article ⋮ · Reading aloud · Podcast episode · Selecting (stories, feeds, folders) · Sort pickers (Today, Feeds, Saved) · Change feed · New/Change folder · Feeds with problems · Couldn't get the full story · Hidden stories (from Today ⋮: the same layout as a feed's own screen, titled "Hidden today", each row saying which word hid it).
- **Messages and dialogs:** every one in §5.25 and §5.26.
- **Settings:** every page and row in §7.
- **Features:** every item in §6.
- **Permissions:** CAMERA (when needed), POST_NOTIFICATIONS (Android 13+, when first needed), INTERNET, ACCESS_NETWORK_STATE, FOREGROUND_SERVICE and FOREGROUND_SERVICE_MEDIA_PLAYBACK (read aloud), RECEIVE_BOOT_COMPLETED (WorkManager).
- **Notification channels:** `news.new`, `news.watch`, `news.reading`.
- **Widgets:** Today (list), Unread (small).
- **Shortcuts:** `add_feed`, `saved`.
- **Intents in:** share text/URL (`ACTION_SEND`, text/plain); open `.opml` and `.xml` files; `feed:` and `rss:` links, plus https feed links when chosen.
- **Formats:** RSS, Atom, JSON Feed in; OPML in and out; the app's own export; `PLENTYNEWS1:`.

## 11. Crates (and the shell)

| Job | Crate or piece | Licence | Notes |
|---|---|---|---|
| Reading feeds | `feed-rs` | MIT | pure Rust; RSS, Atom, JSON Feed |
| OPML | `opml` | check (the outline confirms) | pure Rust; else a small reader on `quick-xml` (MIT) |
| Finding feeds, reading pages | `scraper` | ISC | the family's choice |
| Cleaning HTML | `ammonia` | MIT / Apache-2.0 | pure Rust; required for every story |
| The main article from a page | an article-extraction crate (`dom_smoothie` or another Readability port; the outline names it after testing on ABC, SBS, Guardian, LWN and It's FOSS) | check | pure Rust |
| Addresses | `url` | MIT / Apache-2.0 | |
| Dates | `jiff` | MIT / Unlicense | the family's choice |
| JSON | `serde`, `serde_json` | MIT / Apache-2.0 | |
| HTTP | Plenty Core's network piece (`ureq` 3 + `rustls`) | | conditional requests, size limits |
| Pictures | Plenty Core's `photo` piece | | |
| Search of saved stories | SQLite FTS5 in `plenty-store` | | no new crate |
| QR codes | Plenty Core's `QrCode`, `rxing` | | |
| **Shell (all already on Standard §4.3):** WorkManager · notifications · the foreground service for reading aloud · text-to-speech · widgets and shortcuts · the share sheet (in and out) · picked files · the camera for QR · the family door (Notes, Music) | | | nothing new outside the list |
| Font | Source Serif 4 | SIL OFL 1.1 | bundled; credited |

No C or C++ libraries are needed.

## 12. For Plenty Core and Plenty Connect

### 12.1 Plenty Core (build first, with tests, as a new Plenty Core version)
1. **`ThingLook`**, **new and shared:** the 13 thing colours (with icon colour and Light-theme edge), the 48-icon pack, and an **Icon and colour picker** screen (5.24). To Do lists, Notes folders, Recipes books and Wallet groups can all use it. Each of those apps' design chats decides whether to.
2. **`ActionBar`**, if not already there: the article's bar, shared with Plenty Files' viewers (Standard §5.2).
3. **`ReaderView`:** cleaned HTML shown as formatted blocks (headings, paragraphs, lists, quotes, code, tables, pictures with captions, links), in the reading font, sized from Reading × Accessibility, with a highlighted paragraph for reading aloud and a remembered position. Plenty Notes' formatted view may share it.
4. **Reading font:** Source Serif 4 bundled in `plenty-ui` (Notes and Recipes may use it).
5. **Background work constraints:** "Only on Wi-Fi" and "Only while charging" as options of the shell's WorkManager piece.
6. **Read aloud service:** text-to-speech through the shell's foreground service, with the media-style "Reading aloud" notification (Pause, Stop). Plenty Recipes may share it.
7. **Share target:** receiving a shared link or text (`ACTION_SEND`) and passing it to Rust, if not already there.

The feed engine, article extraction and OPML stay in News until a second app needs them.

### 12.2 Plenty Connect (one update, before News, only if missing)
- **Collection `news`:** check `hello.collections`. The Standard lists `news` for News, so 0.31.0 may already have it. If not, add it to `server/src/store.rs` with the app entry in `server/src/apps.rs` (key `news`, app id `org.plentysoftware.news`). Private by default; sharing per the normal rules; deletes go to Recently deleted for 30 days.
- **Sealed feed logins:** the same sealed-record route Music's sign-ins use. No new feature if it's already general.
- **Download data:** a person's News data in their download, with an **OPML file** of their feeds. Per Standard §9.6, News data is **not shown** on the web page (see §15.2).
- **Black-box tests** for the collection, sharing a folder, and the OPML download.

### 12.3 Listings and the Standard
- `plenty-fdroid` `apps.py` entry and the website page at the first release. The privacy policy, README privacy section and SECURITY.md list exactly what News reaches (§7.14): the feed websites, pages for the full story, pictures, YouTube's feed address, and Plenty Connect.
- **Standard:** add `ThingLook` (thing colours and icon pack) to §5.3/§5.4 once it's in Plenty Core. The Plenty Connect session owns that change.

## 13. Order of work

1. Copy this handover and the pictures into `docs/handovers/` and `docs/designs/`, and commit them.
2. **Outline for Declan** (screen list, Plenty Core pieces, Plenty Connect needs, crates with the extraction crate chosen after testing, how long, how much effort) and wait for **go**.
3. Plenty Core pieces (§12.1), released as a new Plenty Core version; apps already on Plenty Core raise their pin.
4. The Plenty Connect update, if one is needed (§12.2).
5. The app from Plenty Core's template: store and records, then the feed engine, then the screens in §5 order, then sync, sharing, notifications, widgets, read aloud.
6. Check the bundles on the phone (§8.9).
7. Checks (§14), then release **Plenty News 0.1.0 (beta)** as soon as everything is green: README, GitHub page, F-Droid, website, screenshots, inbox card, STATUS, `Inbox-log.md`, wrap-up.

## 14. Checks

- **Unit tests:**
  - Feed reading on real feeds saved as test files: ABC (RSS), SBS, LWN, F-Droid (Atom), a JSON Feed, the BoM http feed, a YouTube channel feed, a podcast feed, and broken and huge feeds.
  - Feed finding on saved pages.
  - Story keys stable across devices.
  - Link cleaning.
  - HTML cleaning (scripts, iframes, event attributes and tracking pixels removed).
  - Hidden and watch words.
  - OPML both ways (including Feedly, Inoreader and Nextcloud News exports).
  - The `PLENTYNEWS1:` format.
  - Clean-up dates.
  - Back-off timing.
- **Lints:** `cargo fmt --check`, `clippy -D warnings`, `cargo deny`.
- **The screens check:** all six variants. Read every screenshot (first release).
- **Accessibility:** labels and roles, 48dp, the reader at the largest text, TalkBack on the Pixel 9a, the chart-free screens read in order, the folder picker's chosen state spoken.
- **Update test:** 0.1.0 over itself (data kept). There's no takeover.
- **Backups:** both ways between two builds.
- **Household check:** two phones on one account agree on read marks, saved stories, folders with their looks, and sealed logins. A work phone on its own account stays apart. A shared folder shows for the other person.
- **On the Pixel 9a:** `.debug` only; then the phone's settings put back, and Stay awake left on.
- **Privacy:** watch the network during a check run. Only the feed websites (and their pictures and full-story pages when on) and Plenty Connect are reached.

## 15. Still open

1. **Slate and Clock's colour are close** (#2F4A5E and #3B4A57, 1.02:1). The icons are very different, so slate stays (it's already in the Standard). Recommendation: keep it. Declan to say if he wants more distance.
2. **The web page:** the 1.x handover had News's feeds and saved stories on Plenty Connect's web page. The Standard (§9.6) says a person's own data isn't shown there, except Calendar and Contacts. Recommendation: follow the Standard. Download only, with the OPML file.
3. **Bundle feeds the design chat couldn't check** (Guardian Australia, The Conversation, BoM, ACSC, Queensland alerts). Claude Code tests them on the phone and drops any that fail, writing it in STATUS.
4. **The themed icon:** the one-colour icon draws the mug as an outline over the paper. Recommendation: Claude Code makes the vector drawable with the mug cut out of the paper so the lines don't show through, and keeps the drawing otherwise as `Plenty News themed icon.svg`.
5. **`ThingLook` in other apps:** whether To Do, Notes, Recipes and Wallet use the folder icons and colours is for each app's next design chat.

## 16. Pictures and where the files go

**Inbox folders:**
- This handover → `2-New-Apps/News/Handovers/`
- Everything below → `2-New-Apps/News/Designs/`
- The 1.1.0 handover → `9-Old/`, with a row in its list
- The updated card → `2-New-Apps/News/README.md`

| Picture | Shows |
|---|---|
| `20261214 Plenty News name icon and colours.png` | Icon at three sizes, themed icon, name, colours with contrast, the home screen beside neighbours |
| `20261214 Plenty News folder icons and colours.png` | The 48 icons, 13 colours, the bundles' looks, folders on true black |
| `20261214 Plenty News first open.png` | 5.1 |
| `20261214 Plenty News first open use Plenty Connect.png` | 5.2 |
| `20261214 Plenty News Today.png` | 5.3 |
| `20261214 Plenty News Today empty.png` | 5.3, empty |
| `20261214 Plenty News Feeds.png` | 5.4 |
| `20261214 Plenty News Feeds menu.png` | 5.4 ⋮ |
| `20261214 Plenty News a feed.png` | 5.5 |
| `20261214 Plenty News Saved.png` | 5.6 |
| `20261214 Plenty News History.png` | 5.7 |
| `20261214 Plenty News Add a feed.png` | 5.8 |
| `20261214 Plenty News Add a feed several feeds.png` | 5.9 |
| `20261214 Plenty News feed preview.png` | 5.10 |
| `20261214 Plenty News bundle.png` | 5.11 |
| `20261214 Plenty News Add a feed by hand.png` | 5.12 |
| `20261214 Plenty News YouTube channel or podcast.png` | 5.13 |
| `20261214 Plenty News shared into News.png` | 5.14 |
| `20261214 Plenty News share a feed.png` | 5.15 |
| `20261214 Plenty News article.png` | 5.16 |
| `20261214 Plenty News article Text panel.png` | 5.17 |
| `20261214 Plenty News article menu.png` | 5.18 |
| `20261214 Plenty News reading aloud.png` | 5.19 |
| `20261214 Plenty News podcast episode.png` | 5.20 |
| `20261214 Plenty News selecting.png` | 5.21 |
| `20261214 Plenty News sort picker.png` | 5.22 |
| `20261214 Plenty News Change feed.png` | 5.23 |
| `20261214 Plenty News New folder.png` | 5.24 |
| `20261214 Plenty News Mark all as read.png` | 5.25 |
| `20261214 Plenty News unsubscribed with Undo.png` | 5.25 |
| `20261214 Plenty News first delete.png` | 5.25 |
| `20261214 Plenty News Clear history.png` | 5.25 |
| `20261214 Plenty News Save your changes.png` | 5.25 |
| `20261214 Plenty News feed without a locked connection.png` | 5.26 |
| `20261214 Plenty News feeds with problems.png` | 5.27 |
| `20261214 Plenty News no full story.png` | 5.28 |
| `20261214 Plenty News Settings.png` | 7.1 |
| `20261214 Plenty News Settings Plenty Connect.png` | 7.2 |
| `20261214 Plenty News Settings Your data.png` | 7.3 |
| `20261214 Plenty News Settings Recycle bin.png` | 7.5 |
| `20261214 Plenty News Settings Feeds and updates.png` | 7.6 |
| `20261214 Plenty News Settings Hidden words.png` | 7.7 |
| `20261214 Plenty News Settings Reading.png` | 7.8 |
| `20261214 Plenty News Settings Today.png` | 7.9 |
| `20261214 Plenty News Settings Clean-up.png` | 7.10 |
| `20261214 Plenty News Settings Notifications.png` | 7.11 |
| `20261214 Plenty News Settings Permissions.png` | 7.12 |
| `20261214 Plenty News Settings Make it yours.png` | 7.13 |
| `20261214 Plenty News Settings Privacy and security.png` | 7.14 |
| `20261214 Plenty News widgets and shortcuts.png` | 5.30 |
| `20261214 Plenty News notifications.png` | 5.31 |
| `Plenty News.svg`, `Plenty News.png` (512 × 512), `Plenty News themed icon.svg` | The logo and the one-colour icon |
| `Icons/folder-*.svg` (48) | The folder icon pack (§8.10) |
| `Icons/news-*.svg` | Every other icon the screens use, as drawn; use Plenty Core's own where it has one by the same name |

The live design canvas: https://claude.ai/artifact/X7BqUa37jAXdWnUmHhNQCb. Claude Code can't open it, which is why everything above is in this file and the pictures.

No Claude or AI credit anywhere: commits as `Declan Plenty <support@plentysoftware.org>`.
