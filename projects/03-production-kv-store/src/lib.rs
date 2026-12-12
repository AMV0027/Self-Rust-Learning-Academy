use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Debug, Default, Clone)]
pub struct KvStore {
    inner: Arc<RwLock<HashMap<String, String>>>,
}

impl KvStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&self, key: String, value: String) {
        let mut map = self.inner.write().expect("rwlock poisoned");
        map.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let map = self.inner.read().expect("rwlock poisoned");
        map.get(key).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_and_get() {
        let store = KvStore::new();
        store.set("hello".to_string(), "world".to_string());
        assert_eq!(store.get("hello").as_deref(), Some("world"));
        assert_eq!(store.get("missing"), None);
    }
}
