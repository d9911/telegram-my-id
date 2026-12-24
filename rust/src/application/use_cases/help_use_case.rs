//! Help in the language of the user. The order follows `domain::entities::Command`.
use crate::locales::Locale;

const COMMANDS: [(&str, &str); 7] = [
    ("/start", "start_desc"),
    ("/info_user", "info_user_desc"),
    ("/help", "help_desc"),
    ("/language", "language_desc"),
    ("/test", "test_desc"),
    ("/random_number", "random_number_desc"),
    ("/random_choice", "random_choice_desc"),
];

pub fn help_text(locale: &Locale) -> String {
    let commands = COMMANDS.map(|(command, key)| format!("{command} — {}", locale.get(key)));
    format!("{}\n\n{}", locale.get("help_title"), commands.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::entities::Command, locales::get_locale};
    use teloxide::utils::command::BotCommands;

    #[test]
    fn help_lists_every_command_in_the_language_of_the_user() {
        for lang in crate::locales::LANGUAGES.map(|(code, ..)| code) {
            let locale = get_locale(lang);
            let help = help_text(&locale);
            assert_eq!(COMMANDS.len(), Command::bot_commands().len());
            for command in Command::bot_commands() {
                assert!(help.contains(&command.command), "{}", command.command);
            }
            for (_, key) in COMMANDS {
                assert!(!locale.get(key).is_empty(), "{lang}: {key}");
            }
        }
    }
}
