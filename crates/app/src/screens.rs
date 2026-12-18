//! What each screen shows and what its taps do (design handover §5): Today, Feeds, Saved and History, a story, a
//! feed's own screen, Add a feed and its pages, Feeds with problems, Hidden today, Shared into News, selecting, menus
//! and questions.

use std::cell::RefCell;
use std::collections::HashSet;

use news::check::FeedProblem;
use news::lists::{self, Chip};
use news_logic::keep::{All, Cache, Cached, Kept};
use news_logic::phone::tz;
use news_logic::{act, data, fetch, fill, w};
use slint::{Color, SharedString};

use crate::{
    ask, choose, icon, later, menu, model, open, pics, prefix, refresh, say, say_with, show_place,
    strings, AppPhone, FeedItem, MdBlock, NewsWindow, PageItem, Place, StoryGroup, StoryRow, Ui,
    Undo,
};

thread_local! {
    /// Stories whose full story the website wouldn't give.
    static NO_FULL: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// The story on screen's pictures: (block, address).
    static STORY_PICS: RefCell<Vec<(usize, String)>> = const { RefCell::new(Vec::new()) };
}

/// What Add a feed is showing.
#[derive(Debug, Clone, Default)]
pub struct Adding {
    /// The words in the box.
    pub text: String,
    /// Several feeds found: (address, title).
    pub found: Vec<(String, String)>,
    /// The one chosen.
    pub chosen: usize,
    /// The feed being looked at: its address and what it holds.
    pub preview: Option<(String, news::feed::Feed)>,
    /// The folder chosen for it.
    pub folder: Option<String>,
    /// Get the full story for it.
    pub full: bool,
    /// A bundle's ticks.
    pub ticks: Vec<bool>,
    /// What was shared in: (text, subject).
    pub shared: Option<(String, Option<String>)>,
    /// Shared into News: 0 Save to read later, 1 Follow this website.
    pub shared_choice: usize,
    /// Looking now.
    pub busy: bool,
}

