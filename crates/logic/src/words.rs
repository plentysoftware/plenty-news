//! Plenty News' words (`words/en.json`, plain Australian English, design handover 2.0.0). Every word the logic or the
//! app gives a person comes from here or from Plenty Core. `%1$s`, `%2$s`… are filled in order.

use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str::<serde_json::Value>(include_str!("../words/en.json"))
            .ok()
            .and_then(|v| v.get("words").and_then(|w| w.as_object()).cloned())
            .map(|o| {
                o.into_iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// Whether there's a word for `key`.
pub fn has(key: &str) -> bool {
    table().contains_key(key)
}

/// A word by its key. A missing key gives the key itself (a mistake a test catches, never a crash).
pub fn w(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

/// Every key.
pub fn keys() -> Vec<String> {
    let mut k: Vec<String> = table().keys().cloned().collect();
    k.sort();
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_file_reads() {
        assert!(keys().len() > 100);
        for k in keys() {
            assert!(k.starts_with("nw_") || k.starts_with("app_"), "{k}");
            let v = w(&k).to_lowercase();
            assert!(!v.contains(" user"), "{k}: say people");
            assert!(!v.contains("error code"), "{k}");
        }
        assert_eq!(w("no_such_word"), "no_such_word");
    }
}
