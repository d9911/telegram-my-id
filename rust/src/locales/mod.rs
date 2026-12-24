//! Texts of the bot. `LANGUAGES` is the only list of languages: menus and checks read it.
pub mod en;
pub mod es;
pub mod ja;
pub mod ko;
pub mod ru;
pub mod zh;

use std::collections::HashMap;

pub type Translations = HashMap<&'static str, &'static str>;

/// Code, name of the language in itself, and the text of its button.
pub const LANGUAGES: [(&str, &str, &str); 6] = [
    ("ru", "Русский", "🇷🇺 Русский"),
    ("en", "English", "🇺🇸 English"),
    ("es", "Español", "🇪🇸 Español"),
    ("ko", "한국어", "🇰🇷 한국어"),
    ("ja", "日本語", "🇯🇵 日本語"),
    ("zh", "简体中文", "🇨🇳 简体中文"),
];

pub fn is_supported(code: &str) -> bool {
    LANGUAGES.iter().any(|(known, ..)| *known == code)
}

pub struct Locale {
    pub translations: Translations,
}

impl Locale {
    pub fn get(&self, key: &str) -> &'static str {
        // Все ключи должны существовать в переводах; пустая строка означает ошибку программиста.
        self.translations.get(key).copied().unwrap_or_else(|| {
            eprintln!("Warning: Translation key '{}' not found", key);
            ""
        })
    }

    /// Greeting by name, or without it when Telegram gives no sender.
    pub fn greeting(&self, name: Option<&str>) -> String {
        match name {
            Some(name) => self.get("greeting").replace("{name}", name),
            None => self.get("welcome_message").to_owned(),
        }
    }
}

pub fn get_locale(lang: &str) -> Locale {
    let translations = match lang {
        "ru" => ru::get_translations(),
        "es" => es::get_translations(),
        "ko" => ko::get_translations(),
        "ja" => ja::get_translations(),
        "zh" => zh::get_translations(),
        _ => en::get_translations(), // По умолчанию английский
    };
    Locale { translations }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_the_same_keys_and_no_empty_texts() {
        let english = en::get_translations();
        for (code, ..) in LANGUAGES {
            let texts = get_locale(code).translations;
            assert_eq!(texts.len(), english.len(), "{code}");
            for key in english.keys() {
                assert!(
                    texts.get(key).is_some_and(|text| !text.is_empty()),
                    "{code}: {key}"
                );
            }
        }
    }
}
