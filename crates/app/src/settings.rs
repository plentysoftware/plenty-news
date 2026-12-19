//! Settings (Plenty Core's pages with News' own), the bin, Plenty Connect's page with What this app sends and joining,
//! Backups, Permissions, Sync with another device (as Little Joey's), and Your data's actions: the Plenty News file,
//! OPML in and out, What's stored, Reset all settings.

use news_logic::data::{self, Opened};
use news_logic::phone::jobs;
use news_logic::{fill, w};
use plenty_ui::settings::make::toggle;
use plenty_ui::settings::{ids, Page, Row, Section, Value};
use plenty_ui::shared::Tapped;

use crate::{
    ask, later, model, prefix, refresh, say, settings_header_icon, settings_sections, type_words,
    AppPhone, BinItem, NewsWindow, Ui, Undo, APP_ICON,
};

thread_local! {
    /// The time being picked (Notifications › Time).
    static PICKING: std::cell::Cell<plenty_ui::pick::Time> =
        const { std::cell::Cell::new(plenty_ui::pick::Time { hour: 7, minute: 0 }) };
}

fn show_time(win: &NewsWindow, h24: bool) {
    let shown = PICKING.with(std::cell::Cell::get).shown(h24);
    win.set_tm_hour(shown.hour.into());
    win.set_tm_minute(shown.minute.into());
    win.set_tm_pm(shown.pm);
    win.set_tm_words(shown.words.into());
    win.set_tm_h24(h24);
}

/// Opens the time picker for the day's notification.
fn pick_time(win: &NewsWindow, st: &Ui, phone: &dyn AppPhone) {
    let m = news_logic::pages::notify_minutes(&st.k.settings);
    PICKING.with(|p| p.set(plenty_ui::pick::Time::new(m / 60, m % 60)));
    win.set_tm_title(w("nw_notify_time").into());
    show_time(win, st.h24(phone));
    win.set_dialog(15);
}

/// The time picker's arrows.
pub fn time_step(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, part: i32, by: i32) {
    PICKING.with(|p| {
        let mut t = p.get();
        t.step(part, by);
        p.set(t);
    });
    show_time(win, st.h24(phone));
}

/// The time picker's am or pm.
pub fn time_half(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, pm: bool) {
    PICKING.with(|p| {
        let mut t = p.get();
        t.set_pm(pm);
        p.set(t);
    });
    show_time(win, st.h24(phone));
}

/// The time picked: kept, and the day's notification planned for it.
pub fn time_done(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let t = PICKING.with(std::cell::Cell::get);
    news_logic::pages::set_notify_minutes(&mut st.k.settings, t.hour * 60 + t.minute);
    let _ = st.k.save();
    news_logic::fetch::plan_digest(&st.k, phone, None);
    show_settings(win, st, phone);
}

/// Shows the Settings page Nav is on.
pub fn show_settings(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let p = st.page(phone);
    let main = st.nav.depth() == 0;
    // only when they differ: setting the box while it's typed in would move the cursor
    if win.get_settings_search().as_str() != st.nav.query {
        win.set_settings_search(st.nav.query.clone().into());
    }
    win.set_settings_title(p.title.clone().into());
    win.set_settings_header(
        if main {
            w("app_home_name")
        } else {
            p.title.clone()
        }
        .into(),
    );
    win.set_settings_line(p.description.clone().into());
    let s = &st.k.settings;
    let today = news::model::Today::default();
    let x = news_logic::pages::Extra {
        today: &today,
        folders: &[],
        scopes: &[],
        space: String::new(),
        notifying: 0,
        hidden_today: 0,
        h24: false,
    };
    let icon = st.nav.header_icon(&st.shared, &st.ctx(phone), &|id| {
        news_logic::pages::own_page(id, s, &x)
    });
    let (img, has, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&p));
}