pub(crate) fn colour(c: u32) -> Color {
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// A feed's tile colour, from its key (every device agrees).
fn feed_colour(key: &str) -> Color {
    let n = key.bytes().fold(0usize, |a, b| {
        a.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    let all = plenty_ui::things::COLOURS;
    colour(
        all.get(n % all.len())
            .map(|c| c.1)
            .unwrap_or(news_logic::BAR),
    )
}

fn letter(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "N".into())
}

/// A folder's tile: (its colour, its icon's colour, its icon).
fn folder_look(f: &news::model::Folder) -> (Color, Color, slint::Image) {
    let i = plenty_ui::things::colour_index(&f.colour).unwrap_or(0);
    let c = plenty_ui::things::COLOURS
        .get(i)
        .map(|c| c.1)
        .unwrap_or(news_logic::BAR);
    let key = if f.icon.is_empty() {
        "folder"
    } else {
        f.icon.as_str()
    };
    (
        colour(c),
        colour(plenty_ui::things::icon_colour(i)),
        icon(&format!("thing-{key}")),
    )
}

/// Every word that doesn't change.
pub fn words(win: &NewsWindow) {
    let fo = plenty_ui::first_open::one_screen_join(&w("app_name"), &w("nw_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_main(w("nw_start_fresh").into());
    win.set_fo_second(w("nw_bring_in_backup").into());
    win.set_fo_third(w("nw_join_connect").into());
    win.set_fo_link(w("nw_privacy_link").into());
    win.set_w_use(w("nw_use").into());
    win.set_w_cancel(w("nw_cancel").into());
    win.set_w_close(w("nw_close").into());
    win.set_w_hour(w("plenty_core_hour").into());
    win.set_w_minute(w("plenty_core_minute").into());
    win.set_w_am(w("plenty_core_am").into());
    win.set_w_pm(w("plenty_core_pm").into());
    win.set_w_earlier(w("plenty_core_earlier").into());
    win.set_w_later(w("plenty_core_later").into());
    win.set_w_pull(w("nw_pull").into());
    win.set_w_settings(w("nw_settings").into());
    win.set_w_save(w("nw_save").into());
    win.set_w_more(w("nw_more").into());
    win.set_w_sort(w("nw_sort").into());
    win.set_w_share(w("nw_share").into());
    win.set_w_check_now(w("nw_check_now").into());
    win.set_w_add_feed(w("nw_add_feed").into());
    win.set_w_mark_all(w("nw_mark_all").into());
    win.set_w_mark_read(w("nw_mark_read").into());
    win.set_w_like(w("nw_like").into());
    win.set_w_move(w("nw_move_to_folder").into());
    win.set_w_hide_today(w("nw_hide_from_today").into());
    win.set_w_text(w("nw_text").into());
    win.set_rd_size_label(w("nw_text_size").into());
    win.set_rd_spacing_label(w("nw_line_spacing").into());
    win.set_rd_font_label(w("nw_font").into());
    win.set_rd_keep_label(w("nw_keep_on").into());
    win.set_rd_line(w("nw_text_panel_line").into());
    // in the order of [`FONTS`] and [`SPACINGS`]
    win.set_rd_fonts(strings(vec![w("nw_serif"), w("nw_sans")]));
    win.set_rd_spacings(strings(vec![w("nw_tight"), w("nw_normal"), w("nw_loose")]));
    win.set_bin_explain(w("nw_first_delete_text").into());
    win.set_bin_restore(w("plenty_bin_restore").into());
    win.set_bin_empty_label(w("plenty_bin_empty").into());
    win.set_bin_nothing(w("plenty_bin_nothing").into());
    win.set_st_speak_title(w("nw_reading_aloud").into());
    win.set_st_speak_line(w("nw_reading_aloud_line").into());
    win.set_st_speak_stop(w("nw_stop").into());
    win.set_fm_colour_label(w("nw_colour").into());
    win.set_fm_icon_label(w("nw_icon").into());
    win.set_fm_preview_line(w("nw_folder_preview_line").into());
}

// ---------------------------------------------------------------- the rows

fn story_row(
    all: &All,
    r: &lists::Row,
    now: i64,
    zone: &jiff::tz::TimeZone,
    selected: &[String],
) -> StoryRow {
    let s = &r.story;
    let name = all.feed_name(&s.feed);
    let mut line = format!("{name} · {}", lists::time_words(s.time, now, zone));
    if s.read {
        line.push_str(&w("nw_read_mark"));
    }
    if let Some(first) = r.also_in.first() {
        line.push_str(&fill("nw_also_in", &[&all.feed_name(first)]));
    }
    StoryRow {
        id: s.key.clone().into(),
        title: s.title.clone().into(),
        line: line.into(),
        summary: SharedString::new(),
        letter: letter(&name).into(),
        colour: feed_colour(&s.feed),
        read: s.read,
        big: false,
        selected: selected.contains(&s.key),
        ..Default::default()
    }
}

fn groups(st: &Ui, phone: &dyn AppPhone, all: &All, rows: &[lists::Row]) -> Vec<StoryGroup> {
    let zone = tz(phone);
    let now = phone.now();
    lists::by_day(rows, now, &zone)
        .into_iter()
        .map(|(title, rows)| StoryGroup {
            title: title.into(),
            rows: model(
                rows.iter()
                    .map(|r| story_row(all, r, now, &zone, &st.selected))
                    .collect(),
            ),
        })
        .collect()
}

/// The people Plenty Connect knows in the household: (person id, name).
fn people(phone: &dyn AppPhone) -> Vec<(String, String)> {
    phone
        .client()
        .filter(|c| c.is_joined())
        .map(|c| c.people())
        .unwrap_or_default()
}

/// A story as the screens need it: from the cache, else from Saved (its kept text), Shared with me or Liked.
pub fn story_of(k: &Kept, cache: &Cache, all: &All, key: &str) -> Option<Cached> {
    if let Some(c) = cache.story(key) {
        return Some(c.clone());
    }
    let id_ends = |id: &str| news::model::ids::last(id) == key;
    if let Some((_, s)) = all.saved.iter().find(|(id, _)| id_ends(id)) {
        let text = k
            .file_bytes(&s.text_hash)
            .map(|b| String::from_utf8_lossy(&b).to_string());
        return Some(Cached {
            key: key.to_string(),
            feed: s.feed.clone().unwrap_or_default(),
            title: s.title.clone(),
            full: text,
            link: Some(s.link.clone()).filter(|l| !l.is_empty()),
            author: s.author.clone(),
            time: s.published.unwrap_or(s.saved_at),
            ..Default::default()
        });
    }
    if let Some((_, s)) = all.shared.iter().find(|(id, _)| id_ends(id)) {
        let text = k
            .file_bytes(&s.text_hash)
            .map(|b| String::from_utf8_lossy(&b).to_string());
        return Some(Cached {
            key: key.to_string(),
            feed: s.feed.clone().unwrap_or_default(),
            title: s.title.clone(),
            full: text,
            link: Some(s.link.clone()).filter(|l| !l.is_empty()),
            author: s.author.clone(),
            time: s.published.unwrap_or(s.shared_at),
            ..Default::default()
        });
    }
    if let Some((_, l)) = all.likes.iter().find(|(id, _)| id_ends(id)) {
        return Some(Cached {
            key: key.to_string(),
            feed: l.feed.clone(),
            title: l.title.clone(),
            link: Some(l.link.clone()).filter(|l| !l.is_empty()),
            time: l.liked_at,
            ..Default::default()
        });
    }
    None
}

// ---------------------------------------------------------------- the tabs

fn today_chips(all: &All, unread: usize) -> (Vec<String>, Vec<Chip>) {
    let mut words = vec![fill("nw_unread_n", &[&unread.to_string()]), w("nw_all")];
    let mut chips = vec![Chip::Unread, Chip::All];
    for (id, f) in &all.folders {
        if all.today.chips.is_empty() || all.today.chips.contains(id) {
            words.push(f.name.clone());
            chips.push(Chip::Folder(id.clone()));
        }
    }
    (words, chips)
}

fn clear_tab(win: &NewsWindow) {
    win.set_card_title(SharedString::new());
    win.set_card_line(SharedString::new());
    win.set_card_label(SharedString::new());
    win.set_empty_line(SharedString::new());
    win.set_empty_button(SharedString::new());
    win.set_groups(model(Vec::new()));
    win.set_feed_items(model(Vec::new()));
    win.set_show_main(false);
}

/// The four tabs.
pub fn show_tabs(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    clear_tab(win);
    match win.get_tab() {
        1 => show_feeds(win, st, phone),
        2 => show_saved(win, st, phone),
        3 => show_history(win, st, phone),
        _ => show_today(win, st, phone),
    }
}

fn show_today(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.k.all();
    let cache = st.k.cache();
    win.set_top_title(w("nw_tab_today").into());
    if all.feeds.is_empty() {
        win.set_search_hint(SharedString::new());
        win.set_chips(strings(Vec::new()));
        win.set_empty_line(w("nw_today_empty").into());
        win.set_empty_button(w("nw_add_feed").into());
        st.shown.clear();
        return;
    }
    win.set_search_hint(w("nw_search_stories").into());
    let (_, unread) = news_logic::widgets::today(&st.k, &all, &cache, Chip::Unread, "");
    let (words, chips) = today_chips(&all, unread);
    let i = (win.get_chip().max(0) as usize).min(chips.len().saturating_sub(1));
    win.set_chips(strings(words));
    let chip = chips.get(i).cloned().unwrap_or(Chip::Unread);
    let (rows, _) = news_logic::widgets::today(&st.k, &all, &cache, chip, &st.search);
    st.shown = rows.iter().map(|r| r.story.key.clone()).collect();
    let mut g = groups(st, phone, &all, &rows);
    if all.today.big_top && all.today.show_as == "cards" && st.search.is_empty() {
        if let Some(first) = g.first_mut() {
            let mut rs: Vec<StoryRow> = slint::Model::iter(&first.rows).collect();
            if let Some(top) = rs.first_mut() {
                top.big = true;
                let c = cache.story(&top.id);
                top.summary = c
                    .map(|c| c.summary.chars().take(240).collect::<String>())
                    .unwrap_or_default()
                    .into();
                // the top story's picture (Cards with pictures)
                if let Some(c) =
                    c.filter(|c| c.picture.is_some() && pics::allowed(st, phone, &c.feed))
                {
                    let url = pics::address(c.picture.as_deref().unwrap_or(""), c.link.as_deref());
                    match pics::ready(&url) {
                        Some(img) => {
                            top.picture = img;
                            top.has_picture = true;
                        }
                        None => pics::fetch(st, phone, vec![url], |win, st, phone| {
                            if st.places.is_empty() && win.get_tab() == 0 {
                                show_tabs(win, st, phone);
                            }
                        }),
                    }
                }
            }
            first.rows = model(rs);
        }
    }
    if rows.is_empty() {
        win.set_empty_line(w("nw_up_to_date").into());
    }
    win.set_groups(model(g));
    win.set_show_main(all.today.mark_all_button && !rows.is_empty());
}

fn problems(all: &All, cache: &Cache) -> Vec<(String, FeedProblem)> {
    all.feeds
        .iter()
        .filter_map(|f| {
            let p = cache.checks.get(&f.key)?.problem.clone()?;
            Some((f.key.clone(), p))
        })
        .collect()
}

fn unread_of(all: &All, cache: &Cache, feed: &str) -> usize {
    cache
        .stories
        .iter()
        .filter(|s| s.feed == feed && !all.read.is_read(feed, &s.key))
        .count()
}

fn feed_line(
    cache: &Cache,
    key: &str,
    url: &str,
    now: i64,
    zone: &jiff::tz::TimeZone,
) -> (String, bool) {
    let state = cache.checks.get(key);
    match state.and_then(|s| s.problem.clone()) {
        Some(FeedProblem::Paused) => (w("nw_paused"), true),
        Some(_) => (w("nw_cant_reach"), true),
        None => {
            let checked = state.map(|s| s.checked).unwrap_or(0);
            let mut line = if checked > 0 {
                fill("nw_checked_ago", &[&lists::time_words(checked, now, zone)])
            } else {
                w("nw_never_checked")
            };
            if url.to_ascii_lowercase().starts_with("http://") {
                line.push_str(" · ");
                line.push_str(&w("nw_not_locked"));
            }
            (line, false)
        }
    }
}

fn show_feeds(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.k.all();
    let cache = st.k.cache();
    let zone = tz(phone);
    let now = phone.now();
    win.set_top_title(w("nw_tab_feeds").into());
    win.set_search_hint(w("nw_search_feeds").into());
    win.set_chips(strings(Vec::new()));
    win.set_show_main(true);
    if all.feeds.is_empty() && all.folders.is_empty() {
        win.set_empty_line(w("nw_today_empty").into());
        return;
    }
    let p = problems(&all, &cache);
    if !p.is_empty() {
        win.set_card_title(news::check::down_words(p.len()).into());
        win.set_card_label(w("nw_see_it").into());
    }
    let search = st.search.to_lowercase();
    let matches = |name: &str| search.is_empty() || name.to_lowercase().contains(&search);
    let mut feeds: Vec<&news_logic::keep::FeedRow> = all.feeds.iter().collect();
    match st.feeds_sort.as_str() {
        "az" => feeds.sort_by_key(|f| f.feed.name.to_lowercase()),
        "unread" => feeds.sort_by_key(|f| std::cmp::Reverse(unread_of(&all, &cache, &f.key))),
        "updated" => feeds.sort_by_key(|f| {
            std::cmp::Reverse(cache.info.get(&f.key).map(|i| i.newest).unwrap_or(0))
        }),
        _ => {}
    }
    let feed_item = |f: &news_logic::keep::FeedRow, indent: bool| {
        let (line, problem) = feed_line(&cache, &f.key, &f.feed.url, now, &zone);
        let n = unread_of(&all, &cache, &f.key);
        FeedItem {
            kind: if indent { 1 } else { 3 },
            id: format!("feed:{}", f.key).into(),
            title: f.feed.name.clone().into(),
            line: line.into(),
            count: if n > 0 {
                n.to_string().into()
            } else {
                SharedString::new()
            },
            letter: letter(&f.feed.name).into(),
            icon: slint::Image::default(),
            colour: feed_colour(&f.key),
            icon_colour: Color::from_rgb_u8(255, 255, 255),
            open: false,
            problem,
            selected: st.selected.contains(&format!("feed:{}", f.key)),
        }
    };
    let mut items: Vec<FeedItem> = Vec::new();
    for (id, folder) in &all.folders {
        let inside: Vec<&&news_logic::keep::FeedRow> = feeds
            .iter()
            .filter(|f| f.feed.folder.as_deref() == Some(id.as_str()))
            .filter(|f| matches(&f.feed.name) || matches(&folder.name))
            .collect();
        if !search.is_empty() && inside.is_empty() {
            continue;
        }
        let (c, ic, img) = folder_look(folder);
        let n: usize = inside.iter().map(|f| unread_of(&all, &cache, &f.key)).sum();
        let open_now = st.open_folders.contains(id) || !search.is_empty();
        items.push(FeedItem {
            kind: 0,
            id: format!("folder:{id}").into(),
            title: folder.name.clone().into(),
            line: if inside.len() == 1 {
                w("nw_feed_one")
            } else {
                fill("nw_feeds_n", &[&inside.len().to_string()])
            }
            .into(),
            count: if n > 0 {
                n.to_string().into()
            } else {
                SharedString::new()
            },
            letter: SharedString::new(),
            icon: img,
            colour: c,
            icon_colour: ic,
            open: open_now,
            problem: false,
            selected: st.selected.contains(&format!("folder:{id}")),
        });
        if open_now {
            items.extend(inside.into_iter().map(|f| feed_item(f, true)));
        }
    }
    let loose: Vec<FeedItem> = feeds
        .iter()
        .filter(|f| {
            f.feed
                .folder
                .as_deref()
                .is_none_or(|id| all.folder(id).is_none())
        })
        .filter(|f| matches(&f.feed.name))
        .map(|f| feed_item(f, false))
        .collect();
    if !loose.is_empty() {
        items.push(FeedItem {
            kind: 2,
            title: w("nw_not_in_folder").into(),
            ..Default::default()
        });
        items.extend(loose);
    }
    win.set_feed_items(model(items));
}

fn show_saved(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.k.all();
    let zone = tz(phone);
    let now = phone.now();
    win.set_top_title(w("nw_tab_saved").into());
    win.set_search_hint(w("nw_search_saved").into());
    win.set_chips(strings(vec![
        fill("nw_saved_n", &[&all.saved.len().to_string()]),
        fill("nw_liked_n", &[&all.likes.len().to_string()]),
        fill("nw_shared_n", &[&all.shared.len().to_string()]),
    ]));
    let search = st.search.to_lowercase();
    let row = |key: &str, title: &str, feed: Option<&str>, time: i64| {
        let name = feed.map(|f| all.feed_name(f)).unwrap_or_default();
        let mut line = if name.is_empty() {
            lists::time_words(time, now, &zone)
        } else {
            format!("{name} · {}", lists::time_words(time, now, &zone))
        };
        if feed.is_none_or(str::is_empty) {
            line.push_str(&w("nw_from_web"));
        }
        StoryRow {
            id: key.into(),
            title: title.into(),
            line: line.into(),
            summary: SharedString::new(),
            letter: letter(if name.is_empty() { title } else { &name }).into(),
            colour: feed_colour(feed.unwrap_or(key)),
            read: true,
            big: false,
            selected: st.selected.iter().any(|s| s == key),
            ..Default::default()
        }
    };
    let rows: Vec<StoryRow> = match win.get_chip() {
        1 => all
            .likes
            .iter()
            .filter(|(_, l)| search.is_empty() || l.title.to_lowercase().contains(&search))
            .map(|(id, l)| {
                row(
                    news::model::ids::last(id),
                    &l.title,
                    Some(l.feed.as_str()),
                    l.liked_at,
                )
            })
            .collect(),
        2 => {
            let people = people(phone);
            all.shared
                .iter()
                .filter(|(_, s)| search.is_empty() || s.title.to_lowercase().contains(&search))
                .map(|(id, s)| {
                    let who = people
                        .iter()
                        .find(|(p, _)| *p == s.from)
                        .map(|(_, n)| n.clone())
                        .unwrap_or_else(|| w("plenty_share_someone"));
                    let mut line = fill("nw_shared_by", &[&who]);
                    if !s.feed_name.is_empty() {
                        line = format!("{} · {line}", s.feed_name);
                    }
                    line.push_str(&format!(
                        " · {}",
                        lists::time_words(s.shared_at, now, &zone)
                    ));
                    StoryRow {
                        id: news::model::ids::last(id).into(),
                        title: s.title.clone().into(),
                        line: line.into(),
                        letter: letter(if s.feed_name.is_empty() {
                            &who
                        } else {
                            &s.feed_name
                        })
                        .into(),
                        colour: feed_colour(s.feed.as_deref().unwrap_or(&s.from)),
                        read: true,
                        selected: st.selected.iter().any(|x| x == news::model::ids::last(id)),
                        ..Default::default()
                    }
                })
                .collect()
        }
        _ => all
            .saved
            .iter()
            .filter(|(_, s)| {
                // the search reads the kept text too, offline
                search.is_empty()
                    || s.title.to_lowercase().contains(&search)
                    || st.k.file_bytes(&s.text_hash).is_some_and(|b| {
                        String::from_utf8_lossy(&b).to_lowercase().contains(&search)
                    })
            })
            .map(|(id, s)| {
                row(
                    news::model::ids::last(id),
                    &s.title,
                    s.feed.as_deref(),
                    s.saved_at,
                )
            })
            .collect(),
    };
    st.shown = rows.iter().map(|r| r.id.to_string()).collect();
    if rows.is_empty() {
        win.set_empty_line(
            w(match win.get_chip() {
                1 => "nw_liked_empty",
                2 => "nw_shared_empty",
                _ => "nw_saved_empty",
            })
            .into(),
        );
        return;
    }
    let title = if win.get_chip() == 0 {
        w("nw_kept_offline")
    } else {
        String::new()
    };
    win.set_groups(model(vec![StoryGroup {
        title: title.into(),
        rows: model(rows),
    }]));
}

fn show_history(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let all = st.k.all();
    let zone = tz(phone);
    let now = phone.now();
    win.set_top_title(w("nw_tab_history").into());
    win.set_search_hint(w("nw_search_history").into());
    win.set_chips(strings(Vec::new()));
    let search = st.search.to_lowercase();
    let mut opened: Vec<&news::model::Opened> = all
        .history
        .iter()
        .flat_map(|(_, h)| h.opened.iter())
        .filter(|o| search.is_empty() || o.title.to_lowercase().contains(&search))
        .collect();
    opened.sort_by_key(|o| std::cmp::Reverse(o.time));
    if opened.is_empty() {
        win.set_empty_line(w("nw_history_empty").into());
        return;
    }
    let mut out: Vec<(String, Vec<StoryRow>)> = Vec::new();
    for o in opened {
        let label = lists::day_label(o.time, now, &zone);
        let at = jiff::Timestamp::from_millisecond(o.time)
            .map(|t| t.to_zoned(zone.clone()).strftime("%-I:%M %P").to_string())
            .unwrap_or_default();
        let name = all.feed_name(&o.feed);
        let r = StoryRow {
            id: o.key.clone().into(),
            title: o.title.clone().into(),
            line: format!("{name} · {}", fill("nw_read_at", &[&at])).into(),
            summary: SharedString::new(),
            letter: letter(&name).into(),
            colour: feed_colour(&o.feed),
            read: true,
            big: false,
            selected: false,
            ..Default::default()
        };
        match out.last_mut() {
            Some((l, v)) if *l == label => v.push(r),
            _ => out.push((label, vec![r])),
        }
    }
    win.set_groups(model(
        out.into_iter()
            .map(|(t, rows)| StoryGroup {
                title: t.into(),
                rows: model(rows),
            })
            .collect(),
    ));
}

// ---------------------------------------------------------------- checking

/// Checks feeds away from the screen (`asked`: Check now or pull to refresh; `only`: one feed).
pub fn check_now(
    win: &NewsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    asked: bool,
    only: Option<String>,
) {
    if st.checking {
        return;
    }
    let Some(net) = phone.net() else { return };
    st.checking = true;
    if asked {
        say(win, &w("nw_checking"), false);
    }
    std::thread::spawn(move || {
        let done = crate::with_kept(|k, p| {
            let d = fetch::check(k, p, net.as_ref(), asked, only.as_deref());
            fetch::clean_up(k, p);
            d
        })
        .unwrap_or_default();
        later(move |win, st, phone| {
            st.checking = false;
            if asked {
                say(
                    win,
                    &if done.new == 1 {
                        w("nw_checked_new_one")
                    } else if done.new > 1 {
                        fill("nw_checked_new", &[&done.new.to_string()])
                    } else {
                        w("nw_checked_none")
                    },
                    false,
                );
            }
            phone.widgets_changed();
            refresh(win, st, phone);
        });
    });
}

// ---------------------------------------------------------------- a story

/// Opens a story: in the reader, or on its website when Settings › Reading › Open stories in says so.
pub fn open_story(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let all = st.k.all();
    let cache = st.k.cache();
    let Some(c) = story_of(&st.k, &cache, &all, key) else {
        return;
    };
    let open_in = all
        .feed(&c.feed)
        .and_then(|f| f.feed.open_in.clone())
        .unwrap_or_else(|| st.k.settings.text("open_in"));
    if open_in == "website" && c.audio.is_none() {
        if let Some(l) = &c.link {
            act::mark_read(&st.k, phone, std::slice::from_ref(&c.key), true);
            act::opened(&st.k, phone, &c);
            phone.open_link(&plenty_links::clean::clean(l).url);
            refresh(win, st, phone);
            return;
        }
    }
    // beside the list on a tablet or sideways; its own page upright on a phone
    if win.get_screen() == 0 && win.get_list_wide() {
        st.places.clear();
        st.beside = true;
    }
    open(win, st, phone, Place::Story(key.to_string()));
}

fn md_block(b: &plenty_ui::markdown::Block) -> MdBlock {
    use plenty_ui::markdown::{unmark, Block, Marker};
    let styled = |s: &str| slint::StyledText::from_markdown(s).unwrap_or_default();
    let mut m = MdBlock::default();
    match b {
        Block::Heading { level, inline } => {
            m.kind = 0;
            m.level = i32::from(*level);
            m.text = styled(&format!("**{}**", inline.trim()));
            m.plain = unmark(inline).into();
        }
        Block::Paragraph { inline } => {
            m.kind = 1;
            m.text = styled(inline);
            m.plain = unmark(inline).into();
        }
        Block::Item {
            depth,
            marker,
            inline,
        } => {
            m.kind = 2;
            m.depth = i32::from(*depth);
            m.marker = match marker {
                Marker::Number(n) => format!("{n}.").into(),
                _ => "•".into(),
            };
            m.text = styled(inline);
            m.plain = unmark(inline).into();
        }
        Block::Quote { inline } => {
            m.kind = 3;
            m.text = styled(inline);
            m.plain = unmark(inline).into();
        }
        Block::Code { text } => {
            m.kind = 4;
            m.plain = text.as_str().into();
        }
        Block::Rule => m.kind = 5,
        Block::Row { head, cells } => {
            m.kind = 6;
            m.head = *head;
            m.cells = model(
                cells
                    .iter()
                    .map(|c| {
                        if *head {
                            styled(&format!("**{c}**"))
                        } else {
                            styled(c)
                        }
                    })
                    .collect(),
            );
        }
        Block::Picture { alt, .. } => {
            // the picture itself comes later (pics::fetch); until then, or when pictures don't load, its words
            m.kind = 7;
            m.alt = alt.as_str().into();
            m.plain = alt.as_str().into();
        }
    }
    m
}

/// A story's blocks, with its pictures where they're ready (the story's own picture first, unless the story shows
/// it already), and the rest fetched when pictures load for its feed now.
fn story_blocks(st: &Ui, phone: &dyn AppPhone, c: &Cached, md: &str) -> Vec<MdBlock> {
    use plenty_ui::markdown::Block;
    let page = c.link.as_deref();
    let parsed = plenty_ui::markdown::blocks(md);
    let mut srcs: Vec<(usize, String)> = Vec::new();
    let mut blocks: Vec<MdBlock> = Vec::new();
    if let Some(p) = c.picture.as_deref() {
        let top = pics::address(p, page);
        let inside = parsed
            .iter()
            .any(|b| matches!(b, Block::Picture { src, .. } if pics::address(src, page) == top));
        if !inside && c.audio.is_none() {
            srcs.push((0, top));
            blocks.push(MdBlock {
                kind: 7,
                ..Default::default()
            });
        }
    }
    for b in &parsed {
        if let Block::Picture { src, .. } = b {
            srcs.push((blocks.len(), pics::address(src, page)));
        }
        blocks.push(md_block(b));
    }
    let show = pics::allowed(st, phone, &c.feed);
    if show {
        for (i, u) in &srcs {
            if let (Some(img), Some(b)) = (pics::ready(u), blocks.get_mut(*i)) {
                b.picture = img;
                b.has_picture = true;
            }
        }
        let key = c.key.clone();
        let urls = srcs.iter().map(|(_, u)| u.clone()).collect();
        STORY_PICS.with(|s| *s.borrow_mut() = srcs);
        pics::fetch(st, phone, urls, move |win, st, _| {
            story_pictures(win, st, &key)
        });
    } else {
        STORY_PICS.with(|s| s.borrow_mut().clear());
    }
    blocks
}

/// Pictures that came for the story on screen, put in place without moving the page.
fn story_pictures(win: &NewsWindow, st: &Ui, key: &str) {
    if current_story(st).as_deref() != Some(key) {
        return;
    }
    let shown = win.get_st_blocks();
    STORY_PICS.with(|s| {
        for (i, u) in s.borrow().iter() {
            if let (Some(img), Some(mut b)) = (pics::ready(u), slint::Model::row_data(&shown, *i)) {
                if !b.has_picture {
                    b.picture = img;
                    b.has_picture = true;
                    slint::Model::set_row_data(&shown, *i, b);
                }
            }
        }
    });
}

fn action_tabs(liked: bool, saved: bool, podcast: bool) -> Vec<crate::Tab> {
    let t = |label: String, name: &str| crate::Tab {
        label: label.into(),
        icon: icon(name),
        action: false,
    };
    let mut v = vec![
        t(
            w(if liked { "nw_liked" } else { "nw_like" }),
            if liked { "heart-filled" } else { "heart" },
        ),
        t(
            w(if saved { "nw_saved_word" } else { "nw_save" }),
            if saved { "star-filled" } else { "star" },
        ),
    ];
    if podcast {
        v.push(t(w("nw_play_in_music"), "play"));
    } else {
        v.push(t(w("nw_text"), "type"));
        // Read aloud on the bar, a headline feature (it was only in More: the phone check of 18 Dec)
        v.push(t(w("nw_read_aloud"), "speaker"));
    }
    v.push(t(w("nw_website"), "open-elsewhere"));
    v.push(t(w("nw_share"), "share"));
    v
}

/// A story in the reader view (handover 5.16, 5.20, 5.28).
pub fn show_story(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let all = st.k.all();
    let cache = st.k.cache();
    let Some(c) = story_of(&st.k, &cache, &all, key) else {
        crate::back(win, st, phone);
        return;
    };
    if cache.story(key).is_some() && !all.read.is_read(&c.feed, &c.key) {
        act::mark_read(&st.k, phone, std::slice::from_ref(&c.key), true);
    }
    act::opened(&st.k, phone, &c);
    let zone = tz(phone);
    let name = all.feed_name(&c.feed);
    let html = act::story_html(&c);
    let md = plenty_links::readable::markdown(&html);
    let blocks = story_blocks(st, phone, &c, &md);
    let words = plenty_ui::markdown::unmark(&md).split_whitespace().count();
    let minutes = plenty_links::readable::reading_minutes(words);
    let when = jiff::Timestamp::from_millisecond(c.time)
        .map(|t| {
            t.to_zoned(zone.clone())
                .strftime("%A %-d %B, %-I:%M %P")
                .to_string()
        })
        .unwrap_or_default();
    let meta = match &c.author {
        Some(a) if !a.trim().is_empty() => fill("nw_by", &[a.trim(), &when]),
        _ => when,
    };
    win.set_st_feed(
        if name.is_empty() {
            w("app_home_name")
        } else {
            name.clone()
        }
        .into(),
    );
    win.set_st_meta(meta.into());
    win.set_st_title(c.title.clone().into());
    win.set_st_blocks(model(blocks));
    let podcast = c.audio.is_some();
    win.set_st_sub(
        if podcast {
            fill(
                "nw_podcast_line",
                &[&(c.duration.unwrap_or(0) / 60).to_string()],
            )
        } else {
            fill("nw_reader_meta", &[&minutes.to_string()])
        }
        .into(),
    );
    win.set_st_actions(model(action_tabs(
        all.liked(key),
        all.is_saved(key),
        podcast,
    )));
    win.set_st_pill(if podcast { 2 } else { -1 });
    // the card above the story: a podcast's, or Couldn't get the full story
    let no_full = NO_FULL.with(|n| n.borrow().contains(key));
    if podcast {
        win.set_st_card_title(w("nw_play_card").into());
        win.set_st_card_line(SharedString::new());
        win.set_st_card_button(SharedString::new());
    } else if no_full && c.content.is_none() {
        win.set_st_card_title(w("nw_no_full_title").into());
        win.set_st_card_line(w("nw_no_full_text").into());
        win.set_st_card_button(w("nw_read_on_site").into());
    } else {
        win.set_st_card_title(SharedString::new());
        win.set_st_card_line(SharedString::new());
        win.set_st_card_button(SharedString::new());
    }
    apply_reader_look(win, st, phone);
    swipes(win, st);
    win.set_st_start(act::position(&st.k, key) as i32);
    win.set_st_go(win.get_st_go() + 1);
    phone.keep_screen_on(st.k.settings.on("keep_on"));
    // the full story, fetched once away from the screen
    if c.full.is_none()
        && !podcast
        && !no_full
        && cache.story(key).is_some()
        && fetch::wants_full(&st.k, &c.feed)
    {
        if let Some(net) = phone.net() {
            win.set_st_sub(w("nw_getting_full").into());
            let key = key.to_string();
            std::thread::spawn(move || {
                let got =
                    crate::with_kept(|k, _| fetch::full_story(k, net.as_ref(), &key)).flatten();
                later(move |win, st, phone| {
                    if got.is_none() {
                        NO_FULL.with(|n| n.borrow_mut().insert(key.clone()));
                    }
                    if st.places.last() == Some(&Place::Story(key.clone())) {
                        show_story(win, st, phone, &key);
                    }
                });
            });
        }
    }
}

fn apply_reader_look(win: &NewsWindow, st: &Ui, phone: &dyn AppPhone) {
    let s = &st.k.settings;
    let t = plenty_ui::theme::Theme::from(&st.shared.choices, phone.phone_dark());
    // the text size is a percentage (80 to 200); Core's steps run 1 to 5
    let size = match s.num("text_size") {
        n if n < 90 => 1,
        n if n < 105 => 2,
        n if n < 120 => 3,
        n if n < 150 => 4,
        _ => 5,
    };
    let spacing = match s.text("line_spacing").as_str() {
        "tight" => 2,
        "loose" => 4,
        _ => 3,
    };
    let serif = s.text("font") != "sans";
    let look = plenty_ui::reader::look(
        size,
        spacing,
        plenty_ui::reader::ReadTheme::App,
        serif,
        !t.dark,
        t.page,
    );
    win.set_st_scale(look.scale);
    win.set_st_gap(look.gap);
    win.set_st_page(colour(look.page));
    win.set_st_words(colour(look.text));
    win.set_st_quiet(colour(look.quiet));
    win.set_st_serif(look.serif);
    // the Text panel: the nearest of Settings › Reading's sizes, the font, the spacing, Keep the screen on
    let pc = s.num("text_size");
    let at = TEXT_SIZES
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| (**p - pc).abs())
        .map_or(3, |(i, _)| i);
    win.set_rd_size(at as f32);
    win.set_rd_font(FONTS.iter().position(|f| *f == s.text("font")).unwrap_or(0) as i32);
    win.set_rd_spacing(
        SPACINGS
            .iter()
            .position(|l| *l == s.text("line_spacing"))
            .unwrap_or(1) as i32,
    );
    win.set_rd_keep_on(s.on("keep_on"));
}

/// The text sizes Settings › Reading offers, in per cent (the Text panel's slider has the same list).
const TEXT_SIZES: [i64; 7] = [80, 90, 100, 110, 125, 150, 200];
/// The fonts, in the Text panel's order.
const FONTS: [&str; 2] = ["serif", "sans"];
/// The line spacings, in the Text panel's order.
const SPACINGS: [&str; 3] = ["tight", "normal", "loose"];

/// The Text panel changed (the same as Settings › Reading; it applies to every story).
pub fn reader_look(
    win: &NewsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    size: f32,
    font: i32,
    spacing: i32,
    keep_on: bool,
) {
    let pick = |i: f32| (i.round().max(0.0) as usize).min(TEXT_SIZES.len() - 1);
    let s = &mut st.k.settings;
    let pc = TEXT_SIZES.get(pick(size)).copied().unwrap_or(110);
    s.set("text_size", serde_json::json!(pc));
    s.set(
        "font",
        serde_json::json!(FONTS.get(font.max(0) as usize).unwrap_or(&"serif")),
    );
    s.set(
        "line_spacing",
        serde_json::json!(SPACINGS.get(spacing.max(0) as usize).unwrap_or(&"normal")),
    );
    s.set("keep_on", serde_json::json!(keep_on));
    let _ = st.k.save();
    phone.keep_screen_on(keep_on);
    apply_reader_look(win, st, phone);
}

fn current_story(st: &Ui) -> Option<String> {
    match st.places.last() {
        Some(Place::Story(k)) => Some(k.clone()),
        _ => None,
    }
}

/// The story's action bar: Like · Save · Text (or Play in Music) · Website · Share.
pub fn story_action(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, i: i32) {
    let Some(key) = current_story(st) else { return };
    let all = st.k.all();
    let cache = st.k.cache();
    let Some(c) = story_of(&st.k, &cache, &all, &key) else {
        return;
    };
    match i {
        0 => {
            act::set_like(&st.k, phone, &key, !all.liked(&key));
            show_story_bar(win, st, &key, c.audio.is_some());
        }
        1 => {
            act::set_saved(&st.k, phone, &key, !all.is_saved(&key));
            show_story_bar(win, st, &key, c.audio.is_some());
        }
        2 if c.audio.is_some() => {
            if let Some(a) = &c.audio {
                phone.play_audio(a, &c.title);
            }
        }
        2 => win.set_dialog(14),
        // a story's bar has Read aloud fourth (a podcast's has Play in Music third and no Read aloud)
        3 if c.audio.is_none() => read_aloud(win, st, phone, &key),
        3 => open_story_site(phone, &c),
        4 if c.audio.is_none() => open_story_site(phone, &c),
        _ => share_story(phone, &c),
    }
}

fn show_story_bar(win: &NewsWindow, st: &Ui, key: &str, podcast: bool) {
    let all = st.k.all();
    win.set_st_actions(model(action_tabs(
        all.liked(key),
        all.is_saved(key),
        podcast,
    )));
}

fn open_story_site(phone: &dyn AppPhone, c: &Cached) {
    if let Some(l) = &c.link {
        phone.open_link(&plenty_links::clean::clean(l).url);
    }
}

fn share_story(phone: &dyn AppPhone, c: &Cached) {
    if let Some(l) = &c.link {
        // links are always shared clean
        phone.share_text(&c.title, &plenty_links::clean::clean(l).url);
    }
}

/// The card's button on a story: Read it on the website.
pub fn story_card(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = win;
    let Some(key) = current_story(st) else { return };
    let all = st.k.all();
    if let Some(l) = story_of(&st.k, &st.k.cache(), &all, &key).and_then(|c| c.link) {
        phone.open_link(&plenty_links::clean::clean(&l).url);
    }
}

fn read_aloud(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let all = st.k.all();
    let Some(c) = story_of(&st.k, &st.k.cache(), &all, key) else {
        return;
    };
    let md = plenty_links::readable::markdown(&act::story_html(&c));
    let mut lines = vec![c.title.clone()];
    lines.extend(
        plenty_ui::markdown::blocks(&md)
            .iter()
            .filter(|b| !matches!(b, plenty_ui::markdown::Block::Picture { .. }))
            .map(|b| md_block(b).plain.to_string())
            .filter(|l| !l.trim().is_empty()),
    );
    if phone.speak(&c.title, &lines) {
        win.set_st_speaking(true);
    }
}

// ---------------------------------------------------------------- swipes, pulling and scrolling past

/// What swiping does now (Settings › Reading; Accessibility › No swiping wins), and Mark as read when I scroll past.
pub fn swipes(win: &NewsWindow, st: &Ui) {
    let s = &st.k.settings;
    let on = !st.shared.choices.no_swiping;
    let word = |key: &str| match s.text(key).as_str() {
        "read" => w("nw_mark_read"),
        "save" => w("nw_save"),
        "like" => w("nw_like"),
        _ => String::new(),
    };
    win.set_swipes(on);
    win.set_swipe_right_word(word("swipe_right").into());
    win.set_swipe_left_word(word("swipe_left").into());
    win.set_read_on_scroll(s.on("read_on_scroll"));
    win.set_st_swipe_on(on && s.on("swipe_next"));
}

/// A row swiped right or left: Mark as read (or unread again), Save or Like, as Settings › Reading says.
pub fn story_swiped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str, right: bool) {
    let what =
        st.k.settings
            .text(if right { "swipe_right" } else { "swipe_left" });
    let all = st.k.all();
    let cache = st.k.cache();
    let Some(c) = story_of(&st.k, &cache, &all, id) else {
        return;
    };
    let said = match what.as_str() {
        "read" => {
            let read = all.read.is_read(&c.feed, id);
            act::mark_read(&st.k, phone, &[id.to_string()], !read);
            if read {
                "nw_swiped_unread"
            } else {
                "nw_swiped_read"
            }
        }
        "save" => {
            let on = !all.is_saved(id);
            act::set_saved(&st.k, phone, id, on);
            if on {
                "nw_swiped_saved"
            } else {
                "nw_swiped_unsaved"
            }
        }
        "like" => {
            let on = !all.liked(id);
            act::set_like(&st.k, phone, id, on);
            if on {
                "nw_swiped_liked"
            } else {
                "nw_swiped_unliked"
            }
        }
        _ => return,
    };
    say(win, &w(said), false);
    phone.widgets_changed();
    refresh(win, st, phone);
}

/// A story scrolled past the top of the list (Mark as read when I scroll past): read now, dimmed where it is, and
/// the list isn't drawn again under the finger.
pub fn story_passed(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if !st.k.settings.on("read_on_scroll") {
        return;
    }
    let cache = st.k.cache();
    let Some(c) = cache.story(id) else { return };
    if st.k.all().read.is_read(&c.feed, id) {
        return;
    }
    act::mark_read(&st.k, phone, &[id.to_string()], true);
    let groups = if st.places.is_empty() {
        win.get_groups()
    } else {
        win.get_pg_groups()
    };
    for g in slint::Model::iter(&groups) {
        for i in 0..slint::Model::row_count(&g.rows) {
            if let Some(mut r) = slint::Model::row_data(&g.rows, i) {
                if r.id == id {
                    r.read = true;
                    slint::Model::set_row_data(&g.rows, i, r);
                }
            }
        }
    }
    phone.widgets_changed();
}

/// Pulled down at the top of Today: a check now, still never one website more than once in 15 minutes.
pub fn pulled(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    check_now(win, st, phone, true, None);
}

/// Swiped sideways in a story: the next (1) or previous (-1) story in the list it was opened from.
pub fn story_step(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, by: i32) {
    let Some(key) = current_story(st) else { return };
    let Some(at) = st.shown.iter().position(|k| *k == key) else {
        return;
    };
    let next = if by > 0 {
        at.checked_add(1)
    } else {
        at.checked_sub(1)
    };
    let Some(next) = next.and_then(|i| st.shown.get(i)).cloned() else {
        say(
            win,
            &w(if by > 0 {
                "nw_no_next_story"
            } else {
                "nw_no_previous_story"
            }),
            false,
        );
        return;
    };
    phone.stop_speaking();
    win.set_st_speaking(false);
    st.places.pop();
    open(win, st, phone, Place::Story(next));
}

// ---------------------------------------------------------------- a feed's screen

/// "About 3 posts a day", with the small numbers in words that read right.
fn posts_a_day(per_day: f64) -> String {
    match per_day.round() as i64 {
        0 => w("nw_about_a_day_few"),
        1 => w("nw_about_a_day_one"),
        n => fill("nw_about_a_day", &[&n.to_string()]),
    }
}

/// A feed's own screen (handover 5.5): its stories under day labels.
pub fn show_feed(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let all = st.k.all();
    let cache = st.k.cache();
    let Some(f) = all.feed(key) else {
        crate::back(win, st, phone);
        return;
    };
    let zone = tz(phone);
    let now = phone.now();
    win.set_pg_title(f.feed.name.clone().into());
    let per_day = cache.info.get(key).map(|i| i.per_day).unwrap_or(0.0);
    let (checked, _) = feed_line(&cache, key, &f.feed.url, now, &zone);
    win.set_pg_subtitle(
        match per_day.round() as i64 {
            0 => fill("nw_feed_line_few", &[&checked]),
            1 => fill("nw_feed_line_one", &[&checked]),
            n => fill("nw_feed_line", &[&n.to_string(), &checked]),
        }
        .into(),
    );
    win.set_pg_has_more(true);
    win.set_pg_has_check(true);
    win.set_pg_has_text(false);
    win.set_pg_main(SharedString::new());
    win.set_pg_items(model(Vec::new()));
    let stories: Vec<news::lists::Story> = all
        .stories(&cache)
        .into_iter()
        .filter(|s| s.feed == key)
        .collect();
    let mut rows: Vec<lists::Row> = stories
        .into_iter()
        .map(|s| lists::Row {
            story: s,
            also_in: Vec::new(),
        })
        .collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.story.time));
    st.shown = rows.iter().map(|r| r.story.key.clone()).collect();
    win.set_pg_groups(model(groups(st, phone, &all, &rows)));
}

