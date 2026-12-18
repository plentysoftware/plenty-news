//! On Android: the app's start, the shell's hooks (background jobs: checking feeds, sync, the daily backup and
//! clean-up; the Today and unread widgets; notifications) and the phone's side of the logic's `Phone` and the screens'
//! [`crate::AppPhone`], all through Plenty Core's shell.

use std::net::IpAddr;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use news_logic::keep::Kept;
use news_logic::phone::{jobs, Net, Notice, Phone, Reply, CHANNELS};
use news_logic::{sync, w};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_shell::widget::{WidgetRow, WidgetView};
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};

use crate::NewsWindow;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();
/// One change at a time from the hooks.
static HOOKS: Mutex<()> = Mutex::new(());

/// The widgets' providers (one-line stubs of plenty-shell's `PlentyWidget`).
const TODAY_WIDGET: &str = "org.plentysoftware.news.TodayWidget";
const UNREAD_WIDGET: &str = "org.plentysoftware.news.UnreadWidget";

fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(news_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: news_logic::APP.into(),
                version: news_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

fn channels(p: &ShellPhone) {
    use plenty_shell::notify::{make_channel, Channel, Importance};
    for (id, name) in CHANNELS {
        let importance = if id == "news.reading" {
            Importance::Low
        } else {
            Importance::Default
        };
        let _ = make_channel(p, &Channel::new(id, &w(name), importance));
    }
}

/// The network: Plenty Core's `fetch_answer` (each redirect handed back, 304 an answer) and the system's look-up.
pub struct ShellNet;

impl Net for ShellNet {
    fn get(
        &self,
        url: &str,
        max_bytes: u64,
        plain_host: Option<&str>,
        headers: &[(&str, &str)],
    ) -> Option<Reply> {
        let limits = plenty_sync::http::FetchLimits {
            connect: std::time::Duration::from_secs(6),
            total: std::time::Duration::from_secs(20),
            max_bytes,
        };
        let a = plenty_sync::http::fetch_answer(url, limits, headers, plain_host).ok()?;
        Some(Reply {
            status: a.status,
            location: a.location,
            body: a.body,
            content_type: a.content_type,
            etag: a.etag,
            last_modified: a.last_modified,
            retry_after: a.retry_after,
        })
    }
    fn resolve(&self, host: &str) -> Option<Vec<IpAddr>> {
        plenty_sync::net::system_resolve(host)
    }
}

/// The shell's phone, as the logic and the screens ask of it.
struct Android<'a>(&'a ShellPhone);

fn random() -> u64 {
    use std::io::Read;
    let mut b = [0u8; 8];
    let ok = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .is_ok();
    if ok {
        u64::from_le_bytes(b)
    } else {
        crate::now_ms() as u64
    }
}

