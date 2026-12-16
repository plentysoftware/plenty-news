//! The forms (design handover 5.12, 5.23, 5.24): Add a feed by hand (with a login sealed on this phone), Change feed,
//! and New folder / Change folder with ThingLook's picker. One pinned button; leaving with changes asks once.

use news_logic::{act, fill, w};
use slint::{Color, SharedString};

use crate::{model, open, prefix, say, show_place, AppPhone, FormField, NewsWindow, Place, Ui};

/// Which form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Add a feed by hand.
    ByHand,
    /// Change feed (its key).
    ChangeFeed(String),
    /// New folder (and what chose it: `move`, `pv_folder`, `fm_folder`).
    NewFolder(Option<String>),
    /// Change folder (its id).
    ChangeFolder(String),
}

/// One field.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// 0 words, 1 a password, 2 a switch, 3 a row that opens a choice, 4 a note.
    pub kind: i32,
    /// What it holds.
    pub key: &'static str,
    /// Its label.
    pub label: String,
    /// Its words (or the chosen value's id for a row).
    pub value: String,
    /// What a row shows.
    pub shown: String,
    /// A line under it.
    pub hint: String,
    /// A switch.
    pub on: bool,
}

fn field(kind: i32, key: &'static str, label: &str, value: &str, hint: &str) -> Field {
    Field {
        kind,
        key,
        label: label.into(),
        value: value.into(),
        shown: value.into(),
        hint: hint.into(),
        on: false,
    }
}

fn switch(key: &'static str, label: &str, hint: &str, on: bool) -> Field {
    Field {
        on,
        ..field(2, key, label, "", hint)
    }
}

/// The open form.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    /// Which.
    pub kind: Kind,
    /// Its fields.
    pub fields: Vec<Field>,
    /// The fields as they were.
    pub was: Vec<Field>,
    /// The folder's colour and icon (ThingLook's indexes).
    pub colour: i32,
    /// The icon.
    pub icon: i32,
    was_look: (i32, i32),
}

impl Form {
    /// Something changed.
    pub fn changed(&self) -> bool {
        self.fields != self.was || (self.colour, self.icon) != self.was_look
    }

    fn get(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.key == key)
    }

    fn text(&self, key: &str) -> String {
        self.get(key)
            .map(|f| f.value.trim().to_string())
            .unwrap_or_default()
    }

    fn on(&self, key: &str) -> bool {
        self.get(key).is_some_and(|f| f.on)
    }
}

fn start(
    win: &NewsWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    kind: Kind,
    fields: Vec<Field>,
    look: (i32, i32),
) {
    st.form = Some(Form {
        kind: kind.clone(),
        was: fields.clone(),
        fields,
        colour: look.0,
        icon: look.1,
        was_look: look,
    });
    win.set_fm_problem(SharedString::new());
    open(win, st, phone, Place::Form(kind));
}

/// Shows the open form.
pub fn show(win: &NewsWindow, st: &Ui) {
    let Some(f) = &st.form else { return };
    let (title, main) = match &f.kind {
        Kind::ByHand => (w("nw_by_hand"), w("nw_add_feed_button")),
        Kind::ChangeFeed(_) => (w("nw_change_feed"), w("nw_save")),
        Kind::NewFolder(_) => (w("nw_new_folder"), w("nw_add_folder")),
        Kind::ChangeFolder(_) => (w("nw_change_folder"), w("nw_save")),
    };
    win.set_fm_title(title.into());
    win.set_fm_main(main.into());
    let login = f.on("login");
    win.set_fm_fields(model(
        f.fields
            .iter()
            .filter(|x| login || !matches!(x.key, "user" | "password" | "login_note"))
            .map(|x| FormField {
                kind: x.kind,
                key: x.key.into(),
                label: x.label.clone().into(),
                value: if x.kind == 3 {
                    x.shown.clone()
                } else {
                    x.value.clone()
                }
                .into(),
                hint: x.hint.clone().into(),
                on: x.on,
            })
            .collect(),
    ));
    let folder = matches!(f.kind, Kind::NewFolder(_) | Kind::ChangeFolder(_));
    win.set_fm_folder(folder);
    if folder {
        let cs = plenty_ui::things::COLOURS;
        let c = |v: u32| Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8);
        win.set_fm_colours(model(cs.iter().map(|x| c(x.1)).collect()));
        win.set_fm_icon_colours(model(
            (0..cs.len())
                .map(|i| c(plenty_ui::things::icon_colour(i)))
                .collect(),
        ));
        win.set_fm_colour_spoken(crate::strings(
            (0..cs.len())
                .map(|i| plenty_ui::things::colour_spoken(i, i as i32 == f.colour))
                .collect(),
        ));
        win.set_fm_icon_spoken(crate::strings(
            plenty_ui::things::ICONS
                .iter()
                .enumerate()
                .map(|(i, k)| plenty_ui::things::icon_spoken(k, i as i32 == f.icon))
                .collect(),
        ));
        win.set_fm_colour(f.colour);
        win.set_fm_icon(f.icon);
    }
}