/// A Settings row tapped.
pub fn settings_tapped(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, s: usize, r: usize) {
    let Some(row) = st
        .page(phone)
        .sections
        .get(s)
        .and_then(|x| x.rows.get(r))
        .cloned()
    else {
        return;
    };
    // a hidden or watch word's row: its place in the list (the Add row comes first)
    if let Row::Action {
        id: id @ ("nw_remove_hidden" | "nw_remove_watch"),
        ..
    } = row.base()
    {
        let key = if *id == "nw_remove_hidden" {
            "hidden_words"
        } else {
            "watch_words"
        };
        if let Some(v) = news_logic::act::remove_word(&mut st.k, key, r.saturating_sub(1)) {
            let word = v
                .get("word")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string();
            st.undo = Some(Undo::Word(key.into(), v));
            show_settings(win, st, phone);
            say(win, &fill("nw_word_removed", &[&word]), true);
        }
        return;
    }
    match st.nav.tap(&row) {
        Tapped::Opened => show_settings(win, st, phone),
        Tapped::Choose {
            title,
            options,
            chosen,
        } => {
            win.set_choice_title(title.into());
            win.set_choice_options(crate::strings(options));
            win.set_choice_index(chosen as i32);
            win.set_dialog(1);
        }
        Tapped::Set(key, v) => set_value(win, st, phone, &key, &v),
        Tapped::Action(id) if other_sync_action(win, st, phone, &id, r) => {}
        Tapped::Action(id) => settings_action(win, st, phone, &id),
        Tapped::Colour => {
            if let Row::Colour {
                title,
                key,
                palette,
                chosen,
                ..
            } = row.base().clone()
            {
                crate::open_colour(win, &title, key, &palette, chosen);
            }
        }
        Tapped::Open(url) => phone.open_link(&url),
        Tapped::Join => open_join(win, phone),
        Tapped::Move(m) => moved(win, st, phone, m),
        Tapped::Nothing => {}
    }
}

/// How often feeds are checked in the background, from the settings.
pub fn schedule_checks(st: &Ui, phone: &dyn AppPhone) {
    let s = &st.k.settings;
    phone.every(
        jobs::CHECK,
        s.check_minutes(),
        s.on("wifi_only"),
        s.on("charging_only"),
    );
}

/// A setting changed.
pub fn set_value(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str, v: &Value) {
    if key == "sync_minutes" {
        if let Value::Int(m) = v {
            if let Some(d) = phone.data_dir() {
                news_logic::keep::SyncInfo::change(&d, |i| i.minutes = *m);
            }
            phone.every(jobs::SYNC, *m, false, false);
        }
        show_settings(win, st, phone);
        return;
    }
    if key.starts_with("today.") {
        news_logic::act::set_today(&st.k, phone, |t| {
            news_logic::pages::set_today(t, key, v);
        });
    } else if st.shared.set(key, v) {
        st.keep_prefs(None);
        if key == "plenty_offline" || key == "plenty_proxy" {
            if let Some(problem) = phone.privacy_apply(&st.shared) {
                say(win, &problem, false);
            }
        }
        if key == "plenty_secure_screen" {
            phone.secure_screen(matches!(v, Value::Bool(true)));
        }
    } else if news_logic::pages::set(&mut st.k.settings, key, v) {
        if matches!(key, "check_every" | "wifi_only" | "charging_only") {
            let _ = st.k.save();
            schedule_checks(st, phone);
        }
        if key == "notify_new" && matches!(v, Value::Bool(true)) {
            phone.ask("notifications");
        }
        if matches!(key, "notify_new" | "notify_when") {
            let _ = st.k.save();
            news_logic::fetch::plan_digest(&st.k, phone, None);
        }
        if key.starts_with("send_") {
            phone.run_job(jobs::SYNC, true);
        }
    }
    let _ = st.k.save();
    crate::apply_look(win, st, phone);
    show_settings(win, st, phone);
}

