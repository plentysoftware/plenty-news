//! A made-up phone and network for the logic's tests: a fixed clock, a Keystore that "seals" by putting a mark in
//! front, and answers served from a table.

use std::cell::RefCell;
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;

use crate::keep::Kept;
use crate::phone::{Net, Notice, Phone, Reply};

/// The made-up phone.
pub struct Fake {
    /// Where things are kept.
    pub dir: PathBuf,
    /// Now.
    pub now: std::cell::Cell<i64>,
    jobs: RefCell<Vec<String>>,
    /// Notifications shown.
    pub shown: RefCell<Vec<Notice>>,
}

impl Fake {
    /// A fake phone with an empty store in a temporary folder (keep the folder alive while the test runs).
    pub fn kept() -> (tempfile::TempDir, Kept, Fake) {
        let d = tempfile::tempdir().unwrap_or_else(|_| std::process::abort());
        let k = Kept::open(d.path()).unwrap_or_else(|_| std::process::abort());
        let f = Fake {
            dir: d.path().to_path_buf(),
            now: std::cell::Cell::new(1_797_375_600_000),
            jobs: RefCell::new(Vec::new()),
            shown: RefCell::new(Vec::new()),
        };
        (d, k, f)
    }

    /// The jobs asked for (`<job>@<secs>`, `cancel <job>`, `wake <id>@<ms>`).
    pub fn jobs(&self) -> Vec<String> {
        self.jobs.borrow().clone()
    }

    /// Forgets the jobs asked for so far.
    pub fn clear_jobs(&self) {
        self.jobs.borrow_mut().clear();
    }
}

impl Phone for Fake {
    fn now(&self) -> i64 {
        self.now.get()
    }
    fn zone(&self) -> String {
        "Australia/Brisbane".into()
    }
    fn seed(&self) -> u64 {
        self.now.get() as u64 ^ 0x5EED
    }
    fn data_dir(&self) -> Option<PathBuf> {
        Some(self.dir.clone())
    }
    fn run_in(&self, job: &str, secs: i64) {
        self.jobs.borrow_mut().push(format!("{job}@{secs}"));
    }
    fn cancel_job(&self, job: &str) {
        self.jobs.borrow_mut().push(format!("cancel {job}"));
    }
    fn wake_at(&self, id: &str, at: Option<i64>) {
        let at = at.map_or("none".to_string(), |a| a.to_string());
        self.jobs.borrow_mut().push(format!("wake {id}@{at}"));
    }
    fn show(&self, n: &Notice) {
        self.shown.borrow_mut().push(n.clone());
    }
    fn run_job(&self, job: &str, _network: bool) {
        self.jobs.borrow_mut().push(job.to_string());
    }
    fn seal(&self, plain: &[u8]) -> Option<Vec<u8>> {
        Some([b"KS:".as_slice(), plain].concat())
    }
    fn open_sealed(&self, sealed: &[u8]) -> Option<Vec<u8>> {
        sealed.strip_prefix(b"KS:").map(<[u8]>::to_vec)
    }
}

/// A made-up network: (address → answer).
#[derive(Default)]
pub struct FakeNet {
    /// The answers.
    pub pages: HashMap<String, Reply>,
}

impl FakeNet {
    /// Serves `body` at `url` as a 200.
    pub fn page(&mut self, url: &str, body: &str, content_type: &str) {
        self.pages.insert(
            url.to_string(),
            Reply {
                status: 200,
                body: body.as_bytes().to_vec(),
                content_type: content_type.into(),
                ..Default::default()
            },
        );
    }
}

impl Net for FakeNet {
    fn get(
        &self,
        url: &str,
        _max: u64,
        _plain: Option<&str>,
        _h: &[(&str, &str)],
    ) -> Option<Reply> {
        self.pages.get(url).cloned()
    }
    fn resolve(&self, _host: &str) -> Option<Vec<IpAddr>> {
        Some(vec![IpAddr::from([93, 184, 216, 34])])
    }
}
