use std::collections::BTreeSet;

use serde_json::{Value, json};

const LINE_END: u8 = b'\n';

pub(crate) struct Listed {
    pub(crate) key: &'static str,
    pub(crate) most: usize,
    pub(crate) may_be_kept: fn(&str) -> bool,
}

impl Listed {
    pub(crate) fn read(&self, written: &[u8]) -> Option<Vec<String>> {
        let kept = serde_json::from_slice::<Value>(written).ok()?;
        let items = kept
            .get(self.key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str);
        Some(self.kept_once(items))
    }

    pub(crate) fn written(&self, items: &[String]) -> Vec<u8> {
        let kept = self.kept_once(items.iter().map(String::as_str));
        let mut bytes = json!({ self.key: kept }).to_string().into_bytes();
        bytes.push(LINE_END);
        bytes
    }

    fn kept_once<'a>(&self, items: impl Iterator<Item = &'a str>) -> Vec<String> {
        let mut seen = BTreeSet::new();
        items
            .filter(|item| (self.may_be_kept)(item))
            .filter(|item| seen.insert(*item))
            .take(self.most)
            .map(str::to_owned)
            .collect()
    }
}
