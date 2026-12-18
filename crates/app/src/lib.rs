//! Plenty News in Rust (design handover 2.0.0): the screens wired to the app logic (`news-logic`), the engine
//! (`news`) and Plenty Core's pieces. The phone is reached only through [`AppPhone`] (the shell on Android).

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use news_logic::keep::Kept;
use news_logic::phone::{jobs, Net, Phone};
use news_logic::{w, ACCENT, BAR};
use plenty_ui::settings::Page;
use plenty_ui::shared::{Ctx, Nav, Shared};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to the app's lints
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(NewsWindow, app_icon);
plenty_ui::colour_glue!(NewsWindow, 11);
plenty_ui::lock_glue!(NewsWindow);
plenty_ui::join_glue!(NewsWindow);

#[cfg(target_os = "android")]
mod android;
mod forms;
mod pics;
mod screens;
mod settings;

/// News' own icons: none beyond Plenty Core's set (its folder icons are ThingLook's, in Core).
fn app_icon(_name: &str) -> Option<&'static [u8]> {
    None
}

/// The app's own icon, for the Settings header card.
const APP_ICON: &[u8] = include_bytes!("../ui/logo.svg");

/// What the screens need from the phone besides what the logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Opens a link in the phone's browser.
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`notifications`, `app`, `tts`).
    fn open_system(&self, _page: &str) {}
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Keeps the screen on while reading.
    fn keep_screen_on(&self, _on: bool) {}
    /// Asks for a permission (`notifications`).
    fn ask(&self, _permission: &str) {}
    /// Notifications are allowed.
    fn notifications_allowed(&self) -> bool {
        true
    }
    /// The phone's own dark mode is on.
    fn phone_dark(&self) -> bool {
        true
    }
    /// The phone's region.
    fn country(&self) -> String {
        "AU".into()
    }
    /// Plenty Connect's client, when the shell has one.
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// This phone's name (for joining).
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// The network.
    fn net(&self) -> Option<Arc<dyn Net>> {
        None
    }
    /// On Wi-Fi (or another connection that isn't metered), for Pictures › Only on Wi-Fi.
    fn unmetered(&self) -> bool {
        true
    }
    /// Saves a file where the person chooses (Android's "create a document" picker): whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// This phone's address on the Wi-Fi and the app's package, for Send to a device nearby; None off the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// The join link the app was opened with (`plentyconnect://join?…`), if any.
    fn join_link_opened(&self) -> Option<String> {
        None
    }
    /// Plenty Core's join flow's phone side (the shell's `ShellJoin`, with News' own join).
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        None
    }
    /// Send feedback's details: (Android's version, its API level, the phone's maker and model).
    fn about_phone(&self) -> (String, i32, String) {
        ("?".into(), 0, String::new())
    }
    /// The privacy round's settings applied; a proxy's problem.
    fn privacy_apply(&self, _shared: &Shared) -> Option<String> {
        None
    }
    /// What Privacy and security and About show of the privacy round.
    fn privacy(&self, _now: i64) -> plenty_ui::privacy::Privacy {
        plenty_ui::privacy::Privacy::default()
    }
    /// What this app sent's Clear this list.
    fn clear_sent(&self) {}
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Android's share sheet with words (a link).
    fn share_text(&self, _title: &str, _text: &str) {}
    /// Copies words to the clipboard.
    fn copy_text(&self, _text: &str) {}
    /// What's on the clipboard.
    fn paste_text(&self) -> Option<String> {
        None
    }
    /// Opens one file the person picks: its bytes.
    fn pick_file(&self, _mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        then(None);
    }
    /// Android's fingerprint prompt for App lock.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        then(false);
    }
    /// Asks the home screen to place a widget (`today` or `unread`).
    fn add_widget(&self, _which: &str) -> bool {
        false
    }
    /// Where the app was opened (a shortcut, a widget, a notification), once.
    fn opened_at(&self) -> Option<String> {
        None
    }
    /// Words shared to the app (the share sheet, a `feed:` link), once: (text, subject).
    fn opened_shared(&self) -> Option<(String, Option<String>)> {
        None
    }
    /// A file opened with News (an OPML file), once: its bytes.
    fn opened_file(&self) -> Option<Vec<u8>> {
        None
    }
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self) {}
    /// Reads lines aloud with the phone's voice, carrying on with the screen off.
    fn speak(&self, _title: &str, _lines: &[String]) -> bool {
        false
    }
    /// Stops reading aloud.
    fn stop_speaking(&self) {}
    /// Still reading aloud.
    fn speaking(&self) -> bool {
        false
    }
    /// Plays a podcast episode in Plenty Music (else in whatever plays audio).
    fn play_audio(&self, url: &str, _title: &str) {
        self.open_link(url);
    }
    /// Other ways to sync's state, for its pages.
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        None
    }
    /// Pairs with another phone.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        then(Err(w("plenty_sync_no_wifi")));
    }
    /// A sync with the paired phones now.
    fn other_sync(&self, _manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Scans a QR code with the camera: its text.
    fn scan_code(&self, _prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Unpairs the paired phone at `row`.
    fn unpair(&self, _row: usize) {}
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        then(None);
    }
    /// Writes a backup into the folder the person picked.
    fn backup_to_folder(&self, _k: &Kept, _tree: &str) -> Result<(), String> {
        Ok(())
    }
}

