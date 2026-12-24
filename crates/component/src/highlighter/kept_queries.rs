//! Compiled highlighting rules, shared by every highlighter of a language.
//!
//! Compiling the rules of one language can take 90 ms, and an app that shows many files makes a
//! new highlighter for each of them, on its main thread.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
};

use gpui::SharedString;
use tree_sitter::Query;

use super::highlighter::CompiledHighlightQuery;

/// The queries [`super::SyntaxHighlighter`] is built from.
pub(super) struct HighlighterQueries {
    /// The injections, locals and highlights as one query, with the injections turned off.
    pub(super) query: Arc<Query>,
    pub(super) injections_query: Option<Arc<Query>>,
    pub(super) locals_pattern_index: usize,
    pub(super) highlights_pattern_index: usize,
}

/// Every query compiled so far, kept for as long as the registry they came from.
#[derive(Default)]
pub(super) struct KeptQueries {
    pub(super) of_highlighters: KeptByLanguage<HighlighterQueries>,
    pub(super) of_injections: KeptByLanguage<CompiledHighlightQuery>,
}

/// One value per language, by its canonical name. It counts only for the registry generation it
/// was made in, since a registration can change the rules or the grammar behind a name.
pub(super) struct KeptByLanguage<T>(Mutex<HashMap<SharedString, (u64, Arc<T>)>>);

impl<T> Default for KeptByLanguage<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<T> KeptByLanguage<T> {
    pub(super) fn get(&self, language: &SharedString, generation: u64) -> Option<Arc<T>> {
        self.lock()
            .get(language)
            .filter(|(made_in, _)| *made_in == generation)
            .map(|(_, value)| value.clone())
    }

    /// Keep `value`. `generation` is the one read before the language's rules were.
    pub(super) fn keep(&self, language: SharedString, generation: u64, value: T) -> Arc<T> {
        let value = Arc::new(value);
        self.lock().insert(language, (generation, value.clone()));
        value
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<SharedString, (u64, Arc<T>)>> {
        self.0.lock().unwrap_or_else(|error| error.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_value_is_shared_until_something_is_registered() {
        let kept = KeptByLanguage::default();
        let name = SharedString::from("quill");
        assert!(kept.get(&name, 0).is_none());
        let first = kept.keep(name.clone(), 0, "rules");
        assert!(Arc::ptr_eq(&kept.get(&name, 0).unwrap(), &first));
        assert!(kept.get(&name, 1).is_none());
    }
}