fn folder_shown(st: &Ui, id: &str) -> String {
    st.k.all()
        .folder(id)
        .map(|f| f.name.clone())
        .unwrap_or_else(|| w("nw_none"))
}

/// Add a feed by hand.
pub fn open_by_hand(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let fields = vec![
        field(0, "url", &w("nw_feed_address"), "", ""),
        field(0, "name", &w("nw_name"), "", &w("nw_name_hint")),
        field(3, "folder", &w("nw_folder"), "", ""),
        switch("login", &w("nw_needs_login"), "", false),
        field(0, "user", &w("nw_username"), "", ""),
        field(1, "password", &w("nw_password"), "", ""),
        field(4, "login_note", &w("nw_login_line"), "", ""),
    ];
    let mut fs = fields;
    if let Some(f) = fs.iter_mut().find(|f| f.key == "folder") {
        f.shown = w("nw_none");
    }
    start(win, st, phone, Kind::ByHand, fs, (0, 0));
}

fn choice_words(v: &Option<String>, pairs: &[(&str, &str)]) -> String {
    match v {
        None => w("nw_same_as_settings"),
        Some(x) => pairs
            .iter()
            .find(|(k, _)| k == x)
            .map(|(_, words)| w(words))
            .unwrap_or_else(|| x.clone()),
    }
}

const PICTURES: &[(&str, &str)] = &[
    ("always", "nw_always"),
    ("wifi", "nw_only_wifi"),
    ("never", "nw_never"),
];
const OPEN_IN: &[(&str, &str)] = &[("reader", "nw_reader_view"), ("website", "nw_website")];

/// Change feed.
pub fn open_change_feed(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    let all = st.k.all();
    let Some(row) = all.feed(key) else { return };
    let f = &row.feed;
    let login = st.k.login(phone, key);
    let mut folder = field(
        3,
        "folder",
        &w("nw_folder"),
        f.folder.as_deref().unwrap_or(""),
        "",
    );
    folder.shown = f
        .folder
        .as_deref()
        .map(|id| folder_shown(st, id))
        .unwrap_or_else(|| w("nw_none"));
    let mut pictures = field(
        3,
        "pictures",
        &w("nw_pictures"),
        f.pictures.as_deref().unwrap_or(""),
        "",
    );
    pictures.shown = choice_words(&f.pictures, PICTURES);
    let mut open_in = field(
        3,
        "open_in",
        &w("nw_open_in"),
        f.open_in.as_deref().unwrap_or(""),
        "",
    );
    open_in.shown = choice_words(&f.open_in, OPEN_IN);
    let mut fields = vec![
        field(0, "name", &w("nw_name"), &f.name, ""),
        folder,
        switch(
            "full",
            &w("nw_get_full"),
            &w("nw_get_full_line"),
            f.full_story,
        ),
        pictures,
        open_in,
        switch(
            "hidden",
            &w("nw_hide_from_today"),
            &w("nw_hide_today_line"),
            f.hidden_from_today,
        ),
        field(
            0,
            "words",
            &w("nw_feed_hidden_words"),
            &f.hidden_words.join(", "),
            "",
        ),
        switch("notify", &w("nw_tell_new"), "", f.notify),
        field(0, "url", &w("nw_feed_address"), &f.url, ""),
    ];
    if f.by_hand {
        fields.push(switch("login", &w("nw_needs_login"), "", login.is_some()));
        let (u, p) = login.unwrap_or_default();
        fields.push(field(0, "user", &w("nw_username"), &u, ""));
        fields.push(field(1, "password", &w("nw_password"), &p, ""));
        fields.push(field(4, "login_note", &w("nw_login_line"), "", ""));
    }
    start(
        win,
        st,
        phone,
        Kind::ChangeFeed(key.to_string()),
        fields,
        (0, 0),
    );
}