fn sealer(p: &ShellPhone) -> Option<plenty_shell::secret::KeystoreSealer> {
    plenty_shell::secret::KeystoreSealer::named(p, "plenty_news_logins").ok()
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        crate::now_ms()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn seed(&self) -> u64 {
        random()
    }
    fn data_dir(&self) -> Option<PathBuf> {
        self.0.files().map(|f| f.join("rust"))
    }
    fn show(&self, n: &Notice) {
        let note = plenty_shell::notify::Notice {
            id: n.id,
            channel: n.channel.clone(),
            title: n.title.clone(),
            text: n.text.clone(),
            open: n.open.clone(),
            actions: n.actions.clone(),
            ..plenty_shell::notify::Notice::default()
        };
        let _ = plenty_shell::notify::show_notice(self.0, &note);
    }
    fn hide(&self, id: i32) {
        let _ = plenty_shell::notify::cancel(self.0, id);
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(5),
            network,
        );
    }
    fn run_in(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(60)),
            false,
        );
    }
    fn cancel_job(&self, job: &str) {
        let _ = plenty_shell::background::cancel(self.0, job);
    }
    fn wake_at(&self, id: &str, at: Option<i64>) {
        // News' only quiet wake-up: the list is replaced as a whole
        let dues: Vec<plenty_shell::alarm::Due> = at
            .map(|at| plenty_shell::alarm::Due::new(id, at))
            .into_iter()
            .collect();
        let _ = plenty_shell::alarm::plan_due(self.0, &dues);
    }
    fn every(&self, job: &str, minutes: i64, wifi: bool, charging: bool) {
        let name = format!("{job}_every");
        if minutes > 0 {
            let _ = plenty_shell::background::schedule_needing(
                self.0,
                &name,
                plenty_shell::background::When::Every(minutes.max(15)),
                plenty_shell::background::Needs {
                    network: true,
                    wifi,
                    charging,
                },
            );
        } else {
            let _ = plenty_shell::background::cancel(self.0, &name);
        }
    }
    fn widgets_changed(&self) {
        let _ = plenty_shell::widget::refresh(self.0, TODAY_WIDGET);
        let _ = plenty_shell::widget::refresh(self.0, UNREAD_WIDGET);
    }
    fn seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
        use plenty_sync::phone::keep::Sealer;
        sealer(self.0)?.seal(plain).ok()
    }
    fn open_sealed(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        use plenty_sync::phone::keep::Sealer;
        sealer(self.0)?.open(sealed)
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

impl crate::AppPhone for Android<'static> {
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn keep_screen_on(&self, on: bool) {
        let _ = plenty_shell::screen::keep_on(self.0, on);
    }
    fn ask(&self, permission: &str) {
        if permission == "notifications" && !plenty_shell::notify::allowed(self.0) {
            let _ =
                plenty_shell::permission::ask(self.0, &[plenty_shell::permission::NOTIFICATIONS]);
        }
    }
    fn notifications_allowed(&self) -> bool {
        plenty_shell::notify::allowed(self.0)
    }
    fn phone_dark(&self) -> bool {
        plenty_shell::screen::phone_dark(self.0)
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn net(&self) -> Option<Arc<dyn Net>> {
        Some(Arc::new(ShellNet))
    }
    fn unmetered(&self) -> bool {
        plenty_shell::media::unmetered(self.0)
    }
    fn join_link_opened(&self) -> Option<String> {
        plenty_shell::widget::opened_link(self.0, "plentyconnect")
    }
    fn join_host(&self) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let p: &'static ShellPhone = self.0;
        let host = plenty_shell::join::ShellJoin::new(
            p,
            &w("app_name"),
            move || client(p).is_some_and(|c| c.is_joined() && !c.needs_rejoin()),
            move |link, _now| {
                let c = client(p).ok_or_else(|| w("plenty_connect_bad_link"))?;
                let name = plenty_shell::phone::device_name(p);
                c.join(&link, &name, None).map_err(|e| e.message)?;
                let _ = slint::invoke_from_event_loop(|| {
                    let Some(win) = crate::window() else { return };
                    crate::with_state(|st, phone| crate::settings::joined_now(&win, st, phone));
                });
                Ok(())
            },
        )
        .with_syncs(vec![w("nw_syncs")]);
        Some(Rc::new(host))
    }
    fn about_phone(&self) -> (String, i32, String) {
        let sdk = plenty_shell::phone::sdk(self.0);
        (
            crate::settings::android_version(sdk),
            sdk,
            plenty_shell::phone::device_name(self.0),
        )
    }
    fn clear_sent(&self) {
        plenty_shell::privacy_round::clear_sent();
    }
    fn privacy_apply(&self, shared: &plenty_ui::shared::Shared) -> Option<String> {
        privacy_on(self.0, shared)
    }
    fn privacy(&self, now: i64) -> plenty_ui::privacy::Privacy {
        let offset = jiff::Timestamp::from_millisecond(now)
            .map(|t| i64::from(t.to_zoned(news_logic::phone::tz(self)).offset().seconds()) * 1000)
            .unwrap_or(0);
        plenty_shell::privacy_round::privacy(
            plenty_shell::privacy_round::online_pieces(true),
            plenty_shell::privacy_round::genuine(self.0),
            now,
            offset,
        )
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            let path = plenty_shell::files::shared_file(self.0, name)
                .ok_or_else(|| w("plenty_move_failed"))?;
            std::fs::write(&path, bytes).map_err(|_| w("plenty_move_failed"))?;
            paths.push((path, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty News")
    }
    fn share_text(&self, title: &str, text: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, text);
    }
    fn copy_text(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty News", text);
    }
    fn paste_text(&self) -> Option<String> {
        plenty_shell::files::paste_text(self.0)
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p: &'static ShellPhone = self.0;
        let _ =
            plenty_shell::files::pick(
                p,
                &plenty_shell::files::Pick::Create(mime.into(), name.into()),
                move |got| {
                    then(got.is_some_and(|address| {
                        plenty_shell::files::write(p, &address, &bytes).is_ok()
                    }))
                },
            );
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn pick_file(&self, mime: &str, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let p: &'static ShellPhone = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::Open(mime.into()),
            move |got| {
                then(
                    got.and_then(|address| plenty_shell::files::read(p, &address).ok())
                        .filter(|b| b.len() < 64 * 1024 * 1024),
                );
            },
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(bool) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(matches!(a, plenty_shell::biometric::Answer::Yes))
        });
    }
    fn add_widget(&self, which: &str) -> bool {
        let class = if which == "today" {
            TODAY_WIDGET
        } else {
            UNREAD_WIDGET
        };
        plenty_shell::widget::can_pin(self.0) && plenty_shell::widget::request_pin(self.0, class)
    }
    fn opened_at(&self) -> Option<String> {
        static FIRST: AtomicBool = AtomicBool::new(true);
        if !FIRST.swap(false, Ordering::SeqCst) && !FRESH.swap(false, Ordering::SeqCst) {
            return None;
        }
        plenty_shell::widget::opened_at(self.0, &[])
    }
    fn opened_shared(&self) -> Option<(String, Option<String>)> {
        static FIRST: AtomicBool = AtomicBool::new(true);
        let first = FIRST.swap(false, Ordering::SeqCst);
        if !first && !plenty_shell::widget::took_new_intent(self.0) {
            return None;
        }
        // a new intent was taken: opened_at and opened_file may read it too
        FRESH.store(true, Ordering::SeqCst);
        FILE_FRESH.store(true, Ordering::SeqCst);
        if let Some(link) = plenty_shell::widget::opened_link(self.0, "feed")
            .or_else(|| plenty_shell::widget::opened_link(self.0, "rss"))
        {
            return Some((link, None));
        }
        let text = plenty_shell::widget::opened_text(self.0)?;
        Some((text, plenty_shell::widget::opened_subject(self.0)))
    }
    fn opened_file(&self) -> Option<Vec<u8>> {
        static FIRST: AtomicBool = AtomicBool::new(true);
        if !FIRST.swap(false, Ordering::SeqCst) && !FILE_FRESH.swap(false, Ordering::SeqCst) {
            return None;
        }
        let address = plenty_shell::widget::opened_link(self.0, "content")?;
        plenty_shell::files::read(self.0, &address)
            .ok()
            .filter(|b| b.len() < 16 * 1024 * 1024)
    }
    fn set_shortcuts(&self) {
        let list = [
            (
                "add-feed",
                w("nw_shortcut_add"),
                "plenty_notification",
                "add-feed",
            ),
            (
                "saved",
                w("nw_shortcut_saved"),
                "plenty_notification",
                "saved",
            ),
        ];
        let refs: Vec<(&str, &str, &str, &str)> = list
            .iter()
            .map(|(a, b, c, d)| (*a, b.as_str(), *c, *d))
            .collect();
        let _ = plenty_shell::widget::set_shortcuts(self.0, &refs);
    }
    fn speak(&self, title: &str, lines: &[String]) -> bool {
        let reading = plenty_shell::speech::Reading {
            lines: lines.to_vec(),
            voice: String::new(),
            speed: 1.0,
            pause_ms: 400,
            channel: "news.reading".into(),
            title: title.into(),
            stop: w("nw_stop"),
        };
        plenty_shell::speech::speak(self.0, &reading).is_ok()
    }
    fn stop_speaking(&self) {
        let _ = plenty_shell::speech::stop(self.0);
    }
    fn speaking(&self) -> bool {
        plenty_shell::speech::speaking(self.0)
    }
    fn other_sync_status(&self) -> Option<plenty_ui::settings::OtherSync> {
        let keep = sync_keep(self.0)?;
        let now = crate::now_ms();
        let s = keep.status();
        let paired = keep
            .pairs(now)
            .into_iter()
            .map(|p| plenty_ui::settings::Paired {
                last: s.pair_sync.get(&p.id).copied().unwrap_or(0),
                problem: s.pair_problem.get(&p.id).cloned(),
                name: p.name,
            })
            .collect();
        Some(plenty_ui::settings::OtherSync {
            app: w("app_name"),
            phone: true,
            folder: false,
            paired,
            running: plenty_sync::phone::runner::running(&keep),
            folder_name: None,
            lock: keep.lock().name().into(),
            folder_last: 0,
            folder_problem: None,
            every: 60,
            now,
        })
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, String>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(w("plenty_sync_no_wifi")));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let now = crate::now_ms;
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    news_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    news_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(
                r.map(|n| {
                    if n.is_empty() {
                        w("plenty_sync_phone")
                    } else {
                        n
                    }
                })
                .map_err(|e| match e {
                    PairProblem::NoWifi => w("plenty_sync_no_wifi"),
                    PairProblem::NotACode => w("plenty_sync_not_a_code"),
                    PairProblem::OtherApp(a) => news_logic::fill("plenty_sync_other_app", &[&a]),
                    PairProblem::CantConnect => w("plenty_sync_cant_connect"),
                    PairProblem::Itself => w("plenty_sync_itself"),
                    PairProblem::Stopped => String::new(),
                    PairProblem::NotPaired => w("plenty_sync_not_paired"),
                }),
            );
        });
    }
    fn other_sync(&self, manual: bool, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let p: &'static ShellPhone = self.0;
        std::thread::spawn(move || {
            let ran = other_sync_here(
                p,
                if manual {
                    plenty_sync::phone::runner::NOW_MS
                } else {
                    plenty_sync::phone::runner::BACKGROUND_MS
                },
                manual,
            );
            then(ran.problem);
        });
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn unpair(&self, row: usize) {
        if let Some(keep) = sync_keep(self.0) {
            if let Some(p) = keep.pairs(crate::now_ms()).into_iter().nth(row) {
                keep.remove_pair(&p.id, true, crate::now_ms());
            }
        }
    }
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, move |got| {
            then(got)
        });
    }
    fn backup_to_folder(&self, k: &Kept, tree: &str) -> Result<(), String> {
        backup_to_tree(self.0, k, tree)
    }
}

