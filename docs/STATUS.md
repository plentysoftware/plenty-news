# Plenty News: status

## Version

Not released. Building **0.1.0 (beta)** in Rust on Plenty Core, branch `rust`. App ID `org.plentysoftware.news`, VERSION_CODE 10 (APKs 101, 102, 103). A new app in the Plenty Apps family (its F-Droid repo: plenty-fdroid).

## Part A (laptop, 17 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the design handover 2.0.0 and the pictures (`docs/handovers/`, `docs/designs/`).

## Decisions made for Declan

- 17 Dec: feeds are read by our own reader on `quick-xml` (RSS, Atom) and `serde_json` (JSON Feed), not `feed-rs`; OPML on `quick-xml`.
- 17 Dec: the full story uses `libreadability` through Core's `plenty_links::readable` (Bookmarks' trial).
- 17 Dec: plain-http feeds (answer N1): allowed while Privacy and security › Going online › Feeds without a locked connection is on (default on); off pauses them.

## Held (each with the suggestion being built)

None yet.

## Open questions

None new.