thread_local! {
    /// The window, for answers that come back later on the screen's thread.
    static WINDOW: RefCell<Option<slint::Weak<NewsWindow>>> = const { RefCell::new(None) };
    /// The state and the phone, for answers that come back later (a picked file, a fetch).
    static STATE: RefCell<Option<(St, Rc<dyn AppPhone>)>> = const { RefCell::new(None) };
}

/// The window, while the app is open.
pub(crate) fn window() -> Option<NewsWindow> {
    WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade()))
}

/// Runs `f` with the state and the phone (on the screen's thread), unless something else has the state.
pub(crate) fn with_state(f: impl FnOnce(&mut Ui, &dyn AppPhone)) {
    let got = STATE.with(|s| s.borrow().as_ref().map(|(st, p)| (st.clone(), p.clone())));
    if let Some((st, phone)) = got {
        if let Ok(mut s) = st.try_borrow_mut() {
            f(&mut s, phone.as_ref());
        }
    }
}

/// Later on the screen's thread, with the window and the state.
pub(crate) fn later(f: impl FnOnce(&NewsWindow, &mut Ui, &dyn AppPhone) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let Some(win) = window() else { return };
        with_state(|st, phone| f(&win, st, phone));
    });
}

/// The person on this phone as Plenty Connect knows them, if joined.
pub(crate) fn joined(phone: &dyn AppPhone) -> Option<(String, String)> {
    let c = phone.client().filter(|c| c.is_joined())?;
    Some((c.person_id()?, c.person_name().unwrap_or_default()))
}

/// The start of every id this phone makes (the server's device prefix once joined).
pub(crate) fn prefix(phone: &dyn AppPhone) -> String {
    phone.client().and_then(|c| c.prefix()).unwrap_or_default()
}

/// What Undo puts right.
#[derive(Debug, Clone, PartialEq)]
pub enum Undo {
    /// Feeds or folders just sent to the bin come back.
    Gone(Vec<String>),
    /// Stories just marked as read are unread again.
    Marked(news::read::Marked),
    /// A word just taken away comes back (`hidden_words` or `watch_words`).
    Word(String, serde_json::Value),
}

/// What a menu's rows do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Menu {
    /// The action of each row, in order.
    pub actions: Vec<String>,
}

/// Where Back goes from each screen: the screens opened, newest last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A story.
    Story(String),
    /// A feed's own screen.
    Feed(String),
    /// A page of the app's own (`add`, `several`, `preview`, `bundle:<key>`, `problems`, `hidden`, `shared`,
    /// `share:<feed>`, `youtube`).
    Page(String),
    /// A form.
    Form(forms::Kind),
}

/// Everything the screens keep while the app is open.
pub struct Ui {
    k: Kept,
    nav: Nav,
    shared: Shared,
    /// What Undo puts right.
    undo: Option<Undo>,
    /// The screens opened over the tabs, newest last.
    places: Vec<Place>,
    /// The places over the tabs were opened from Settings: closing the last one goes back there.
    over_settings: bool,
    /// Stories (or feeds and folders) selected.
    selected: Vec<String>,
    /// The open menu.
    menu: Menu,
    /// What a question is about.
    asking: String,
    /// What typed words are for.
    typing: String,
    /// The join link last opened with, so it opens Join Plenty Connect once.
    join_link_seen: String,
    /// A story shows beside the list (a wide screen).
    beside: bool,
    /// The ⋮ tapped is the story's beside the list.
    side_more: bool,
    /// The open form.
    form: Option<forms::Form>,
    /// The search on each tab.
    search: String,
    /// Folders opened on the Feeds tab.
    open_folders: HashSet<String>,
    /// The Feeds tab's sort.
    feeds_sort: String,
    /// The stories as the list shows them now (for Mark all as read and swiping to the next story).
    shown: Vec<String>,
    /// What Add a feed found and is showing.
    adding: screens::Adding,
    /// Checking now.
    checking: bool,
}