/// A new intent was taken by `opened_shared`, so `opened_at` and `opened_file` read it as well.
static FRESH: AtomicBool = AtomicBool::new(false);
static FILE_FRESH: AtomicBool = AtomicBool::new(false);

fn kept(p: &ShellPhone) -> Option<Kept> {
    Kept::open(&p.files()?.join("rust")).ok()
}

/// A backup into the folder the person picked, keeping the newest 7 there.
fn backup_to_tree(p: &ShellPhone, k: &Kept, tree: &str) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    use std::io::Write;
    let android = Android(p);
    let bytes = news_logic::data::book_bytes(k);
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let name = news_logic::data::backup_name(&android);
    let mut out = folder.write(None, &name).map_err(|e| e.to_string())?;
    out.write_all(&bytes).map_err(|e| e.to_string())?;
    drop(out);
    let mut names: Vec<String> = folder
        .list(None)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| l.name)
        .filter(|n| n.starts_with("plenty-news-"))
        .collect();
    names.sort();
    while names.len() > 7 {
        let old = names.remove(0);
        let _ = folder.remove(None, &old);
    }
    Ok(())
}

fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return runner::Ran::default();
    };
    let Ok(_one) = HOOKS.lock() else {
        return runner::Ran::default();
    };
    let Some(k) = kept(p) else {
        return runner::Ran::default();
    };
    let joined = client(p).is_some_and(|c| c.is_joined());
    let store = news_logic::devices::Phones {
        store: &k.store,
        joined,
    };
    let name = plenty_shell::phone::device_name(p);
    let app = App {
        app: news_logic::devices::APP,
        name: &name,
        collections: vec![news::COLLECTION.to_string()],
        store: &store,
        phone: true,
        folder: false,
        files: true,
    };
    let open = |_: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder>> { None };
    let ran = runner::run(
        &keep,
        &app,
        &wifi,
        &open,
        &|| None,
        listen_ms,
        manual,
        &crate::now_ms,
    );
    if keep.is_set_up(crate::now_ms()) {
        let _ = plenty_shell::background::schedule(
            p,
            news_logic::devices::JOB,
            plenty_shell::background::When::Once(news_logic::devices::next_in(crate::now_ms(), 60)),
            false,
        );
    }
    ran
}