/// New folder: the folder icon in the next colour along (handover 5.24).
pub fn open_new_folder(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, about: Option<String>) {
    let colour = plenty_ui::things::colour_index(&act::next_colour(&st.k)).unwrap_or(0) as i32;
    let fields = vec![field(0, "name", &w("nw_name"), "", "")];
    start(win, st, phone, Kind::NewFolder(about), fields, (colour, 0));
}

/// Change folder.
pub fn open_change_folder(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let Some(f) = st.k.all().folder(id).cloned() else {
        return;
    };
    let colour = plenty_ui::things::colour_index(&f.colour).unwrap_or(0) as i32;
    let icon = plenty_ui::things::icon_index(&f.icon).unwrap_or(0) as i32;
    let fields = vec![field(0, "name", &w("nw_name"), &f.name, "")];
    start(
        win,
        st,
        phone,
        Kind::ChangeFolder(id.to_string()),
        fields,
        (colour, icon),
    );
}

/// Words typed in a field.
pub fn set_text(win: &NewsWindow, st: &mut Ui, i: usize, t: &str) {
    let _ = win;
    if let Some(f) = shown_field(st, i) {
        f.value = t.to_string();
    }
}

/// A switch in a field.
pub fn set_switch(win: &NewsWindow, st: &mut Ui, i: usize, on: bool) {
    let login = shown_field(st, i).map(|f| {
        f.on = on;
        f.key == "login"
    });
    if login == Some(true) {
        show(win, st);
    }
}

/// The field at a row as shown (the login's fields are left out while the switch is off).
fn shown_field(st: &mut Ui, i: usize) -> Option<&mut Field> {
    let f = st.form.as_mut()?;
    let login = f.on("login");
    f.fields
        .iter_mut()
        .filter(|x| login || !matches!(x.key, "user" | "password" | "login_note"))
        .nth(i)
}

/// A row that opens a choice.
pub fn open_field(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone, i: usize) {
    let _ = phone;
    let Some(key) = shown_field(st, i).map(|f| f.key) else {
        return;
    };
    match key {
        "folder" => crate::screens::choose_folder(win, st, "fm_folder"),
        "pictures" | "open_in" => {
            let pairs = if key == "pictures" { PICTURES } else { OPEN_IN };
            let mut options = vec![w("nw_same_as_settings")];
            options.extend(pairs.iter().map(|(_, x)| w(x)));
            crate::choose(
                win,
                st,
                &format!("fm_{key}"),
                &w(if key == "pictures" {
                    "nw_pictures"
                } else {
                    "nw_open_in"
                }),
                options,
                0,
            );
            // the answer comes to chose_field through screens::chose_own's fall-through
            st.asking = format!("fm_{key}");
        }
        _ => {}
    }
}

/// A folder chosen for the form.
pub fn folder_chosen(win: &NewsWindow, st: &mut Ui, folder: Option<String>) {
    let shown = folder
        .as_deref()
        .map(|id| folder_shown(st, id))
        .unwrap_or_else(|| w("nw_none"));
    if let Some(f) = st
        .form
        .as_mut()
        .and_then(|f| f.fields.iter_mut().find(|x| x.key == "folder"))
    {
        f.value = folder.unwrap_or_default();
        f.shown = shown;
    }
    show(win, st);
}

/// A choice for Pictures or Open stories in (0: Same as Settings).
pub fn chose_field(win: &NewsWindow, st: &mut Ui, key: &str, i: usize) {
    let pairs = if key == "pictures" { PICTURES } else { OPEN_IN };
    let v = if i == 0 {
        None
    } else {
        pairs.get(i - 1).map(|(k, _)| (*k).to_string())
    };
    let shown = choice_words(&v, pairs);
    if let Some(f) = st
        .form
        .as_mut()
        .and_then(|f| f.fields.iter_mut().find(|x| x.key == key))
    {
        f.value = v.unwrap_or_default();
        f.shown = shown;
    }
    show(win, st);
}

/// ThingLook's picker changed.
pub fn look_changed(win: &NewsWindow, st: &mut Ui) {
    if let Some(f) = st.form.as_mut() {
        f.colour = win.get_fm_colour();
        f.icon = win.get_fm_icon();
    }
    show(win, st);
}