impl Ui {
    fn ctx(&self, phone: &dyn AppPhone) -> Ctx {
        let unlocked = self
            .k
            .all()
            .feeds
            .iter()
            .filter(|f| f.feed.url.to_ascii_lowercase().starts_with("http://"))
            .count();
        Ctx {
            app: news_logic::pages::app(),
            bar: BAR,
            accent: ACCENT,
            phone_country: phone.country(),
            phone_first_day: None,
            today: {
                jiff::Timestamp::from_millisecond(phone.now())
                    .ok()
                    .map(|t| t.to_zoned(news_logic::phone::tz(phone)).date())
                    .map(|d| (i32::from(d.year()), d.month() as u32, d.day() as u32))
                    .unwrap_or((2026, 1, 1))
            },
            licence: "GPL-3.0".into(),
            credits: news_logic::pages::credits(),
            internet: true,
            your_data: news_logic::pages::your_data(),
            lock: {
                let l = self.lock();
                (l.on, l.after_ms)
            },
            online: news_logic::pages::online(&self.k.settings, unlocked),
            privacy: phone.privacy(phone.now()),
        }
    }

    fn page(&self, phone: &dyn AppPhone) -> Page {
        let s = &self.k.settings;
        let all = self.k.all();
        let folders: Vec<(String, String)> = all
            .folders
            .iter()
            .map(|(id, f)| (id.clone(), f.name.clone()))
            .collect();
        let mut scopes = folders.clone();
        scopes.extend(
            all.feeds
                .iter()
                .map(|f| (f.key.clone(), f.feed.name.clone())),
        );
        let (_, _, _, _, bytes) = news_logic::data::stored(&self.k);
        let cache = self.k.cache();
        let stories = all.stories(&cache);
        let hidden_words = s.words("hidden_words");
        let x = news_logic::pages::Extra {
            today: &all.today,
            folders: &folders,
            scopes: &scopes,
            space: format!(
                "{:.1} MB",
                (bytes + news_logic::pictures::size(&news_logic::pictures::dir_of(&self.k))) as f64
                    / 1_048_576.0
            ),
            notifying: all.feeds.iter().filter(|f| f.feed.notify).count(),
            hidden_today: news::lists::hidden_today(&stories, &hidden_words).len(),
            h24: self.h24(phone),
        };
        self.nav
            .page(&self.shared, &self.ctx(phone), &|id| match id {
                plenty_ui::settings::ids::CONNECT => Some(settings::connect_page(self, phone)),
                plenty_ui::settings::ids::BACKUPS => Some(settings::backups_page(self, phone)),
                plenty_ui::settings::ids::PERMISSIONS => Some(settings::permissions_page(phone)),
                other => settings::other_sync_page(phone, other)
                    .or_else(|| news_logic::pages::own_page(other, s, &x)),
            })
    }

    /// Times on a 24-hour clock (Settings › Format, else the phone's region).
    fn h24(&self, phone: &dyn AppPhone) -> bool {
        plenty_ui::region::Region::new(self.shared.region.clone(), &phone.country(), None, None)
            .use_24_hour()
    }

    /// App lock, kept beside the shared settings.
    fn lock(&self) -> plenty_ui::lock::Lock {
        plenty_ui::lock::Lock::from_prefs(&self.k.state.shared)
    }

    /// Keeps the shared settings and App lock.
    fn keep_prefs(&mut self, lock: Option<&plenty_ui::lock::Lock>) {
        let l = lock.cloned().unwrap_or_else(|| self.lock());
        let mut m = self.shared.to_prefs();
        m.extend(l.to_prefs());
        self.k.state.shared = m;
        let _ = self.k.save();
    }

    /// The person on this phone.
    fn me(&mut self, phone: &dyn AppPhone) -> String {
        news_logic::act::me(&mut self.k, phone, joined(phone).map(|(id, _)| id))
    }
}