// ---------------------------------------------------------------- pages

fn item(kind: i32, id: &str, title: &str, line: &str) -> PageItem {
    PageItem {
        kind,
        id: id.into(),
        title: title.into(),
        line: line.into(),
        value: SharedString::new(),
        button: SharedString::new(),
        on: false,
    }
}

/// One of the app's own pages.
pub fn show_page(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    win.set_pg_has_more(false);
    win.set_pg_has_check(false);
    win.set_pg_has_text(false);
    win.set_pg_subtitle(SharedString::new());
    win.set_pg_main(SharedString::new());
    win.set_pg_groups(model(Vec::new()));
    let all = st.k.all();
    let mut items: Vec<PageItem> = Vec::new();
    match id {
        "add" | "youtube" => {
            let yt = id == "youtube";
            win.set_pg_title(
                w(if yt {
                    "nw_youtube_podcast"
                } else {
                    "nw_add_feed"
                })
                .into(),
            );
            win.set_pg_has_text(true);
            win.set_pg_text_label(w(if yt { "nw_yt_box" } else { "nw_add_box" }).into());
            win.set_pg_main(
                if st.adding.busy {
                    w("nw_looking")
                } else {
                    w(if yt {
                        "nw_find_the_feed"
                    } else {
                        "nw_find_feeds"
                    })
                }
                .into(),
            );
            items.push(item(7, "paste", &w("nw_paste"), ""));
            if yt {
                items.push(item(3, "", &w("nw_yt_card"), ""));
            } else {
                items.push(item(7, "scan", &w("nw_scan_qr"), ""));
                items.push(item(2, "", &w("nw_find_line"), ""));
                // typing a name looks only at your own feeds and the bundles
                let t = st.adding.text.trim().to_lowercase();
                if !t.is_empty() && !news::find::looks_like_address(&t) {
                    for f in all
                        .feeds
                        .iter()
                        .filter(|f| f.feed.name.to_lowercase().contains(&t))
                    {
                        items.push(item(
                            1,
                            &format!("feed:{}", f.key),
                            &f.feed.name,
                            &news::check::short_address(&f.feed.url),
                        ));
                    }
                }
                items.push(item(0, "", &w("nw_bundles_title"), ""));
                for b in news::bundles::all() {
                    if !t.is_empty()
                        && !news::find::looks_like_address(&t)
                        && !b.name.to_lowercase().contains(&t)
                    {
                        continue;
                    }
                    items.push(item(
                        1,
                        &format!("bundle:{}", b.key),
                        &b.name,
                        &news::bundles::feeds_words(b.feeds.len()),
                    ));
                }
                items.push(item(0, "", &w("nw_other_ways"), ""));
                items.push(item(1, "opml", &w("nw_bring_in_other"), ""));
                items.push(item(1, "youtube", &w("nw_youtube_podcast"), ""));
                items.push(item(1, "byhand", &w("nw_by_hand"), &w("nw_by_hand_line")));
            }
        }
        "several" => {
            win.set_pg_title(
                fill("nw_several_title", &[&st.adding.found.len().to_string()]).into(),
            );
            items.push(item(2, "", &w("nw_several_line"), ""));
            for (i, (u, t)) in st.adding.found.iter().enumerate() {
                let mut it = item(
                    8,
                    &format!("pick:{i}"),
                    if t.is_empty() { u } else { t },
                    "",
                );
                it.on = i == st.adding.chosen;
                items.push(it);
            }
            win.set_pg_main(w("nw_look_at").into());
        }
        "preview" => {
            let Some((url, f)) = st.adding.preview.clone() else {
                crate::back(win, st, phone);
                return;
            };
            win.set_pg_title(f.title.clone().into());
            win.set_pg_subtitle(
                f.site
                    .clone()
                    .map(|s| news::check::short_address(&s))
                    .unwrap_or_default()
                    .into(),
            );
            let unlocked = url.to_ascii_lowercase().starts_with("http://");
            if unlocked {
                items.push(item(3, "", &w("nw_unlocked_title"), &w("nw_unlocked_text")));
            }
            items.push(item(1, "", &f.title, &posts_a_day(f.per_day())));
            items.push(item(0, "", &w("nw_latest"), ""));
            let zone = tz(phone);
            for i in f.items.iter().take(3) {
                let when = i
                    .published
                    .map(|t| lists::time_words(t, phone.now(), &zone))
                    .unwrap_or_default();
                let mut it = item(6, "", &i.title, &when);
                it.value = letter(&f.title).into();
                items.push(it);
            }
            items.push(item(0, "", &w("nw_before_subscribe"), ""));
            let folder_name = st
                .adding
                .folder
                .as_deref()
                .and_then(|id| all.folder(id))
                .map(|f| f.name.clone())
                .unwrap_or_else(|| w("nw_none"));
            let mut fr = item(1, "pv_folder", &w("nw_folder"), "");
            fr.value = folder_name.into();
            items.push(fr);
            let mut full = item(9, "pv_full", &w("nw_get_full"), &w("nw_get_full_line"));
            full.on = st.adding.full;
            items.push(full);
            if unlocked {
                items.push(item(2, "", &w("nw_unlocked_after"), ""));
            }
            win.set_pg_main(
                w(if unlocked {
                    "nw_subscribe_anyway"
                } else {
                    "nw_subscribe"
                })
                .into(),
            );
        }
        b if b.starts_with("bundle:") => {
            let Some(bundle) = news::bundles::by_key(b.trim_start_matches("bundle:")) else {
                crate::back(win, st, phone);
                return;
            };
            if st.adding.ticks.len() != bundle.feeds.len() {
                st.adding.ticks = vec![true; bundle.feeds.len()];
            }
            win.set_pg_title(bundle.name.clone().into());
            win.set_pg_subtitle(
                fill(
                    "nw_bundle_line",
                    &[
                        &news::bundles::feeds_words(bundle.feeds.len()),
                        &news::bundles::checked(),
                    ],
                )
                .into(),
            );
            items.push(item(2, "", &w("nw_bundle_untick"), ""));
            // feeds over plain http: the same warning a single feed's preview gives, and a mark on each
            let unlocked = |u: &str| u.to_ascii_lowercase().starts_with("http://");
            let n_unlocked = bundle.feeds.iter().filter(|f| unlocked(&f.url)).count();
            if n_unlocked > 0 {
                let title = if n_unlocked == 1 {
                    w("nw_bundle_unlocked_one")
                } else {
                    fill("nw_bundle_unlocked_many", &[&n_unlocked.to_string()])
                };
                items.push(item(3, "", &title, &w("nw_unlocked_text")));
            }
            for (i, f) in bundle.feeds.iter().enumerate() {
                let address = news::check::short_address(&f.url);
                let line = if unlocked(&f.url) {
                    format!("{} · {address}", w("nw_not_locked"))
                } else {
                    address
                };
                let mut it = item(9, &format!("tick:{i}"), &f.name, &line);
                it.on = st.adding.ticks.get(i).copied().unwrap_or(true);
                items.push(it);
            }
            let n = st.adding.ticks.iter().filter(|t| **t).count();
            win.set_pg_main(fill("nw_subscribe_n", &[&n.to_string()]).into());
        }
        "problems" => {
            win.set_pg_title(w("nw_problems_title").into());
            let cache = st.k.cache();
            let zone = tz(phone);
            for (key, p) in problems(&all, &cache) {
                let name = all.feed_name(&key);
                let since = match &p {
                    FeedProblem::Down { since } => lists::time_words(*since, phone.now(), &zone),
                    _ => String::new(),
                };
                let mut it = item(
                    3,
                    &format!("problem:{key}"),
                    &format!("{name}: {}", p.title(&since)),
                    &p.detail(),
                );
                it.button = w(match p {
                    FeedProblem::Moved { .. } => "nw_use_new",
                    FeedProblem::NotAFeed => "nw_find_on_site",
                    FeedProblem::Login => "nw_change_feed",
                    _ => "nw_try_again",
                })
                .into();
                if matches!(p, FeedProblem::NotAFeed) {
                    it.value = w("nw_unsubscribe").into();
                }
                items.push(it);
            }
        }
        "hidden" => {
            win.set_pg_title(w("nw_hidden_today").into());
            let cache = st.k.cache();
            let stories = all.stories(&cache);
            let words = st.k.settings.words("hidden_words");
            for (s, word) in lists::hidden_today(&stories, &words) {
                let mut it = item(
                    6,
                    &s.key,
                    &s.title,
                    &format!(
                        "{} · {}",
                        all.feed_name(&s.feed),
                        fill("nw_hidden_by", &[word])
                    ),
                );
                it.value = letter(&all.feed_name(&s.feed)).into();
                items.push(it);
            }
            if items.is_empty() {
                items.push(item(2, "", &w("nw_hidden_none"), ""));
            }
        }
        "shared" => {
            let Some((text, subject)) = st.adding.shared.clone() else {
                crate::back(win, st, phone);
                return;
            };
            win.set_pg_title(w("nw_shared_to").into());
            let url = plenty_web::find_url(&text).unwrap_or_else(|| text.clone());
            items.push(item(
                1,
                "",
                &subject.unwrap_or_else(|| news::check::short_address(&url)),
                &news::check::short_address(&url),
            ));
            let mut a = item(8, "share_save", &w("nw_save_later"), "");
            a.on = st.adding.shared_choice == 0;
            items.push(a);
            items.push(item(2, "", &w("nw_save_later_line"), ""));
            let mut b = item(8, "share_follow", &w("nw_follow_site"), "");
            b.on = st.adding.shared_choice == 1;
            items.push(b);
            items.push(item(2, "", &w("nw_follow_site_line"), ""));
            win.set_pg_main(
                w(if st.adding.shared_choice == 0 {
                    "nw_save_later"
                } else {
                    "nw_find_its_feed"
                })
                .into(),
            );
        }
        _ => {}
    }
    win.set_pg_items(model(items));
}

