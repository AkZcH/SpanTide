use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::span::Span;

#[derive(Clone)]
pub struct SpanStore {
    inner: Arc<Mutex<HashMap<String, Vec<Span>>>>,
}

impl SpanStore {
    pub fn new() -> Self {
        SpanStore {
            inner: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn insert(&self, span: Span) {
        let mut map = self.inner.lock().unwrap();
        map.entry(span.trace_id.clone())
            .or_insert_with(Vec::new)
            .push(span);
    }

    pub fn get_trace(&self, trace_id: &str) -> Option<Vec<Span>> {
        let map = self.inner.lock().unwrap();
        map.get(trace_id).cloned()
    }

    pub fn all_traces(&self) -> Vec<(String, Vec<Span>)> {
        let map = self.inner.lock().unwrap();
        map.iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    pub fn count(&self) -> usize {
        let map = self.inner.lock().unwrap();
        map.len()
    }
}