/// Background jobs: checking feeds, a sync, the daily backup and clean-up.
/// The privacy round (Plenty Core 0.33.0): News goes online (feeds, pictures, Plenty Connect) and shares files.
fn privacy_on(p: &ShellPhone, shared: &plenty_ui::shared::Shared) -> Option<String> {
    plenty_shell::privacy_round::start(p.files(), plenty_shell::privacy_round::online_pieces(true));
    plenty_shell::privacy_round::apply(shared)
}

fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // the privacy round before a background job (offline mode, the proxy, What this app sent)
    if let Some(k) = kept(p) {
        let _ = privacy_on(p, &plenty_ui::shared::Shared::from_prefs(&k.state.shared));
    }
    if job == news_logic::devices::JOB {
        let _ = other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        return true;
    }
    let Ok(_one) = HOOKS.lock() else { return false };
    let android = Android(p);
    if job.starts_with(jobs::SYNC) {
        if let (Some(c), Some(mut k)) = (client(p).filter(|c| c.is_joined()), kept(p)) {
            let _ = sync::round(&c, &mut k, &android);
        }
    }
    if job.starts_with(jobs::CHECK) {
        if let Some(k) = kept(p) {
            let _ = news_logic::fetch::check(&k, &android, &ShellNet, false, None);
        }
    }
    if job.starts_with(jobs::DIGEST) {
        if let Some(k) = kept(p) {
            news_logic::fetch::digest(&k, &android);
            // and tomorrow's, under the other name: this job keeps running
            news_logic::fetch::plan_digest(&k, &android, Some(job));
        }
    }
    if let (Some(mut k), Some(files)) = (kept(p), p.files()) {
        news_logic::fetch::clean_up(&mut k, &android);
        let dir = files.join("rust").join("backups");
        let last = std::fs::read_dir(&dir)
            .ok()
            .and_then(|d| {
                d.filter_map(|e| e.ok()?.metadata().ok()?.modified().ok())
                    .max()
            })
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        if news_logic::data::backup_due(last, crate::now_ms()) {
            let _ = news_logic::data::daily_backup(&k, &android, &dir);
            if !k.state.backup_tree.is_empty() {
                let _ = backup_to_tree(p, &k, &k.state.backup_tree);
            }
        }
    }
    true
}

