// Service для работы с локализацией
// Инкапсулирует логику определения языка пользователя

// В Rust структура (struct) - это как class в TypeScript/PHP, но без методов по умолчанию
// Arc - это Atomic Reference Counter, умный указатель для многопоточности
// Аналогично shared_ptr в C++ или просто ссылка в JS (но с подсчетом ссылок)
pub struct LocaleService {
    // В Rust поля структуры приватные по умолчанию
    // pub делает их публичными (как public в TypeScript)
}

// impl - блок реализации методов для структуры (как методы класса)
impl LocaleService {
    // new() - конструктор (паттерн в Rust)
    // Self - это как this.constructor в JS, но для типа
    pub fn new() -> Self {
        Self {}
    }

    // Определяет язык пользователя на основе его языка в Telegram
    // &str - это строковый срез (как string в TypeScript, но без владения)
    // Option<&str> - это как string | null в TypeScript
    pub fn detect_language(&self, user_lang: Option<&str>) -> &'static str {
        // Telegram присылает и "es", и "es-MX", и "zh-hans": важна первая часть кода.
        let primary = user_lang
            .and_then(|code| code.split(['-', '_']).next())
            .unwrap_or_default()
            .to_ascii_lowercase();
        crate::locales::LANGUAGES
            .iter()
            .map(|(code, ..)| *code)
            .find(|code| *code == primary)
            .unwrap_or("en") // По умолчанию английский
    }
}

// Default trait - позволяет использовать LocaleService::default()
// Это как default parameters в конструкторе
impl Default for LocaleService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::LocaleService;

    #[test]
    fn regional_codes_use_their_language_and_unknown_ones_use_english() {
        let service = LocaleService::new();
        for (code, expected) in [
            ("es-419", "es"),
            ("zh-hans", "zh"),
            ("ja", "ja"),
            ("de", "en"),
        ] {
            assert_eq!(service.detect_language(Some(code)), expected);
        }
        assert_eq!(service.detect_language(None), "en");
    }
}