/// A row on a page.
pub fn page_tapped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        "paste" => {
            if let Some(t) = phone.paste_text() {
                st.adding.text = t.trim().to_string();
                win.set_pg_text(st.adding.text.clone().into());
                win.set_pg_focus(win.get_pg_focus() + 1);
            }
        }
        "scan" => phone.scan_code(
            &w("nw_scan_qr"),
            Box::new(|code| {
                let Some(code) = code else { return };
                later(move |win, st, phone| {
                    if code.trim_start().starts_with(news::share::PREFIX) {
                        take_shared_text(win, st, phone, &code);
                    } else {
                        st.adding.text = code;
                        page_main(win, st, phone);
                    }
                });
            }),
        ),
        "opml" => {
            crate::settings::data_action(win, st, phone, "nw_in_opml");
        }
        "youtube" => {
            st.adding.text.clear();
            win.set_pg_text(SharedString::new());
            open(win, st, phone, Place::Page("youtube".into()));
        }
        "byhand" => crate::forms::open_by_hand(win, st, phone),
        "pv_folder" => choose_folder(win, st, "pv_folder"),
        "pv_full" => {
            st.adding.full = !st.adding.full;
            show_page(win, st, phone, "preview");
        }
        "share_save" | "share_follow" => {
            st.adding.shared_choice = usize::from(id == "share_follow");
            show_page(win, st, phone, "shared");
        }
        p if p.starts_with("pick:") => {
            st.adding.chosen = p.trim_start_matches("pick:").parse().unwrap_or(0);
            show_page(win, st, phone, "several");
        }
        t if t.starts_with("tick:") => {
            let i: usize = t.trim_start_matches("tick:").parse().unwrap_or(0);
            if let Some(x) = st.adding.ticks.get_mut(i) {
                *x = !*x;
            }
            if let Some(Place::Page(b)) = st.places.last().cloned() {
                show_page(win, st, phone, &b);
            }
        }
        b if b.starts_with("bundle:") => {
            st.adding.ticks.clear();
            open(win, st, phone, Place::Page(b.to_string()));
        }
        f if f.starts_with("feed:") => open(
            win,
            st,
            phone,
            Place::Feed(f.trim_start_matches("feed:").to_string()),
        ),
        key if !key.is_empty() => open_story(win, st, phone, key),
        _ => {}
    }
}