/// A notification's buttons: Save, Mark as read, Mark all as read (handover 5.31). The notification goes once done.
fn notification_hook(action: &str, note: i32, p: &ShellPhone) {
    let Ok(_one) = HOOKS.lock() else { return };
    let android = Android(p);
    if let Some(k) = kept(p) {
        if news_logic::fetch::press(&k, &android, action) {
            android.hide(note);
            android.widgets_changed();
        }
    }
}

/// The two widgets: Today (stories) and the unread count.
fn widget_hook(widget: i32, _tap: Option<&str>, p: &ShellPhone) -> Option<WidgetView> {
    let k = kept(p)?;
    let android = Android(p);
    let provider = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    if provider == UNREAD_WIDGET {
        let n = news_logic::widgets::unread(&k);
        return Some(
            WidgetView::new("nw_widget")
                .text("title", &n.to_string())
                .text("empty", &w("nw_unread_stories"))
                .shown("add", false)
                .open("title", "today")
                .open("empty", "today")
                .rows("list", "nw_widget_row", Vec::new())
                .empty("list", "empty"),
        );
    }
    let (title, stories) = news_logic::widgets::today_widget(&k, &android, 20);
    let rows: Vec<WidgetRow> = stories
        .iter()
        .map(|s| {
            WidgetRow::new()
                .text("name", &s.title)
                .text("line", &s.line)
                .shown("progress", false)
                .open("name_box", &format!("story:{}", s.key))
        })
        .collect();
    Some(
        WidgetView::new("nw_widget")
            .text("title", &title)
            .open("title", "today")
            .open("add", "check")
            .spoken("add", &w("nw_check_now"))
            .rows("list", "nw_widget_row", rows)
            .empty("list", "empty")
            .text("empty", &w("nw_widget_empty")),
    )
}

fn door_hook(_p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    None
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    channels(phone);
    if let Ok(win) = NewsWindow::new() {
        let android = Android(phone);
        if let Some(k) = kept(phone) {
            let s = &k.settings;
            android.every(
                jobs::CHECK,
                s.check_minutes(),
                s.on("wifi_only"),
                s.on("charging_only"),
            );
        }
        android.every(jobs::DAILY, 24 * 60, false, false);
        if let Some(k) = kept(phone) {
            news_logic::fetch::plan_digest(&k, &android, None);
        }
        if client(phone).is_some_and(|c| c.is_joined()) {
            android.every(jobs::SYNC, 15, false, false);
        }
        crate::run(&win, Rc::new(Android(phone)));
        let _ = slint::ComponentHandle::run(&win);
    }
}

/// Quiet wake-ups: the day's notification at its time (Android's alarm, which comes while the phone sleeps, where a
/// background job can wait until the app is next seen). After a restart, a clock or time-zone change or an update,
/// it is planned again.
fn alarm_hook(event: &plenty_shell::alarm::Event, p: &ShellPhone) {
    use plenty_shell::alarm::Event;
    let due = match event {
        Event::Due { id } if id == jobs::DIGEST => true,
        Event::Reset { .. } => false,
        _ => return,
    };
    let Ok(_one) = HOOKS.lock() else { return };
    let android = Android(p);
    if let Some(k) = kept(p) {
        if due {
            news_logic::fetch::digest(&k, &android);
        }
        news_logic::fetch::plan_digest(&k, &android, None);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    alarm: alarm_hook,
}
