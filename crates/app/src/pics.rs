//! Pictures in stories and on Today's top story (design handover §5.1, §5.16, §8.2, §8.4): fetched away from the
//! screen through `news_logic::pictures` (Going online › Pictures in stories, the feed's own choice or Settings ›
//! Pictures, 15 MB at most, tracking pixels never fetched, cached on this phone), decoded with Plenty Core's
//! `plenty_ui::picture` and made smaller for the screen, and kept in memory while News is open.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use crate::{AppPhone, NewsWindow, Ui};

thread_local! {
    /// Pictures ready to show, by address.
    static READY: RefCell<HashMap<String, slint::Image>> = RefCell::new(HashMap::new());
    /// Addresses already asked for while News is open (fetching, or they didn't come).
    static ASKED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

/// The longest side a picture is shown at (a phone's screen, sharp at 3 × on 390 px).
const MAX_SIDE: u32 = 1200;
/// Pictures kept in memory at once.
const KEPT: usize = 48;

/// A picture's full address: `//host/p.jpg` takes https, a relative one is read against the story's page.
pub fn address(src: &str, page: Option<&str>) -> String {
    let src = src.trim();
    if src.starts_with("//") {
        return format!("https:{src}");
    }
    match page {
        Some(p) if !src.contains("://") => plenty_web::resolve(p, src),
        _ => src.to_string(),
    }
}

/// A picture ready to show.
pub fn ready(url: &str) -> Option<slint::Image> {
    READY.with(|r| r.borrow().get(url).cloned())
}

/// Whether pictures load now for a feed's stories (its own Pictures choice, else Settings; Wi-Fi from the phone).
pub fn allowed(st: &Ui, phone: &dyn AppPhone, feed: &str) -> bool {
    let all = st.k.all();
    let choice = all.feed(feed).and_then(|f| f.feed.pictures.clone());
    news_logic::pictures::may_load(&st.k.settings, choice.as_deref(), phone.unmetered())
}

/// Fetches the pictures not ready yet, then runs `then` on the screen's thread when any came.
pub fn fetch(
    st: &Ui,
    phone: &dyn AppPhone,
    urls: Vec<String>,
    then: impl FnOnce(&NewsWindow, &mut Ui, &dyn AppPhone) + Send + 'static,
) {
    let todo: Vec<String> = urls
        .into_iter()
        .filter(|u| news_logic::pictures::fetchable(u))
        .filter(|u| ready(u).is_none() && ASKED.with(|a| a.borrow_mut().insert(u.clone())))
        .collect();
    if todo.is_empty() {
        return;
    }
    let Some(net) = phone.net() else { return };
    let dir = news_logic::pictures::dir_of(&st.k);
    let unlocked = st.k.settings.on("online_unlocked");
    std::thread::spawn(move || {
        let how = plenty_ui::picture::Read {
            max_side: MAX_SIDE,
            upright: true,
        };
        let mut got = Vec::new();
        for u in todo {
            let Some(bytes) = news_logic::pictures::get(&dir, net.as_ref(), &u, unlocked) else {
                continue;
            };
            let Ok(p) = plenty_ui::picture::decode(&bytes, &how) else {
                continue;
            };
            // a tracking pixel after all (1 × 1 or 2 × 2): never shown
            if p.width <= 2 && p.height <= 2 {
                continue;
            }
            got.push((u, p.width, p.height, p.to_rgba()));
        }
        if got.is_empty() {
            return;
        }
        crate::later(move |win, st, phone| {
            READY.with(|r| {
                let mut r = r.borrow_mut();
                if r.len() + got.len() > KEPT {
                    r.clear();
                }
                for (u, w, h, px) in got {
                    let buf =
                        slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, w, h);
                    r.insert(u, slint::Image::from_rgba8(buf));
                }
            });
            then(win, st, phone);
        });
    });
}

/// Forgets what's in memory (Clear stored pictures).
pub fn forget() {
    READY.with(|r| r.borrow_mut().clear());
    ASKED.with(|a| a.borrow_mut().clear());
}