/// A card's button on a page (Feeds with problems), or the feed screen's Check now.
pub fn page_button(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if id == "check" {
        if let Some(Place::Feed(key)) = st.places.last().cloned() {
            check_now(win, st, phone, true, Some(key));
        }
        return;
    }
    let (second, id) = match id.strip_prefix("2:") {
        Some(rest) => (true, rest),
        None => (false, id),
    };
    let Some(key) = id.strip_prefix("problem:") else {
        return;
    };
    let cache = st.k.cache();
    let p = cache.checks.get(key).and_then(|s| s.problem.clone());
    match (second, p) {
        (true, _) => unsubscribe(win, st, phone, &[key.to_string()]),
        (false, Some(FeedProblem::Moved { to })) => {
            act::change_feed(&st.k, phone, key, |f| f.url = to.clone());
            st.k.change_cache(|c| {
                if let Some(s) = c.checks.get_mut(key) {
                    s.problem = None;
                }
            });
            show_page(win, st, phone, "problems");
        }
        (false, Some(FeedProblem::NotAFeed)) => {
            let site =
                st.k.all()
                    .feed(key)
                    .map(|f| f.feed.site.clone().unwrap_or_else(|| f.feed.url.clone()));
            st.adding = Adding {
                text: site.unwrap_or_default(),
                ..Default::default()
            };
            win.set_pg_text(st.adding.text.clone().into());
            open(win, st, phone, Place::Page("add".into()));
        }
        (false, Some(FeedProblem::Login)) => crate::forms::open_change_feed(win, st, phone, key),
        _ => check_now(win, st, phone, true, Some(key.to_string())),
    }
}