fn settings_action(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    match id {
        // Plenty Core 0.33.0's own Help and Send feedback pages (Help opened the GitHub README, Send feedback the mail
        // chooser straight away)
        "help" => open_help(win),
        x if x == plenty_ui::privacy::CLEAR_SENT => {
            phone.clear_sent();
            show_settings(win, st, phone);
        }
        "android_notifications" => phone.open_system("notifications"),
        "nw_voice" => phone.open_system("tts"),
        "plenty_bin" | "bin" | "recycle_bin" => show_bin(win, st),
        // every way in to joining opens Plenty Core's one flow (Use Plenty Connect, or Scan and Paste)
        "paste" | "join" => open_join(win, phone),
        "add_widget_today" | "add_widget_unread" => {
            if !phone.add_widget(if id == "add_widget_today" {
                "today"
            } else {
                "unread"
            }) {
                say(win, &w("nw_widgets_line"), false);
            }
        }
        "app_lock" => {
            let lock = st.lock();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            crate::open_lock(win, purpose, &lock);
        }
        "sync_now" => {
            say(win, &w("plenty_connect_syncing"), false);
            phone.run_job(jobs::SYNC, true);
        }
        "leave" | "leave_all" => leave_ask(win, st, id == "leave_all"),
        "notifications" => {
            if phone.notifications_allowed() {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "android_permissions" => phone.open_system("app"),
        "feedback" => {
            win.set_fb_details(feedback_details(phone).into());
            win.set_screen(12);
        }
        "privacy_link" => phone.open_link("https://apps.plentysoftware.org/privacy/"),
        // Help's Plenty Software row (Plenty Core before housekeeping-core passes it here)
        "plenty_software" => phone.open_link(plenty_ui::actions::WEBSITE),
        "made_by" | "source" => phone.open_link("https://github.com/plentysoftware/plenty-news"),
        "reset_settings" => {
            st.k.settings.reset();
            let _ = st.k.save();
            schedule_checks(st, phone);
            show_settings(win, st, phone);
        }
        "nw_add_hidden" => type_words(
            win,
            st,
            "hidden_words",
            &w("nw_add_word"),
            &w("nw_type_word"),
            "",
        ),
        "nw_add_watch" => type_words(
            win,
            st,
            "watch_words",
            &w("nw_add_word"),
            &w("nw_type_word"),
            "",
        ),
        "nw_see_hidden" => {
            // opened over Settings, so its back comes back here
            crate::open(win, st, phone, crate::Place::Page("hidden".into()));
        }
        "nw_chips" => {
            win.set_chips_title(w("nw_chips").into());
            show_chips(win, st);
            win.set_dialog(16);
        }
        "nw_space" | "nw_stored" => stored(win, st),
        "nw_notify_time" => pick_time(win, st, phone),
        "nw_clear_cache" => {
            // Clear stored pictures: they download again when a story is opened (stories stay)
            news_logic::pictures::clear(&news_logic::pictures::dir_of(&st.k));
            crate::pics::forget();
            say(win, &w("nw_cleared_cache"), false);
            show_settings(win, st, phone);
        }
        "backup_folder" | "choose_folder" => pick_backup_folder(win, phone),
        other if data_action(win, st, phone, other) => {}
        _ => phone.log(&format!("settings: {id} not here yet")),
    }
}

fn stored(win: &NewsWindow, st: &Ui) {
    let (feeds, folders, stories, saved, bytes) = data::stored(&st.k);
    say(
        win,
        &fill(
            "nw_stored_words",
            &[
                &feeds.to_string(),
                &folders.to_string(),
                &stories.to_string(),
                &saved.to_string(),
                &format!("{:.1}", bytes as f64 / 1_048_576.0),
            ],
        ),
        false,
    );
}

/// The bin: feeds and folders, each coming back whole.
pub fn show_bin(win: &NewsWindow, st: &mut Ui) {
    let items: Vec<BinItem> =
        st.k.bin()
            .into_iter()
            .map(|(_, data, _)| {
                let kind = news::model::kind_of(&data).to_string();
                let name = data
                    .get("name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .to_string();
                BinItem {
                    title: name.into(),
                    line: w(if kind == "folder" {
                        "nw_bin_folder"
                    } else {
                        "nw_bin_feed"
                    })
                    .into(),
                }
            })
            .collect();
    win.set_bin_title(w("plenty_bin").into());
    win.set_bin_items(model(items));
    win.set_screen(6);
}

/// What this app sends (handover 7.2), and what stays here.
fn sends(st: &Ui) -> Vec<Row> {
    let s = &st.k.settings;
    let t = |title: &str, key: &'static str, line: Option<&str>| {
        toggle(&w(title), None, key, s.on(key), line.map(w).as_deref())
    };
    vec![
        t("nw_send_feeds", "send_feeds", None),
        t("nw_send_read", "send_read", None),
        t("nw_send_saved", "send_saved", Some("nw_send_saved_line")),
        t("nw_send_today", "send_today", None),
        t(
            "nw_send_settings",
            "send_settings",
            Some("nw_send_settings_line"),
        ),
        plenty_ui::settings::make::note(&w("nw_stays_here")),
    ]
}

/// Questions from Settings answered.
pub fn asked(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, about: &str, yes: bool) {
    match about {
        "leave_all" | "leave_one" if yes => leave(win, phone, about == "leave_all"),
        "pair" => pair_answered(yes),
        _ => {}
    }
    let _ = st;
}

/// Join Plenty Connect: Plenty Core's one flow over everything (Plenty Core 0.33.0).
pub fn open_join(win: &NewsWindow, phone: &dyn AppPhone) {
    if let Some(host) = phone.join_host() {
        crate::join_open(win, host);
    }
}

/// Joined through Plenty Core's flow: a first sync, and on from first open.
pub fn joined_now(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(client) = phone.client() {
        let _ = client.hello();
    }
    phone.every(jobs::SYNC, 15, false, false);
    phone.run_job(jobs::SYNC, true);
    if !st.k.state.welcomed {
        news_logic::act::welcomed(&mut st.k);
        let _ = st.me(phone);
        win.set_screen(0);
    }
    if win.get_screen() == 1 {
        show_settings(win, st, phone);
    } else {
        refresh(win, st, phone);
    }
}

/// Opened with a join link (`plentyconnect://join?…`): Join Plenty Connect opens with the link in its box. Each link
/// once.
pub fn join_link_opened(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(link) = phone.join_link_opened() else {
        return;
    };
    if st.join_link_seen == link || plenty_sync::link::JoinLink::read(&link).is_none() {
        return;
    }
    st.join_link_seen = link.clone();
    open_join(win, phone);
    crate::plenty_join_with(|f| f.typed(&link));
    crate::plenty_join_show(win);
}

/// Help: News' own questions, then the family's.
fn open_help(win: &NewsWindow) {
    let own: Vec<(String, String)> = (1..=5)
        .map(|i| (w(&format!("nw_help_q{i}")), w(&format!("nw_help_a{i}"))))
        .collect();
    let items: Vec<crate::HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| crate::HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(model(items));
    win.set_screen(11);
}

/// Android's version from its API level ("16" for 36), for Send feedback's details.
pub fn android_version(sdk: i32) -> String {
    match sdk {
        36 => "16",
        35 => "15",
        34 => "14",
        33 => "13",
        31 | 32 => "12",
        30 => "11",
        29 => "10",
        28 => "9",
        26 | 27 => "8",
        _ => "?",
    }
    .into()
}

/// What Send feedback's tick box adds.
pub fn feedback_details(phone: &dyn AppPhone) -> String {
    let (android, sdk, phone_name) = phone.about_phone();
    plenty_ui::feedback::details(
        &w("app_name"),
        Some(news_logic::VERSION),
        None,
        &android,
        sdk,
        "",
        &phone_name,
    )
}

fn leave_ask(win: &NewsWindow, st: &mut Ui, all: bool) {
    let (title, text) = if all {
        (
            w("plenty_connect_leave_all"),
            w("plenty_connect_leave_all_info"),
        )
    } else {
        (
            w("plenty_connect_leave"),
            w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
        )
    };
    ask(
        win,
        st,
        if all { "leave_all" } else { "leave_one" },
        &title,
        &text,
        &title,
        &w("nw_cancel"),
        true,
    );
}

fn leave(win: &NewsWindow, phone: &dyn AppPhone, all: bool) {
    let Some(c) = phone.client() else { return };
    let _ = win;
    std::thread::spawn(move || {
        let r = c.leave(all).map_err(|e| e.message);
        later(move |win, st, phone| {
            if r.is_ok() {
                phone.every(jobs::SYNC, 0, false, false);
            }
            let said = r
                .map(|_| w("plenty_connect_left_keep"))
                .unwrap_or_else(|e| e);
            say(win, &said, false);
            show_settings(win, st, phone);
        });
    });
}

/// Settings › Plenty Connect, with What this app sends and what stays on this phone (handover 7.2).
pub fn connect_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    use plenty_ui::settings::{Connect, Encrypted, SyncNow};
    let c = phone.client();
    let joined = c.as_ref().is_some_and(|c| c.is_joined());
    let info = phone
        .data_dir()
        .map(|d| news_logic::keep::SyncInfo::read(&d))
        .unwrap_or_default();
    let encrypted = match c.as_ref() {
        Some(c) if c.needs_rejoin() => Encrypted::Rejoin,
        Some(c) if c.is_key_checked() => Encrypted::Yes,
        Some(c) if c.is_encrypted() => Encrypted::Unchecked,
        _ => Encrypted::No,
    };
    let mut p = plenty_ui::settings::connect(&Connect {
        // the family's own line, as every app has (News' shorter one left Join Plenty Connect as a sliver at the foot of
        // the page at large text, where a tap missed it; 19 Dec 2026)
        description: None,
        note: None,
        joined,
        needs_rejoin: c.as_ref().is_some_and(|c| c.needs_rejoin()),
        server: c.as_ref().and_then(|c| c.server_name()),
        person: c.as_ref().and_then(|c| c.person_name()),
        device: c.as_ref().and_then(|c| c.device_name()),
        home: c.as_ref().and_then(|c| c.home()),
        away: c.as_ref().and_then(|c| c.away()),
        encrypted,
        last_sync: info.last,
        now: phone.now(),
        last_problem: Some(info.problem).filter(|p| !p.is_empty()),
        sync_now: SyncNow::Idle,
        waiting_for: None,
        every: if info.minutes > 0 { info.minutes } else { 15 },
        kinds: Vec::new(),
        stays_here: Vec::new(),
        welcome_back: None,
    });
    // its Join Plenty Connect row opens Plenty Core's one flow (Tapped::Join)
    p.sections.push(Section {
        label: Some(w("nw_what_sends")),
        rows: sends(st),
    });
    p
}

/// Settings › Backups: a backup a day, the newest 7 kept, Back up now, a folder the person picks.
pub fn backups_page(st: &Ui, phone: &dyn AppPhone) -> Page {
    let last = phone
        .data_dir()
        .and_then(|d| std::fs::read_dir(d.join("backups")).ok())
        .and_then(|d| {
            d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                .max()
        })
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let tree = &st.k.state.backup_tree;
    let mut p = plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: (!tree.is_empty()).then(|| w("nw_picked_folder")),
        every: "DAILY".into(),
        password: false,
        joined: false,
        to_connect: false,
        last,
        now: phone.now(),
        problem: None,
        keep: 7,
    });
    p.description = w("nw_backups_desc");
    for s in &mut p.sections {
        s.rows.retain(|r| matches!(r, Row::Action { .. }));
    }
    p
}