type St = Rc<RefCell<Ui>>;

pub(crate) fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    model(v.into_iter().map(SharedString::from).collect())
}

pub(crate) fn icon(name: &str) -> slint::Image {
    app_icon(name)
        .or_else(|| plenty_ui::icons::svg(name))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

fn tabs() -> ModelRc<Tab> {
    model(vec![
        Tab {
            label: w("nw_tab_today").into(),
            icon: icon("home"),
            action: false,
        },
        Tab {
            label: w("nw_tab_feeds").into(),
            icon: icon("rss"),
            action: false,
        },
        Tab {
            label: w("nw_tab_saved").into(),
            icon: icon("star"),
            action: false,
        },
        Tab {
            label: w("nw_tab_history").into(),
            icon: icon("history"),
            action: false,
        },
    ])
}

/// Where the background threads open what's kept, and the phone's zone (set at start).
static BG: std::sync::OnceLock<(std::path::PathBuf, String)> = std::sync::OnceLock::new();
/// One background change at a time.
static BG_ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The phone as a background thread sees it: the clock, the zone and the folder.
struct BgPhone {
    dir: std::path::PathBuf,
    zone: String,
}

impl Phone for BgPhone {
    fn now(&self) -> i64 {
        now_ms()
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn seed(&self) -> u64 {
        (now_ms() as u64).rotate_left(29) ^ 0x9E37_79B9
    }
    fn data_dir(&self) -> Option<std::path::PathBuf> {
        Some(self.dir.clone())
    }
}

/// Runs `f` away from the screen with its own opening of what's kept.
pub(crate) fn with_kept<R>(f: impl FnOnce(&mut Kept, &dyn Phone) -> R) -> Option<R> {
    let (dir, zone) = BG.get()?.clone();
    let _one = BG_ONE.lock().ok()?;
    let mut k = Kept::open(&dir).ok()?;
    let p = BgPhone { dir, zone };
    Some(f(&mut k, &p))
}

/// The look: the person's theme.
pub(crate) fn apply_look(win: &NewsWindow, st: &Ui, phone: &dyn AppPhone) {
    apply_theme(win, &st.shared.choices, phone.phone_dark(), BAR, ACCENT);
}

/// A message at the bottom; `undo` offers Undo.
pub(crate) fn say(win: &NewsWindow, text: &str, undo: bool) {
    win.set_message_undo(undo);
    win.set_message_action(w("nw_undo").into());
    win.set_message(text.into());
}

/// A message with its own button ("Things you remove go to the bin · Open the bin").
pub(crate) fn say_with(win: &NewsWindow, text: &str, button: &str) {
    win.set_message_undo(true);
    win.set_message_action(button.into());
    win.set_message(text.into());
}

/// Everything shown, again.
pub(crate) fn refresh(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    apply_look(win, st, phone);
    screens::swipes(win, st);
    match st.places.last().cloned() {
        None => screens::show_tabs(win, st, phone),
        Some(Place::Feed(key)) => screens::show_feed(win, st, phone, &key),
        Some(Place::Page(id)) => screens::show_page(win, st, phone, &id),
        _ => {}
    }
}

/// Opens a place over the tabs.
pub(crate) fn open(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, place: Place) {
    if st.places.last() != Some(&place) {
        if st.places.is_empty() {
            // the first one opened over Settings brings Settings back when it closes
            st.over_settings = win.get_screen() == 1;
        }
        st.places.push(place);
    }
    show_place(win, st, phone);
}

/// Shows the newest place (or the tabs).
pub(crate) fn show_place(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    win.set_selecting(false);
    st.selected.clear();
    phone.keep_screen_on(false);
    match st.places.last().cloned() {
        None if st.over_settings => {
            st.over_settings = false;
            win.set_screen(1);
            settings::show_settings(win, st, phone);
        }
        None => {
            st.beside = false;
            win.set_side_open(false);
            win.set_screen(0);
            refresh(win, st, phone);
        }
        // a story chosen on a wide list stays beside it (Plenty Core 0.33.0's two columns)
        Some(Place::Story(key)) if st.beside && st.places.len() == 1 => {
            win.set_screen(0);
            win.set_side_empty(w("nw_side_empty").into());
            win.set_side_open(true);
            screens::show_story(win, st, phone, &key);
        }
        Some(Place::Story(key)) => {
            win.set_screen(3);
            screens::show_story(win, st, phone, &key);
        }
        Some(Place::Feed(key)) => {
            win.set_screen(7);
            screens::show_feed(win, st, phone, &key);
        }
        Some(Place::Page(id)) => {
            win.set_screen(7);
            screens::show_page(win, st, phone, &id);
        }
        Some(Place::Form(_)) => {
            win.set_screen(8);
            forms::show(win, st);
        }
    }
}

/// Back from the newest place: a form with changes asks first.
pub(crate) fn back(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    if let Some(Place::Form(_)) = st.places.last() {
        if st.form.as_ref().is_some_and(forms::Form::changed) {
            ask(
                win,
                st,
                "leave_form",
                &w("nw_save_changes_q"),
                "",
                &w("nw_save"),
                &w("nw_dont_save"),
                false,
            );
            return;
        }
        st.form = None;
    }
    st.places.pop();
    // the bottom bar follows: a feed opened from Feeds comes back to Feeds
    show_place(win, st, phone);
}

/// A question; the answer goes to `screens::asked` with `about`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask(
    win: &NewsWindow,
    st: &mut Ui,
    about: &str,
    title: &str,
    text: &str,
    yes: &str,
    no: &str,
    danger: bool,
) {
    st.asking = about.to_string();
    win.set_ask_title(title.into());
    win.set_ask_text(text.into());
    win.set_ask_yes(yes.into());
    win.set_ask_no(no.into());
    win.set_ask_danger(danger);
    win.set_dialog(9);
}

/// A menu (⋮, sort): (action, words, ticked, danger) rows.
pub(crate) fn menu(
    win: &NewsWindow,
    st: &mut Ui,
    rows: Vec<(&str, String, bool, bool)>,
    at_action: bool,
) {
    st.menu = Menu {
        actions: rows.iter().map(|(a, ..)| (*a).to_string()).collect(),
    };
    win.set_menu_items(model(
        rows.into_iter()
            .map(|(_, t, ticked, danger)| MenuItem {
                title: t.into(),
                line: SharedString::new(),
                ticked,
                danger,
            })
            .collect(),
    ));
    win.set_menu_at_action(at_action);
    win.set_dialog(2);
}

/// Words to type (a folder's name, a hidden word).
pub(crate) fn type_words(
    win: &NewsWindow,
    st: &mut Ui,
    about: &str,
    title: &str,
    label: &str,
    text: &str,
) {
    st.typing = about.to_string();
    win.set_type_title(title.into());
    win.set_type_label(label.into());
    win.set_type_text(text.into());
    win.set_type_problem(SharedString::new());
    win.set_dialog(13);
}

/// A choice from a list (Move to folder, Sort): the answer goes to `screens::chose_own`.
pub(crate) fn choose(
    win: &NewsWindow,
    st: &mut Ui,
    about: &str,
    title: &str,
    options: Vec<String>,
    chosen: usize,
) {
    st.asking = about.to_string();
    st.nav.choosing = None;
    win.set_choice_title(title.into());
    win.set_choice_options(strings(options));
    win.set_choice_index(chosen as i32);
    win.set_dialog(1);
}

/// Starts the app on `win`.
pub fn run(win: &NewsWindow, phone: Rc<dyn AppPhone>) {
    let dir = phone
        .data_dir()
        .unwrap_or_else(|| std::env::temp_dir().join("news"));
    let Ok(k) = Kept::open(&dir) else {
        phone.log("start: the store couldn't open");
        return;
    };
    let _ = BG.set((dir.clone(), phone.zone()));
    let shared = Shared::from_prefs(&k.state.shared);
    // the privacy round at the start (Plenty Core 0.33.0)
    let _ = phone.privacy_apply(&shared);
    let st: St = Rc::new(RefCell::new(Ui {
        k,
        nav: Nav::default(),
        shared,
        undo: None,
        places: Vec::new(),
        over_settings: false,
        selected: Vec::new(),
        menu: Menu::default(),
        asking: String::new(),
        typing: String::new(),
        join_link_seen: String::new(),
        beside: false,
        side_more: false,
        form: None,
        search: String::new(),
        open_folders: HashSet::new(),
        feeds_sort: "order".into(),
        shown: Vec::new(),
        adding: screens::Adding::default(),
        checking: false,
    }));
    screens::words(win);
    win.set_tabs(tabs());
    {
        let mut s = st.borrow_mut();
        phone.secure_screen(s.shared.hide_screens);
        s.me(phone.as_ref());
        win.set_screen(if s.k.state.welcomed { 0 } else { 2 });
        refresh(win, &mut s, phone.as_ref());
    }
    if joined(phone.as_ref()).is_some() {
        phone.run_job(jobs::SYNC, true);
    }
    wire(win, &st, &phone);
    STATE.with(|s| *s.borrow_mut() = Some((st.clone(), phone.clone())));
    WINDOW.with(|w| *w.borrow_mut() = Some(win.as_weak()));
    {
        let weak = win.as_weak();
        wire_colour(win, move |key, colour| {
            let Some(win) = weak.upgrade() else { return };
            with_state(|s, phone| {
                s.shared
                    .set(key, &plenty_ui::settings::Value::Int(i64::from(colour)));
                s.keep_prefs(None);
                apply_look(&win, s, phone);
                settings::show_settings(&win, s, phone);
            });
        });
    }
    {
        let (st_get, st_put, w2, p2) = (st.clone(), st.clone(), win.as_weak(), phone.clone());
        wire_lock(
            win,
            move || st_get.try_borrow().map(|s| s.lock()).unwrap_or_default(),
            move |lock, outcome| {
                let Ok(mut s) = st_put.try_borrow_mut() else {
                    return;
                };
                s.keep_prefs(Some(&lock));
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        settings::show_settings(&win, &mut s, p2.as_ref());
                    }
                }
            },
            {
                let p3 = phone.clone();
                move |then| p3.ask_fingerprint(then)
            },
        );
    }
    phone.set_shortcuts();
    {
        let mut s = st.borrow_mut();
        let lock = s.lock();
        if lock.locks(phone.now()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
        screens::opened(win, &mut s, phone.as_ref());
        if s.k.state.welcomed {
            screens::check_now(win, &mut s, phone.as_ref(), false, None);
        }
    }
    // what's shared to the app while it's open, shortcuts and widgets; reading aloud ending
    let timer = slint::Timer::default();
    {
        let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_secs(1),
            move || {
                let (Some(win), Ok(mut s)) = (weak.upgrade(), st.try_borrow_mut()) else {
                    return;
                };
                screens::opened(&win, &mut s, phone.as_ref());
                if win.get_st_speaking() && !phone.speaking() {
                    win.set_st_speaking(false);
                }
            },
        );
    }
    std::mem::forget(timer);
}