fn opt(s: String) -> Option<String> {
    Some(s).filter(|x| !x.is_empty())
}

/// The pinned button.
pub fn save(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.form.clone() else { return };
    let colour_key = plenty_ui::things::COLOURS
        .get(f.colour.max(0) as usize)
        .map(|c| c.0)
        .unwrap_or("green");
    let icon_key = plenty_ui::things::ICONS
        .get(f.icon.max(0) as usize)
        .copied()
        .unwrap_or("folder");
    match &f.kind {
        Kind::ByHand => {
            let url = news::check::from_feed_scheme(&f.text("url"));
            if url.is_empty()
                || news::check::may_fetch(&url, true, true) == news::check::Allowed::NotWeb
            {
                win.set_fm_problem(w("nw_find_nothing").into());
                win.set_dialog(0);
                return;
            }
            let _ = st.me(phone);
            let name = opt(f.text("name")).unwrap_or_else(|| news::check::short_address(&url));
            let folder = opt(f.text("folder"));
            match act::subscribe(
                &mut st.k,
                phone,
                &url,
                &name,
                folder.as_deref(),
                false,
                true,
            ) {
                Ok(key) => {
                    if f.on("login") {
                        let (u, p) = (f.text("user"), f.text("password"));
                        st.k.set_login(phone, &key, Some((u.as_str(), p.as_str())));
                    }
                    say(win, &fill("nw_subscribed", &[&name]), false);
                    finish(win, st, phone);
                    crate::screens::check_now(win, st, phone, true, Some(key));
                }
                Err(_) => {
                    win.set_fm_problem(fill("nw_already", &[&name]).into());
                }
            }
        }
        Kind::ChangeFeed(key) => {
            let words: Vec<String> = f
                .text("words")
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            let url = f.text("url");
            act::change_feed(&st.k, phone, key, |x| {
                x.name = opt(f.text("name")).unwrap_or_else(|| x.name.clone());
                x.folder = opt(f.text("folder"));
                x.full_story = f.on("full");
                x.pictures = opt(f.text("pictures"));
                x.open_in = opt(f.text("open_in"));
                x.hidden_from_today = f.on("hidden");
                x.hidden_words = words.clone();
                x.notify = f.on("notify");
                if !url.is_empty() {
                    x.url = url.clone();
                }
            });
            if f.get("login").is_some() {
                let login = f.on("login").then(|| (f.text("user"), f.text("password")));
                st.k.set_login(
                    phone,
                    key,
                    login.as_ref().map(|(u, p)| (u.as_str(), p.as_str())),
                );
            }
            if f.on("notify") {
                phone.ask("notifications");
            }
            finish(win, st, phone);
        }
        Kind::NewFolder(about) => {
            let name = f.text("name");
            if name.is_empty() {
                win.set_fm_problem(w("nw_name").into());
                return;
            }
            let _ = st.me(phone);
            let id = act::new_folder(
                &mut st.k,
                phone,
                &prefix(phone),
                &name,
                icon_key,
                colour_key,
            );
            finish(win, st, phone);
            match about.as_deref() {
                Some("move") => {
                    let feeds: Vec<String> = st
                        .selected
                        .iter()
                        .filter_map(|s| s.strip_prefix("feed:"))
                        .map(str::to_string)
                        .collect();
                    act::move_feeds(&st.k, phone, &feeds, Some(id.as_str()));
                    st.selected.clear();
                    win.set_selecting(false);
                    crate::refresh(win, st, phone);
                }
                Some("pv_folder") => {
                    st.adding.folder = Some(id);
                    crate::screens::show_page(win, st, phone, "preview");
                }
                Some("fm_folder") => folder_chosen(win, st, Some(id)),
                _ => {}
            }
        }
        Kind::ChangeFolder(id) => {
            let name = f.text("name");
            act::change_folder(&st.k, phone, id, |x| {
                if !name.is_empty() {
                    x.name = name.clone();
                }
                x.icon = icon_key.to_string();
                x.colour = colour_key.to_string();
            });
            finish(win, st, phone);
        }
    }
}

fn finish(win: &NewsWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.form = None;
    win.set_dialog(0);
    st.places.pop();
    show_place(win, st, phone);
}
