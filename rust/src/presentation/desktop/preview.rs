//! Preview runs the existing formatting services using explicitly synthetic data.
use crate::{application::use_cases::help_text, domain::services::UserService, locales};
use teloxide::types::User;
pub const COMMANDS: [(&str, &str); 7] = [
    ("/start", "Знакомство и выбор языка"),
    ("/info_user", "Ваш ID, профиль и факты о номере"),
    ("/language", "Один из шести языков"),
    ("/help", "Всё, что умеет бот"),
    ("/random_number", "Число из диапазона"),
    ("/random_choice", "Один вариант из списка"),
    ("/test", "Самопроверка бота"),
];
pub fn text(command: usize, lang: &str) -> String {
    let locale = locales::get_locale(lang);
    let result = match command {
        0 => format!(
            "{}\n\n{}\n\n{}",
            locale.greeting(Some("Alex")),
            locale.get("welcome_description"),
            locale.get("select_language")
        ),
        1 => {
            let user:User=serde_json::from_value(serde_json::json!({"id":100000001,"is_bot":false,"first_name":"Alex","last_name":"Example","username":"alex_demo","language_code":lang})).expect("static preview fixture must be valid");
            UserService::new().format_user_info(&user, None, |key| locale.get(key))
        }
        2 => locale.get("select_language").into(),
        3 => help_text(&locale),
        4 => locale.get("random_number_prompt").into(),
        5 => locale.get("random_choice_prompt").into(),
        _ => format!(
            "{}\n\n{}\n{}\n{}",
            locale.get("test_title"),
            locale.get("test_status"),
            locale.get("test_translations"),
            locale.get("test_formatting")
        ),
    };
    result
        .replace("<pre>", "")
        .replace("<b>", "")
        .replace("</b>", "")
        .replace("</pre>", "")
        .replace("<code>", "")
        .replace("</code>", "")
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::locales::LANGUAGES;
    #[test]
    fn every_existing_command_has_a_preview_in_every_language() {
        for (lang, ..) in LANGUAGES {
            for command in 0..COMMANDS.len() {
                assert!(!text(command, lang).is_empty());
            }
        }
    }
    #[test]
    fn user_preview_contains_only_the_fixed_demo_identity() {
        for (lang, ..) in LANGUAGES {
            let result = text(1, lang);
            assert!(result.contains("100000001"));
            assert!(result.contains("alex_demo"));
            assert!(!result.contains("<code>"));
        }
    }
}