/// Settings › Permissions (handover 7.12): the camera for Scan, and notifications.
pub fn permissions_page(phone: &dyn AppPhone) -> Page {
    let mut p = plenty_ui::settings::permissions(
        &[plenty_ui::settings::Need {
            id: "notifications",
            title: w("plenty_perm_notifications"),
            why: w("nw_perm_notifications_why"),
            allowed: phone.notifications_allowed(),
        }],
        Vec::new(),
    );
    p.sections.push(Section {
        label: None,
        rows: vec![
            plenty_ui::settings::make::note(&format!(
                "{}: {}",
                w("plenty_perm_camera"),
                w("nw_perm_camera_why")
            )),
            plenty_ui::settings::make::note(&w("nw_perm_never")),
        ],
    });
    p
}

fn pick_backup_folder(win: &NewsWindow, phone: &dyn AppPhone) {
    let _ = win;
    phone.pick_folder(Box::new(|got| {
        let Some(tree) = got else { return };
        later(move |win, st, phone| {
            st.k.state.backup_tree = tree.clone();
            let _ = st.k.save();
            let r = phone.backup_to_folder(&st.k, &tree);
            if let Err(e) = r {
                say(win, &e, false);
            }
            show_settings(win, st, phone);
        });
    }));
}

/// Your data's actions; true when it was one of them.
pub fn data_action(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        "backup_now" | "choose_export" => {
            let f = data::export(&st.k, phone);
            if let Err(e) = phone.share_files(&[f]) {
                say(win, &e, false);
            }
        }
        "nw_out_opml" => {
            let f = data::export_opml(&st.k, phone);
            if let Err(e) = phone.share_files(&[f]) {
                say(win, &e, false);
            }
        }
        "choose_import" | "nw_in_opml" => {
            phone.pick_file(
                "*/*",
                Box::new(move |got| {
                    let Some(bytes) = got else { return };
                    later(move |win, st, phone| bring_in_file(win, st, phone, &bytes));
                }),
            );
        }
        _ => return false,
    }
    true
}