/// A page's pinned button.
pub fn page_main(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(Place::Page(id)) = st.places.last().cloned() else {
        return;
    };
    match id.as_str() {
        "add" | "youtube" => {
            let t = st.adding.text.clone();
            find_feeds(win, st, phone, &t, false);
        }
        "several" => {
            let Some((u, _)) = st.adding.found.get(st.adding.chosen).cloned() else {
                return;
            };
            find_feeds(win, st, phone, &u, false);
        }
        "preview" => {
            let Some((url, f)) = st.adding.preview.clone() else {
                return;
            };
            let _ = st.me(phone);
            let folder = st.adding.folder.clone();
            match act::subscribe(
                &mut st.k,
                phone,
                &url,
                &f.title,
                folder.as_deref(),
                st.adding.full,
                false,
            ) {
                Ok(key) => {
                    act::change_feed(&st.k, phone, &key, |x| x.site = f.site.clone());
                    // the stories the preview fetched go straight into the cache
                    let now = phone.now();
                    let stories = fetch::stories_of(&key, &f, now);
                    st.k.change_cache(|c| {
                        for s in stories {
                            if !c.stories.iter().any(|x| x.key == s.key) {
                                c.stories.push(s);
                            }
                        }
                    });
                    say(win, &fill("nw_subscribed", &[&f.title]), false);
                }
                Err(_) => say(win, &fill("nw_already", &[&f.title]), false),
            }
            st.adding = Adding::default();
            st.places.retain(|p| !matches!(p, Place::Page(_)));
            win.set_tab(1);
            show_place(win, st, phone);
        }
        b if b.starts_with("bundle:") => {
            let Some(bundle) = news::bundles::by_key(b.trim_start_matches("bundle:")) else {
                return;
            };
            let _ = st.me(phone);
            let ticks = st.adding.ticks.clone();
            let got = data::add_bundle(&mut st.k, phone, &prefix(phone), &bundle, &ticks);
            say(win, &got.words(), false);
            st.adding = Adding::default();
            st.places.retain(|p| !matches!(p, Place::Page(_)));
            win.set_tab(1);
            show_place(win, st, phone);
            check_now(win, st, phone, true, None);
        }
        "shared" => {
            let Some((text, subject)) = st.adding.shared.clone() else {
                return;
            };
            let url = plenty_web::find_url(&text).unwrap_or_else(|| text.clone());
            if st.adding.shared_choice == 1 {
                st.adding.text = url.clone();
                find_feeds(win, st, phone, &url, false);
                return;
            }
            save_shared_page(win, phone, &url, subject.unwrap_or_default());
        }
        _ => {}
    }
}

fn save_shared_page(win: &NewsWindow, phone: &dyn AppPhone, url: &str, title: String) {
    let Some(net) = phone.net() else { return };
    let url = url.to_string();
    say(win, &w("nw_getting_full"), false);
    std::thread::spawn(move || {
        let got = fetch::get(
            net.as_ref(),
            &url,
            fetch::PAGE_BYTES,
            false,
            false,
            &[("User-Agent", fetch::USER_AGENT)],
        )
        .filter(|(r, _)| (200..300).contains(&r.status))
        .and_then(|(r, at)| {
            plenty_links::readable::copy(&at, &plenty_web::page_text(&r.body, &r.content_type))
        });
        later(move |win, st, phone| {
            let _ = st.me(phone);
            let (t, html) = match got {
                Some(c) => (
                    if title.is_empty() {
                        c.title.clone()
                    } else {
                        title
                    },
                    plenty_links::pixels::drop_pixels(&c.html),
                ),
                None => (title, String::new()),
            };
            act::save_page(&st.k, phone, &url, &t, &html);
            say(win, &w("nw_saved_page"), false);
            st.adding = Adding::default();
            st.places.retain(|p| !matches!(p, Place::Page(_)));
            win.set_tab(2);
            win.set_chip(0);
            show_place(win, st, phone);
        });
    });
}

/// Finds feeds at an address (Add a feed's Find feeds), away from the screen.
pub fn find_feeds(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, address: &str, typed: bool) {
    let address = address.trim().to_string();
    if address.is_empty() || st.adding.busy {
        return;
    }
    if address.starts_with(news::share::PREFIX) {
        take_shared_text(win, st, phone, &address);
        return;
    }
    let Some(net) = phone.net() else { return };
    st.adding.busy = true;
    if let Some(Place::Page(id)) = st.places.last().cloned() {
        show_page(win, st, phone, &id);
    }
    let unlocked_on = st.k.settings.on("online_unlocked") || typed;
    std::thread::spawn(move || {
        let found = fetch::find(net.as_ref(), &address, typed, unlocked_on);
        later(move |win, st, phone| {
            st.adding.busy = false;
            match found {
                fetch::Found::Feed(url, f) => {
                    st.adding.preview = Some((url, *f));
                    st.adding.full = false;
                    open(win, st, phone, Place::Page("preview".into()));
                }
                fetch::Found::Several(list) => {
                    st.adding.found = list;
                    st.adding.chosen = 0;
                    open(win, st, phone, Place::Page("several".into()));
                }
                fetch::Found::Nothing(why) => {
                    if let Some(Place::Page(id)) = st.places.last().cloned() {
                        show_page(win, st, phone, &id);
                    }
                    // what to do next, not only a passing message (the phone check of 18 Dec)
                    crate::ask(
                        win,
                        st,
                        "by_hand",
                        &w("nw_no_feed_title"),
                        &why,
                        &w("nw_by_hand"),
                        &w("cancel"),
                        false,
                    );
                }
            }
        });
    });
}

fn take_shared_text(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let _ = st.me(phone);
    match data::take_shared(&mut st.k, phone, &prefix(phone), text) {
        Some(b) => {
            say(win, &b.words(), false);
            st.places.clear();
            st.over_settings = false;
            win.set_screen(0);
            win.set_tab(1);
            refresh(win, st, phone);
            check_now(win, st, phone, true, None);
        }
        None => say(win, &w("nw_find_nothing"), false),
    }
}

// ---------------------------------------------------------------- taps on the tabs

/// The main action: Mark all as read on Today, Add a feed elsewhere (and on Today when it's empty).
pub fn add_tapped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if win.get_tab() == 0 && !st.k.all().feeds.is_empty() {
        let keys: Vec<String> = st
            .shown
            .iter()
            .filter(|k| !st.k.all().read.is_read(&feed_of(st, k), k))
            .cloned()
            .collect();
        let marked = act::mark_all(&st.k, phone, &keys);
        let n = marked.0.len();
        st.undo = Some(Undo::Marked(marked));
        refresh(win, st, phone);
        say(win, &fill("nw_marked_n", &[&n.to_string()]), true);
        return;
    }
    st.adding = Adding::default();
    win.set_pg_text(SharedString::new());
    open(win, st, phone, Place::Page("add".into()));
}