fn wire(win: &NewsWindow, st: &St, phone: &Rc<dyn AppPhone>) {
    macro_rules! on {
        ($name:ident, |$w:ident, $s:ident, $p:ident $(, $a:ident : $t:ty)*| $body:block) => {{
            let (weak, st, phone) = (win.as_weak(), st.clone(), phone.clone());
            win.$name(move |$($a: $t),*| {
                let Some($w) = weak.upgrade() else { return Default::default() };
                let Ok(mut guard) = st.try_borrow_mut() else { return Default::default() };
                let $s: &mut Ui = &mut guard;
                let $p: &dyn AppPhone = phone.as_ref();
                $body
            });
        }};
    }
    on!(on_refresh, |win, st, phone| {
        refresh(&win, st, phone);
    });
    on!(on_back, |win, st, phone| {
        back(&win, st, phone);
    });
    on!(on_side_more, |win, st, phone| {
        st.side_more = true;
        screens::more_tapped(&win, st, phone);
        st.side_more = false;
    });
    on!(on_tab_chosen, |win, st, phone, i: i32| {
        st.beside = false;
        win.set_side_open(false);
        win.set_tab(i);
        st.places.clear();
        st.over_settings = false;
        st.search.clear();
        win.set_search_text(SharedString::new());
        win.set_chip(0);
        win.set_screen(0);
        refresh(&win, st, phone);
    });
    on!(on_settings_opened, |win, st, phone| {
        st.nav = Nav::default();
        win.set_screen(1);
        settings::show_settings(&win, st, phone);
    });
    on!(on_undo, |win, st, phone| {
        screens::undo(&win, st, phone);
    });
    on!(on_add_tapped, |win, st, phone| {
        screens::add_tapped(&win, st, phone);
    });
    on!(on_more_tapped, |win, st, phone| {
        screens::more_tapped(&win, st, phone);
    });
    on!(on_sort_tapped, |win, st, phone| {
        screens::sort_tapped(&win, st, phone);
    });
    on!(on_searched, |win, st, phone, t: SharedString| {
        st.search = t.to_string();
        refresh(&win, st, phone);
    });
    on!(on_chip_chosen, |win, st, phone, i: i32| {
        win.set_chip(i);
        refresh(&win, st, phone);
    });
    on!(on_card_button, |win, st, phone| {
        screens::card_button(&win, st, phone);
    });
    on!(on_story_tapped, |win, st, phone, id: SharedString| {
        screens::story_tapped(&win, st, phone, &id);
    });
    on!(on_story_held, |win, st, phone, id: SharedString| {
        screens::story_held(&win, st, phone, &id);
    });
    on!(on_story_swiped, |win,
                          st,
                          phone,
                          id: SharedString,
                          right: bool| {
        screens::story_swiped(&win, st, phone, &id, right);
    });
    on!(on_story_passed, |win, st, phone, id: SharedString| {
        screens::story_passed(&win, st, phone, &id);
    });
    on!(on_pulled, |win, st, phone| {
        screens::pulled(&win, st, phone);
    });
    on!(on_st_step, |win, st, phone, by: i32| {
        screens::story_step(&win, st, phone, by);
    });
    on!(on_tm_step, |win, st, phone, part: i32, by: i32| {
        settings::time_step(&win, st, phone, part, by);
    });
    on!(on_tm_half, |win, st, phone, pm: bool| {
        settings::time_half(&win, st, phone, pm);
    });
    on!(on_tm_done, |win, st, phone| {
        settings::time_done(&win, st, phone);
    });
    on!(on_feed_tapped, |win, st, phone, id: SharedString| {
        screens::feed_tapped(&win, st, phone, &id);
    });
    on!(on_feed_held, |win, st, phone, id: SharedString| {
        screens::feed_held(&win, st, phone, &id);
    });
    on!(on_select_done, |win, st, phone| {
        st.selected.clear();
        win.set_selecting(false);
        refresh(&win, st, phone);
    });
    on!(on_select_action, |win, st, phone, what: SharedString| {
        screens::select_action(&win, st, phone, &what);
    });
    // a story
    on!(on_st_moved, |win, st, phone, p: i32| {
        let _ = (win, phone);
        if let Some(Place::Story(key)) = st.places.last().cloned() {
            news_logic::act::set_position(&mut st.k, &key, f64::from(p));
        }
    });
    on!(on_st_link, |win, st, phone, u: SharedString| {
        let _ = (win, st);
        phone.open_link(&plenty_links::clean::clean(&u).url);
    });
    on!(on_st_action, |win, st, phone, i: i32| {
        screens::story_action(&win, st, phone, i);
    });
    on!(on_st_card_tapped, |win, st, phone| {
        screens::story_card(&win, st, phone);
    });
    on!(on_st_speak_stopped, |win, st, phone| {
        let _ = st;
        phone.stop_speaking();
        win.set_st_speaking(false);
    });
    on!(on_rd_look, |win,
                     st,
                     phone,
                     size: f32,
                     font: i32,
                     spacing: i32,
                     keep_on: bool| {
        screens::reader_look(&win, st, phone, size, font, spacing, keep_on);
    });
    // pages and forms
    on!(on_pg_tapped, |win, st, phone, id: SharedString| {
        screens::page_tapped(&win, st, phone, &id);
    });
    on!(on_pg_button, |win, st, phone, id: SharedString| {
        screens::page_button(&win, st, phone, &id);
    });
    on!(on_pg_main_tapped, |win, st, phone| {
        screens::page_main(&win, st, phone);
    });
    on!(on_pg_typed, |win, st, phone, t: SharedString| {
        st.adding.text = t.to_string();
        // typing a name narrows your own feeds and the bundles shown below the box
        if let Some(Place::Page(id)) = st.places.last().cloned() {
            if id == "add" {
                screens::show_page(&win, st, phone, &id);
            }
        }
    });
    on!(on_fm_text, |win, st, phone, i: i32, t: SharedString| {
        let _ = phone;
        forms::set_text(&win, st, i.max(0) as usize, &t);
    });
    on!(on_fm_switch, |win, st, phone, i: i32, on: bool| {
        let _ = phone;
        forms::set_switch(&win, st, i.max(0) as usize, on);
    });
    on!(on_fm_open, |win, st, phone, i: i32| {
        forms::open_field(&win, st, phone, i.max(0) as usize);
    });
    on!(on_fm_look, |win, st, phone| {
        let _ = phone;
        forms::look_changed(&win, st);
    });
    on!(on_fm_save, |win, st, phone| {
        forms::save(&win, st, phone);
    });
    // first open
    on!(on_fo_start, |win, st, phone| {
        news_logic::act::welcomed(&mut st.k);
        win.set_screen(0);
        win.set_tab(0);
        refresh(&win, st, phone);
    });
    on!(on_fo_backup, |win, st, phone| {
        st.nav = Nav::default();
        st.nav.open(plenty_ui::settings::ids::YOUR_DATA);
        win.set_screen(1);
        settings::show_settings(&win, st, phone);
    });
    on!(on_fo_join, |win, st, phone| {
        let _ = st;
        settings::open_join(&win, phone);
    });
    on!(on_help_web, |win, st, phone| {
        let _ = (st, &win);
        phone.open_link(&plenty_ui::help::web_page(&news_logic::pages::app()));
    });
    on!(on_fb_sent, |win,
                     st,
                     phone,
                     email: bool,
                     message: SharedString,
                     add: bool| {
        let _ = st;
        let form = plenty_ui::feedback::Form::new(
            &news_logic::pages::app(),
            &settings::feedback_details(phone),
        );
        let link = if email {
            form.email(&message, add)
        } else {
            form.github(&message, add)
        };
        match link {
            Some(l) => phone.open_link(&l),
            None => say(&win, &w("plenty_core_feedback_empty"), false),
        }
    });
    on!(on_fo_privacy, |win, st, phone| {
        let _ = (win, st);
        phone.open_link("https://apps.plentysoftware.org/privacy/");
    });
    // Settings
    on!(on_settings_back, |win, st, phone| {
        if st.nav.back() {
            settings::show_settings(&win, st, phone);
        } else {
            win.set_screen(if st.k.state.welcomed { 0 } else { 2 });
            show_place(&win, st, phone);
        }
    });
    on!(
        on_settings_searched,
        |win, st, phone, text: SharedString| {
            st.nav.query = text.to_string();
            settings::show_settings(&win, st, phone);
        }
    );
    on!(on_settings_tapped, |win, st, phone, s: i32, r: i32| {
        settings::settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
    });
    on!(
        on_settings_toggled,
        |win, st, phone, s: i32, r: i32, _on: bool| {
            settings::settings_tapped(&win, st, phone, s.max(0) as usize, r.max(0) as usize);
        }
    );
    on!(on_chose, |win, st, phone, i: i32| {
        let pick = (i >= 0).then_some(i as usize);
        if st.nav.choosing.is_some() {
            if let Some((key, v)) = st.nav.chose(pick) {
                settings::set_value(&win, st, phone, &key, &v);
            }
        } else if let Some(p) = pick {
            screens::chose_own(&win, st, phone, p);
        }
    });
    on!(on_chips_toggled, |win, st, phone, i: i32| {
        settings::chips_toggled(&win, st, phone, i.max(0) as usize);
    });
    on!(on_bin_restored, |win, st, phone, i: i32| {
        if let Some((id, _, _)) = st.k.bin().get(i.max(0) as usize).cloned() {
            news_logic::act::put_back(&st.k, phone, &[id]);
        }
        settings::show_bin(&win, st);
    });
    on!(on_bin_empty, |win, st, phone| {
        let _ = st.k.store.empty_bin(phone.now(), true);
        settings::show_bin(&win, st);
    });
    // menus, questions, typing
    on!(on_menu_picked, |win, st, phone, i: i32| {
        if let Some(a) = st.menu.actions.get(i.max(0) as usize).cloned() {
            screens::menu_action(&win, st, phone, &a);
        }
    });
    on!(on_asked, |win, st, phone, yes: bool| {
        screens::asked(&win, st, phone, yes);
    });
    on!(on_typed_done, |win, st, phone, text: SharedString| {
        screens::typed(&win, st, phone, &text);
    });
    on!(on_qr_closed, |win, st, phone| {
        let _ = (win, st, phone);
        settings::code_closed();
    });
}

/// Now, in ms since 1970.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