/// Transfer between devices' buttons and Your data's What's stored (Plenty Core 0.32.0's `Tapped::Move`): each does
/// what it says (they did nothing before: the alignment findings, 17 Dec 2026).
pub fn moved(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, m: plenty_ui::transfer::Move) {
    use plenty_ui::transfer::Move;
    match m {
        Move::Save => {
            let (name, mime, bytes) = data::export(&st.k, phone);
            phone.save_file(
                &name,
                &mime,
                bytes,
                Box::new(|ok| {
                    later(move |win, _st, _phone| {
                        if ok {
                            say(win, &w("nw_move_saved"), false);
                        }
                    });
                }),
            );
        }
        Move::Share => {
            if let Err(e) = phone.share_files(&[data::export(&st.k, phone)]) {
                say(win, &e, false);
            }
        }
        Move::FromFile => {
            let _ = data_action(win, st, phone, "choose_import");
        }
        Move::Nearby => {
            let Some((host, package)) = phone.nearby() else {
                say(win, &w("plenty_move_no_wifi"), false);
                return;
            };
            let (_, _, bytes) = data::export(&st.k, phone);
            let app = w("app_home_name");
            match news_logic::plenty_backup::lan::send(&host, &package, &app, bytes) {
                Ok((offer, sender)) => {
                    crate::screens::show_qr(
                        win,
                        &w("plenty_move_nearby"),
                        &offer.link(),
                        &fill("plenty_move_nearby_hint", &[&app]),
                    );
                    std::thread::spawn(move || {
                        let sent = sender.join().unwrap_or(false);
                        later(move |win, _st, _phone| {
                            if win.get_dialog() == 12
                                && win.get_qr_title().as_str() == w("plenty_move_nearby")
                            {
                                win.set_dialog(0);
                            }
                            if sent {
                                say(win, &w("plenty_move_nearby_done"), false);
                            }
                        });
                    });
                }
                Err(_) => say(win, &w("plenty_move_no_wifi"), false),
            }
        }
        Move::Scan => phone.scan_code(
            &w("plenty_move_scan"),
            Box::new(|code| {
                let Some(code) = code else { return };
                later(move |win, _st, _phone| {
                    let Some(offer) = news_logic::plenty_backup::lan::Offer::parse(code.trim())
                    else {
                        say(win, &w("nw_move_failed"), false);
                        return;
                    };
                    say(win, &w("nw_move_receiving"), false);
                    std::thread::spawn(move || {
                        let mut got = Vec::new();
                        let ok = news_logic::plenty_backup::lan::receive(&offer, &mut got).is_ok();
                        later(move |win, st, phone| {
                            if ok && !got.is_empty() {
                                bring_in_file(win, st, phone, &got);
                            } else {
                                say(win, &w("nw_move_failed"), false);
                            }
                        });
                    });
                });
            }),
        ),
        Move::WhatsStored => {
            let (feeds, folders, stories, saved, bytes) = data::stored(&st.k);
            let own = vec![
                fill(
                    "nw_stored_feeds",
                    &[&feeds.to_string(), &folders.to_string()],
                ),
                fill(
                    "nw_stored_stories",
                    &[&stories.to_string(), &saved.to_string()],
                ),
                fill(
                    "nw_stored_cache",
                    &[&format!("{:.1}", bytes as f64 / 1_048_576.0)],
                ),
            ];
            let dir = phone.data_dir();
            let (title, text) = plenty_ui::transfer::whats_stored(dir.as_deref(), &own);
            crate::ask(win, st, "stored", &title, &text, &w("ok"), "", false);
        }
    }
}