fn feed_of(st: &Ui, key: &str) -> String {
    st.k.cache()
        .story(key)
        .map(|c| c.feed.clone())
        .unwrap_or_default()
}

/// The problem card's See it.
pub fn card_button(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    open(win, st, phone, Place::Page("problems".into()));
}

/// A story tapped: opened, or (while selecting) selected.
pub fn story_tapped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if win.get_selecting() {
        toggle_selected(win, st, phone, id);
        return;
    }
    open_story(win, st, phone, id);
}

/// A story held: selecting starts.
pub fn story_held(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    win.set_selecting_feeds(false);
    toggle_selected(win, st, phone, id);
}

fn toggle_selected(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if let Some(i) = st.selected.iter().position(|s| s == id) {
        st.selected.remove(i);
    } else {
        st.selected.push(id.to_string());
    }
    win.set_selecting(!st.selected.is_empty());
    win.set_select_count(fill("nw_selected_n", &[&st.selected.len().to_string()]).into());
    refresh(win, st, phone);
}

/// A folder or feed tapped on Feeds: a folder opens or closes, a feed opens its own screen.
pub fn feed_tapped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if win.get_selecting() {
        toggle_selected(win, st, phone, id);
        return;
    }
    if let Some(f) = id.strip_prefix("folder:") {
        if !st.open_folders.remove(f) {
            st.open_folders.insert(f.to_string());
        }
        show_tabs(win, st, phone);
    } else if let Some(key) = id.strip_prefix("feed:") {
        open(win, st, phone, Place::Feed(key.to_string()));
    }
}

/// A folder or feed held: selecting feeds and folders starts.
pub fn feed_held(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    win.set_selecting_feeds(true);
    toggle_selected(win, st, phone, id);
}

fn selected_feeds(st: &Ui) -> Vec<String> {
    st.selected
        .iter()
        .filter_map(|s| s.strip_prefix("feed:"))
        .map(str::to_string)
        .collect()
}

fn selected_folders(st: &Ui) -> Vec<String> {
    st.selected
        .iter()
        .filter_map(|s| s.strip_prefix("folder:"))
        .map(str::to_string)
        .collect()
}

/// The selecting bar's actions.
pub fn select_action(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    let picked = st.selected.clone();
    match what {
        "read" => {
            act::mark_read(&st.k, phone, &picked, true);
            done_selecting(win, st, phone);
        }
        "save" => {
            for k in &picked {
                act::set_saved(&st.k, phone, k, true);
            }
            done_selecting(win, st, phone);
        }
        "like" => {
            for k in &picked {
                act::set_like(&st.k, phone, k, true);
            }
            done_selecting(win, st, phone);
        }
        "move" => choose_folder(win, st, "move"),
        "check" => {
            let feeds = selected_feeds(st);
            done_selecting(win, st, phone);
            for f in feeds {
                check_now(win, st, phone, true, Some(f));
            }
        }
        "hide" => {
            for f in selected_feeds(st) {
                act::change_feed(&st.k, phone, &f, |x| {
                    x.hidden_from_today = !x.hidden_from_today
                });
            }
            done_selecting(win, st, phone);
        }
        _ => {
            let mut rows: Vec<(&str, String, bool, bool)> = Vec::new();
            if win.get_selecting_feeds() {
                rows.push(("share_selected", w("nw_share"), false, false));
                let folders = selected_folders(st);
                if folders.len() == 1 {
                    rows.push(("change_folder", w("nw_change_folder"), false, false));
                    rows.push(("folder_earlier", w("nw_move_earlier"), false, false));
                    rows.push(("folder_later", w("nw_move_later"), false, false));
                }
                if !selected_feeds(st).is_empty() {
                    rows.push(("unsubscribe_selected", w("nw_unsubscribe"), false, true));
                }
                if !folders.is_empty() {
                    rows.push(("delete_folders", w("nw_delete_folder"), false, true));
                }
            } else {
                rows.push(("select_all", w("nw_select_all"), false, false));
                if picked.len() == 1 {
                    rows.push(("above", w("nw_mark_above"), false, false));
                    rows.push(("open_site", w("nw_open_website"), false, false));
                }
                rows.push(("share_story", w("nw_share"), false, false));
            }
            menu(win, st, rows, true);
        }
    }
}

fn done_selecting(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.selected.clear();
    win.set_selecting(false);
    refresh(win, st, phone);
}

/// Folders to choose from (Move to folder, the preview's Folder): the answer goes to [`chose_own`].
pub fn choose_folder(win: &NewsWindow, st: &mut Ui, about: &str) {
    let all = st.k.all();
    let mut options = vec![w("nw_not_in_folder")];
    options.extend(all.folders.iter().map(|(_, f)| f.name.clone()));
    options.push(w("nw_new_folder"));
    choose(win, st, about, &w("nw_move_to_folder"), options, 0);
}

/// A choice made from [`crate::choose`].
pub fn chose_own(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let about = st.asking.clone();
    let all = st.k.all();
    match about.as_str() {
        "move" | "pv_folder" | "fm_folder" => {
            let folder: Option<String> = match i {
                0 => None,
                n if n <= all.folders.len() => all.folders.get(n - 1).map(|(id, _)| id.clone()),
                _ if about == "fm_folder" => return,
                _ => {
                    // New folder: made first, then used
                    crate::forms::open_new_folder(win, st, phone, Some(about.clone()));
                    return;
                }
            };
            match about.as_str() {
                "move" => {
                    let feeds = selected_feeds(st);
                    act::move_feeds(&st.k, phone, &feeds, folder.as_deref());
                    done_selecting(win, st, phone);
                }
                "pv_folder" => {
                    st.adding.folder = folder;
                    show_page(win, st, phone, "preview");
                }
                _ => crate::forms::folder_chosen(win, st, folder),
            }
        }
        "fm_pictures" | "fm_open_in" => {
            crate::forms::chose_field(win, st, about.trim_start_matches("fm_"), i);
        }
        "share_person" => {
            let me = crate::joined(phone).map(|(id, _)| id).unwrap_or_default();
            let chosen = people(phone).into_iter().filter(|(p, _)| *p != me).nth(i);
            let key = current_story(st);
            let cache = st.k.cache();
            if let (Some((to, name)), Some(key)) = (chosen, key) {
                if let Some(c) = story_of(&st.k, &cache, &all, &key) {
                    if act::share_story(&st.k, phone, &key, &to, &c) {
                        say(win, &fill("nw_shared_with", &[&name]), false);
                    }
                }
            }
        }
        "sort_feeds" => {
            st.feeds_sort = ["order", "az", "unread", "updated"]
                .get(i)
                .copied()
                .unwrap_or("order")
                .to_string();
            show_tabs(win, st, phone);
        }
        "sort_today" => {
            let v = ["newest", "oldest", "feed", "cards", "compact", "titles"];
            let pick = v.get(i).copied().unwrap_or("newest");
            act::set_today(&st.k, phone, |t| {
                if i < 3 {
                    t.sort = pick.into();
                } else {
                    t.show_as = pick.into();
                }
            });
            show_tabs(win, st, phone);
        }
        _ => {}
    }
}

/// The sort picker (handover 5.22).
pub fn sort_tapped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = phone;
    match win.get_tab() {
        1 => {
            let i = ["order", "az", "unread", "updated"]
                .iter()
                .position(|s| *s == st.feeds_sort)
                .unwrap_or(0);
            choose(
                win,
                st,
                "sort_feeds",
                &w("nw_sort_feeds"),
                vec![
                    w("nw_tab_feeds"),
                    w("nw_a_to_z"),
                    w("nw_most_unread"),
                    w("nw_last_updated"),
                ],
                i,
            );
        }
        _ => {
            let t = st.k.all().today;
            let i = ["newest", "oldest", "feed"]
                .iter()
                .position(|s| *s == t.sort)
                .unwrap_or(0);
            choose(
                win,
                st,
                "sort_today",
                &w("nw_sort_stories"),
                vec![
                    w("nw_newest"),
                    w("nw_oldest"),
                    w("nw_by_feed"),
                    w("nw_cards"),
                    w("nw_compact"),
                    w("nw_titles"),
                ],
                i,
            );
        }
    }
}

/// ⋮ on each screen.
pub fn more_tapped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let _ = phone;
    // the list's own ⋮ while a story shows beside it is the list's menu; the story's is its own ⋮
    let place = if st.beside && !st.side_more {
        None
    } else {
        st.places.last().cloned()
    };
    let rows: Vec<(&str, String, bool, bool)> = match place {
        Some(Place::Story(key)) => {
            let all = st.k.all();
            let feed = feed_of(st, &key);
            let name = all.feed_name(&feed);
            let mut r = vec![
                ("unread", w("nw_mark_unread"), false, false),
                ("aloud", w("nw_read_aloud"), false, false),
                ("copy_link", w("nw_copy_link"), false, false),
            ];
            let me = crate::joined(phone).map(|(id, _)| id).unwrap_or_default();
            if people(phone).iter().any(|(p, _)| *p != me) {
                r.push(("share_person", w("nw_share_person"), false, false));
            }
            if all.feed(&feed).is_some() {
                r.push(("go_feed", fill("nw_go_to", &[&name]), false, false));
                r.push((
                    "hide_feed",
                    fill("nw_hide_feed_today", &[&name]),
                    false,
                    false,
                ));
            }
            r
        }
        Some(Place::Feed(_)) => vec![
            ("change_feed", w("nw_change_feed"), false, false),
            ("mark_feed_read", w("nw_mark_all"), false, false),
            ("share_feed", w("nw_share_feed"), false, false),
            ("open_feed_site", w("nw_open_website"), false, false),
            ("unsubscribe_feed", w("nw_unsubscribe"), false, true),
        ],
        _ => match win.get_tab() {
            1 => vec![
                ("new_folder", w("nw_new_folder"), false, false),
                ("check_all", w("nw_check_all"), false, false),
                ("bring_in", w("nw_bring_in_feeds"), false, false),
                ("export", w("nw_export_feeds"), false, false),
            ],
            3 => vec![("clear_history", w("nw_clear_history"), false, true)],
            _ => {
                let mut r = vec![("check_all", w("nw_check_now"), false, false)];
                let all = st.k.all();
                let stories = all.stories(&st.k.cache());
                if !lists::hidden_today(&stories, &st.k.settings.words("hidden_words")).is_empty() {
                    r.push(("show_hidden", w("nw_show_hidden"), false, false));
                }
                r
            }
        },
    };
    menu(win, st, rows, false);
}

fn unsubscribe(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, keys: &[String]) {
    let all = st.k.all();
    let name = keys.first().map(|k| all.feed_name(k)).unwrap_or_default();
    let gone = act::unsubscribe(&st.k, phone, keys);
    st.undo = Some(Undo::Gone(gone));
    st.places
        .retain(|p| !matches!(p, Place::Feed(k) if keys.contains(k)));
    show_place(win, st, phone);
    gone_message(
        win,
        st,
        &if keys.len() == 1 {
            name
        } else {
            keys.len().to_string()
        },
    );
}

