use crate::model::Lang;

/// Pick a string in the current language. UI strings stay next to the widget that uses them.
pub fn t(lang: Lang, vi: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Vi => vi,
        Lang::En => en,
    }
}

/// Pick an owned string (for formatted text).
pub fn ts(lang: Lang, vi: String, en: String) -> String {
    match lang {
        Lang::Vi => vi,
        Lang::En => en,
    }
}