/// A file picked or opened to bring in: a Plenty News file (or backup), or OPML.
pub fn bring_in_file(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, bytes: &[u8]) {
    let _ = st.me(phone);
    match data::open_file(bytes) {
        Ok(Opened::Book(b)) => {
            let n = data::bring_back(&mut st.k, phone, &b);
            say(win, &fill("nw_restored", &[&n.to_string()]), false);
        }
        Ok(Opened::Feeds(f)) => {
            let b = data::add_feeds(&mut st.k, phone, &prefix(phone), f, None);
            say(win, &b.words(), false);
            crate::screens::check_now(win, st, phone, true, None);
        }
        Err(e) => say(win, &e, false),
    }
    if !st.k.state.welcomed {
        news_logic::act::welcomed(&mut st.k);
        win.set_screen(0);
    }
    refresh(win, st, phone);
}

// ---------------------------------------------------------------- Sync with another device (as Little Joey's)

/// Pairing: stops the code being shown, and the person's answer to "Check the code".
#[derive(Default)]
pub struct Pairing {
    stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    answer: Option<std::sync::mpsc::Sender<bool>>,
    running: bool,
}

thread_local! {
    static PAIRING: std::cell::RefCell<Pairing> = std::cell::RefCell::new(Pairing::default());
}

fn pairing<R>(f: impl FnOnce(&mut Pairing) -> R) -> R {
    PAIRING.with(|p| f(&mut p.borrow_mut()))
}

