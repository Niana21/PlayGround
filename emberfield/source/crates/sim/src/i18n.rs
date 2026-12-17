use crate::save::Language;
use std::{collections::BTreeMap, sync::OnceLock};
pub fn catalog(lang: Language) -> &'static BTreeMap<String, String> {
    static RU: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    static EN: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let (lock, text) = match lang {
        Language::Ru => (&RU, include_str!("../../../assets/i18n/ru.json")),
        Language::En => (&EN, include_str!("../../../assets/i18n/en.json")),
    };
    lock.get_or_init(|| serde_json::from_str(text).expect("validated embedded localization"))
}
pub fn tr(lang: Language, key: &str) -> &'static str {
    catalog(lang)
        .get(key)
        .or_else(|| catalog(Language::En).get(key))
        .map_or("[missing translation]", String::as_str)
}
pub fn format(lang: Language, key: &str, args: &[(&str, String)]) -> String {
    let mut text = tr(lang, key).to_owned();
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}