fn gone_message(win: &NewsWindow, st: &mut Ui, what: &str) {
    if st.k.state.bin_explained {
        say(win, &fill("nw_to_bin", &[what]), true);
    } else {
        // the bin explains itself once (family answer 36)
        st.k.state.bin_explained = true;
        let _ = st.k.save();
        say_with(
            win,
            &format!(
                "{} {}",
                w("nw_first_delete_title"),
                fill("nw_to_bin", &[what])
            ),
            &w("nw_undo"),
        );
    }
}

/// A menu row picked.
pub fn menu_action(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, a: &str) {
    let story = current_story(st);
    let feed = match st.places.last() {
        Some(Place::Feed(k)) => Some(k.clone()),
        _ => None,
    };
    match a {
        "unread" => {
            if let Some(k) = story {
                act::mark_read(&st.k, phone, &[k], false);
                say(win, &w("nw_mark_unread"), false);
            }
        }
        "aloud" => {
            if let Some(k) = story {
                read_aloud(win, st, phone, &k);
            }
        }
        "share_person" => {
            let me = crate::joined(phone).map(|(id, _)| id).unwrap_or_default();
            let names: Vec<String> = people(phone)
                .into_iter()
                .filter(|(p, _)| *p != me)
                .map(|(_, n)| n)
                .collect();
            if !names.is_empty() {
                choose(win, st, "share_person", &w("nw_share_person"), names, 0);
            }
        }
        "copy_link" => {
            if let Some(l) = story.and_then(|k| st.k.cache().story(&k).and_then(|c| c.link.clone()))
            {
                phone.copy_text(&plenty_links::clean::clean(&l).url);
                say(win, &w("nw_copied"), false);
            }
        }
        "go_feed" => {
            if let Some(k) = story {
                let f = feed_of(st, &k);
                open(win, st, phone, Place::Feed(f));
            }
        }
        "hide_feed" => {
            if let Some(k) = story {
                let f = feed_of(st, &k);
                act::change_feed(&st.k, phone, &f, |x| x.hidden_from_today = true);
            }
        }
        "change_feed" => {
            if let Some(f) = feed {
                crate::forms::open_change_feed(win, st, phone, &f);
            }
        }
        "mark_feed_read" => {
            let marked = act::mark_all(&st.k, phone, &st.shown.clone());
            let n = marked.0.len();
            st.undo = Some(Undo::Marked(marked));
            refresh(win, st, phone);
            say(win, &fill("nw_marked_n", &[&n.to_string()]), true);
        }
        "share_feed" => {
            if let Some(f) = feed {
                share_feeds(win, st, &[f], None);
            }
        }
        "open_feed_site" => {
            if let Some(f) = feed.and_then(|f| {
                st.k.all()
                    .feed(&f)
                    .map(|r| r.feed.site.clone().unwrap_or_else(|| r.feed.url.clone()))
            }) {
                phone.open_link(&f);
            }
        }
        "unsubscribe_feed" => {
            if let Some(f) = feed {
                unsubscribe(win, st, phone, &[f]);
            }
        }
        "new_folder" => crate::forms::open_new_folder(win, st, phone, None),
        "check_all" => check_now(win, st, phone, true, None),
        "bring_in" => {
            crate::settings::data_action(win, st, phone, "nw_in_opml");
        }
        "export" => {
            crate::settings::data_action(win, st, phone, "nw_out_opml");
        }
        "clear_history" => ask(
            win,
            st,
            "clear_history",
            &w("nw_clear_history_q"),
            &w("nw_clear_history_text"),
            &w("nw_clear_history"),
            &w("nw_cancel"),
            true,
        ),
        "show_hidden" => open(win, st, phone, Place::Page("hidden".into())),
        "select_all" => {
            st.selected = st.shown.clone();
            win.set_select_count(fill("nw_selected_n", &[&st.selected.len().to_string()]).into());
            refresh(win, st, phone);
        }
        "above" => {
            if let Some(i) = st
                .selected
                .first()
                .and_then(|k| st.shown.iter().position(|s| s == k))
            {
                let keys = news::read::everything_above(&st.shown, i);
                let marked = act::mark_all(&st.k, phone, &keys);
                st.undo = Some(Undo::Marked(marked));
            }
            done_selecting(win, st, phone);
        }
        "open_site" => {
            if let Some(l) = st
                .selected
                .first()
                .and_then(|k| st.k.cache().story(k).and_then(|c| c.link.clone()))
            {
                phone.open_link(&plenty_links::clean::clean(&l).url);
            }
            done_selecting(win, st, phone);
        }
        "share_story" => {
            let links: Vec<String> = st
                .selected
                .iter()
                .filter_map(|k| st.k.cache().story(k).and_then(|c| c.link.clone()))
                .map(|l| plenty_links::clean::clean(&l).url)
                .collect();
            phone.share_text(&w("app_name"), &links.join("\n"));
            done_selecting(win, st, phone);
        }
        "share_selected" => {
            let feeds = selected_feeds(st);
            let folders = selected_folders(st);
            match folders.first() {
                Some(id) => {
                    let inside: Vec<String> =
                        st.k.all()
                            .in_folder(Some(id))
                            .iter()
                            .map(|f| f.key.clone())
                            .collect();
                    share_feeds(win, st, &inside, Some(id.clone()));
                }
                None => share_feeds(win, st, &feeds, None),
            }
        }
        "share_address" => {
            if let Some(f) = st.k.all().feed(&st.typing.clone()) {
                phone.share_text(&f.feed.name, &f.feed.url);
            }
        }
        "change_folder" => {
            if let Some(id) = selected_folders(st).first().cloned() {
                done_selecting(win, st, phone);
                crate::forms::open_change_folder(win, st, phone, &id);
            }
        }
        "folder_earlier" | "folder_later" => {
            if let Some(id) = selected_folders(st).first().cloned() {
                act::move_folder(&st.k, phone, &id, a == "folder_later");
                refresh(win, st, phone);
            }
        }
        "unsubscribe_selected" => {
            let feeds = selected_feeds(st);
            st.selected.clear();
            win.set_selecting(false);
            unsubscribe(win, st, phone, &feeds);
        }
        "delete_folders" => {
            let folders = selected_folders(st);
            let all = st.k.all();
            let name = folders
                .first()
                .and_then(|id| all.folder(id))
                .map(|f| f.name.clone())
                .unwrap_or_default();
            let gone = act::delete_folders(&st.k, phone, &folders);
            st.undo = Some(Undo::Gone(gone));
            done_selecting(win, st, phone);
            gone_message(win, st, &name);
        }
        _ => {}
    }
}

/// Share a feed or a folder (handover 5.15): the `PLENTYNEWS1:` QR code, with the feed's address one tap away.
fn share_feeds(win: &NewsWindow, st: &mut Ui, keys: &[String], folder: Option<String>) {
    let text = data::share_text(&st.k, keys, folder.as_deref());
    let all = st.k.all();
    let name = match &folder {
        Some(id) => all.folder(id).map(|f| f.name.clone()).unwrap_or_default(),
        None => keys.first().map(|k| all.feed_name(k)).unwrap_or_default(),
    };
    st.typing = keys.first().cloned().unwrap_or_default();
    show_qr(
        win,
        &fill("nw_share_title", &[&name]),
        &text,
        &fill("nw_share_qr_hint", &[&name]),
    );
}

/// A QR code in a dialog.
pub fn show_qr(win: &NewsWindow, title: &str, text: &str, hint: &str) {
    win.set_qr_title(title.into());
    if let Some((wd, ht, px)) = plenty_ui::qr::rgba(text, 6) {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_qr_code(slint::Image::from_rgba8(buf));
    }
    win.set_qr_hint(hint.into());
    win.set_dialog(12);
}

/// A question answered.
pub fn asked(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, yes: bool) {
    let about = std::mem::take(&mut st.asking);
    match about.as_str() {
        "by_hand" if yes => crate::forms::open_by_hand(win, st, phone),
        "stored" => {}
        "clear_history" if yes => {
            act::clear_history(&st.k, phone);
            refresh(win, st, phone);
        }
        "leave_form" => {
            if yes {
                crate::forms::save(win, st, phone);
            } else {
                st.form = None;
                st.places.pop();
                show_place(win, st, phone);
            }
        }
        other => crate::settings::asked(win, st, phone, other, yes),
    }
}

/// Words typed in a dialog.
pub fn typed(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let about = std::mem::take(&mut st.typing);
    match about.as_str() {
        "hidden_words" | "watch_words" => {
            act::add_word(&mut st.k, &about, text, None);
            win.set_dialog(0);
            crate::settings::show_settings(win, st, phone);
        }
        _ => win.set_dialog(0),
    }
}

/// Undo.
pub fn undo(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match st.undo.take() {
        Some(Undo::Gone(ids)) => act::put_back(&st.k, phone, &ids),
        Some(Undo::Marked(m)) => act::undo_marks(&st.k, phone, &m),
        Some(Undo::Word(key, v)) => {
            let mut list =
                st.k.settings
                    .get(&key)
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
            list.push(v);
            st.k.settings.set(&key, serde_json::Value::Array(list));
            let _ = st.k.save();
        }
        None => {}
    }
    win.set_message(SharedString::new());
    if win.get_screen() == 1 {
        crate::settings::show_settings(win, st, phone);
    } else {
        show_place(win, st, phone);
    }
}

/// What the app was opened with: a widget, a shortcut, a notification, the share sheet, a `feed:` link, an OPML file.
pub fn opened(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    crate::settings::join_link_opened(win, st, phone);
    if let Some(bytes) = phone.opened_file() {
        crate::settings::bring_in_file(win, st, phone, &bytes);
    }
    if let Some((text, subject)) = phone.opened_shared() {
        let t = text.trim();
        if t.starts_with(news::share::PREFIX) {
            take_shared_text(win, st, phone, t);
        } else if t.starts_with("feed:") || t.starts_with("rss:") {
            st.adding = Adding {
                text: news::check::from_feed_scheme(t),
                ..Default::default()
            };
            win.set_screen(0);
            open(win, st, phone, Place::Page("add".into()));
            find_feeds(win, st, phone, &news::check::from_feed_scheme(t), false);
        } else {
            st.adding = Adding {
                shared: Some((text.clone(), subject)),
                ..Default::default()
            };
            win.set_screen(0);
            open(win, st, phone, Place::Page("shared".into()));
        }
    }
    let Some(at) = phone.opened_at() else { return };
    if !st.k.state.welcomed {
        return;
    }
    match at.as_str() {
        "add-feed" => {
            st.places.clear();
            st.over_settings = false;
            win.set_screen(0);
            st.adding = Adding::default();
            open(win, st, phone, Place::Page("add".into()));
        }
        "saved" => {
            st.places.clear();
            st.over_settings = false;
            win.set_screen(0);
            win.set_tab(2);
            win.set_chip(0);
            refresh(win, st, phone);
        }
        "check" => check_now(win, st, phone, true, None),
        s if s.starts_with("story:") => {
            win.set_screen(0);
            open_story(win, st, phone, s.trim_start_matches("story:"));
        }
        s if s.starts_with("feed:") => {
            win.set_screen(0);
            win.set_tab(1);
            open(
                win,
                st,
                phone,
                Place::Feed(s.trim_start_matches("feed:").to_string()),
            );
        }
        _ => {
            st.places.clear();
            st.over_settings = false;
            win.set_screen(0);
            win.set_tab(0);
            refresh(win, st, phone);
        }
    }
}