/// Other ways to sync's pages (Plenty Core's), or None.
pub fn other_sync_page(phone: &dyn AppPhone, id: &str) -> Option<Page> {
    use plenty_ui::settings;
    if ![ids::OTHER_SYNC, settings::PHONE, "pair"].contains(&id) {
        return None;
    }
    let mut o = phone.other_sync_status()?;
    o.running = o.running || pairing(|p| p.running);
    Some(match id {
        ids::OTHER_SYNC => settings::other_sync(&o),
        settings::PHONE => settings::phone_sync(&o),
        _ => settings::pair_page(&w("app_name")),
    })
}

fn other_sync_action(
    win: &NewsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
    row: usize,
) -> bool {
    match id {
        "phone_sync_now" => sync_now(win, st, phone),
        "pair" => {
            st.nav.open("pair");
            show_settings(win, st, phone);
        }
        "pair_show" => pair(phone, None),
        "pair_scan" => {
            phone.scan_code(
                &w("plenty_sync_scan_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    later(move |win, _st, phone| {
                        say(win, &w("plenty_sync_connecting"), false);
                        pair(phone, Some(code));
                    });
                }),
            );
        }
        "unpair" => {
            phone.unpair(row);
            show_settings(win, st, phone);
        }
        _ => return false,
    }
    true
}

fn sync_now(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if pairing(|p| p.running) {
        return;
    }
    pairing(|p| p.running = true);
    say(win, &w("plenty_sync_syncing"), false);
    show_settings(win, st, phone);
    phone.other_sync(
        true,
        Box::new(move |problem| {
            later(move |win, st, phone| {
                pairing(|p| p.running = false);
                say(
                    win,
                    &problem.unwrap_or_else(|| w("plenty_sync_done")),
                    false,
                );
                if win.get_screen() == 1 {
                    show_settings(win, st, phone);
                }
                refresh(win, st, phone);
            });
        }),
    );
}

fn pair(phone: &dyn AppPhone, scanned: Option<String>) {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    if scanned.is_none() {
        if let Some(old) = pairing(|p| p.stop.replace(stop.clone())) {
            old.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let check: Box<dyn Fn(String, String) -> bool + Send + Sync> = Box::new(|name, code| {
        let (tx, rx) = std::sync::mpsc::channel::<bool>();
        later(move |win, st, _phone| {
            pairing(|p| p.answer = Some(tx));
            win.set_dialog(0);
            let (title, body, yes, no) = plenty_ui::settings::pair_check(&name, &code);
            ask(win, st, "pair", &title, &body, &yes, &no, false);
        });
        rx.recv_timeout(std::time::Duration::from_secs(180))
            .unwrap_or(false)
    });
    phone.pair(
        scanned,
        Box::new(|link| {
            later(move |win, _st, _phone| {
                crate::screens::show_qr(
                    win,
                    &w("plenty_sync_pair_title"),
                    &link,
                    &fill("plenty_sync_qr_hint", &[&w("app_name")]),
                );
            });
        }),
        check,
        stop,
        Box::new(|r| {
            later(move |win, st, phone| {
                pairing(|p| {
                    p.stop = None;
                    p.answer = None;
                });
                if win.get_dialog() == 12 {
                    win.set_dialog(0);
                }
                match r {
                    Ok(name) => {
                        if st.nav.stack.last().map(String::as_str) == Some("pair") {
                            st.nav.stack.pop();
                        }
                        say(win, &fill("plenty_sync_paired_with", &[&name]), false);
                        show_settings(win, st, phone);
                        sync_now(win, st, phone);
                    }
                    Err(problem) if problem.is_empty() => {}
                    Err(problem) => say(win, &problem, false),
                }
            });
        }),
    );
}

/// The code was closed: nobody can use it any more.
pub fn code_closed() {
    if let Some(stop) = pairing(|p| p.stop.take()) {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The answer to "Check the code".
pub fn pair_answered(yes: bool) {
    if let Some(tx) = pairing(|p| p.answer.take()) {
        let _ = tx.send(yes);
    }
}

/// Folders shown as chips (handover: All, then each folder, a tick list): what's ticked now.
pub fn show_chips(win: &NewsWindow, st: &Ui) {
    let all = st.k.all();
    let chips = &all.today.chips;
    let row = |title: String, ticked: bool| crate::TickRowData {
        title: title.into(),
        line: slint::SharedString::new(),
        ticked,
        own: false,
        remove_spoken: slint::SharedString::new(),
    };
    let mut rows = vec![row(w("nw_all"), chips.is_empty())];
    rows.extend(
        all.folders
            .iter()
            .map(|(id, f)| row(f.name.clone(), chips.is_empty() || chips.contains(id))),
    );
    win.set_chips_rows(model(rows));
}

/// A row of Folders shown as chips ticked or unticked: All shows every folder; a folder comes and goes, and with
/// none left (or every one ticked) it's All again.
pub fn chips_toggled(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let all = st.k.all();
    let folders: Vec<String> = all.folders.iter().map(|(id, _)| id.clone()).collect();
    news_logic::act::set_today(&st.k, phone, |t| {
        if i == 0 {
            t.chips.clear();
            return;
        }
        let Some(id) = folders.get(i - 1) else {
            return;
        };
        if t.chips.is_empty() {
            t.chips = folders.clone();
        }
        if let Some(p) = t.chips.iter().position(|c| c == id) {
            t.chips.remove(p);
        } else {
            t.chips.push(id.clone());
        }
        if t.chips.is_empty() || folders.iter().all(|f| t.chips.contains(f)) {
            t.chips.clear();
        }
    });
    show_chips(win, st);
    show_settings(win, st, phone);
}
