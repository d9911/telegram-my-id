// Service для работы с информацией о пользователях
// Содержит логику форматирования и обработки данных пользователя

use teloxide::{types::User, utils::html::escape};

// Структура сервиса для работы с пользователями
pub struct UserService {
    // В будущем здесь можно добавить настройки форматирования
}

impl UserService {
    pub fn new() -> Self {
        Self {}
    }

    // Форматирует информацию о пользователе в строку
    // &User - это ссылка на User (не владеем объектом, только читаем)
    // В Rust & означает "borrow" (заимствование), как const reference в C++
    // &str - это строковый срез (как string в TypeScript)
    // String - это owned string (владеем строкой, можем изменять)
    pub fn format_user_info(
        &self,
        user: &User,
        chat_id: Option<i64>,
        locale_getter: impl Fn(&str) -> &str,
    ) -> String {
        // Fn(&str) -> &str - это closure (функция), которая принимает &str и возвращает &str
        // В TypeScript это было бы: (key: string) => string
        // impl Fn - это как function type в TypeScript

        // format! - это макрос для форматирования строк (как template literals в JS)
        // {} - это placeholder для значения (как ${} в template literals)
        let mut info = format!(
            "<b>{}</b>\n\n{}:\n<code>{}</code>\n\n{}: {}\n{}: {}",
            locale_getter("user_info_title"),
            locale_getter("id"),
            user.id,
            locale_getter("bot"),
            if user.is_bot {
                locale_getter("yes")
            } else {
                locale_getter("no")
            },
            locale_getter("first_name"),
            escape(&user.first_name),
        );

        // if let - это как if (value !== null) в TypeScript
        // Option<T> - это как T | null в TypeScript
        // Some(value) означает, что значение есть
        // None означает, что значения нет (null)
        if let Some(last_name) = &user.last_name {
            // push_str - добавляет строку к существующей (как += в JS)
            info.push_str(&format!(
                "\n{}: {}",
                locale_getter("last_name"),
                escape(last_name)
            ));
        }

        if let Some(username) = &user.username {
            info.push_str(&format!("\n{}: @{}", locale_getter("username"), username));
        }

        if let Some(lang_code) = &user.language_code {
            info.push_str(&format!(
                "\n{}: {}",
                locale_getter("language"),
                escape(lang_code)
            ));
        }

        // Telegram сообщает только о наличии Premium, поэтому показываем строку для людей, не ботов.
        if !user.is_bot {
            let premium = if user.is_premium { "yes" } else { "no" };
            info.push_str(&format!(
                "\n{}: {}",
                locale_getter("premium"),
                locale_getter(premium)
            ));
        }

        // В личном чате его ID совпадает с ID человека, в группе он другой.
        if let Some(chat_id) = chat_id.filter(|id| i128::from(*id) != i128::from(user.id.0)) {
            info.push_str(&format!(
                "\n{}: <code>{chat_id}</code>",
                locale_getter("chat_id")
            ));
        }

        let facts = NumberFacts::of(user.id.0);
        info.push_str(&format!(
            "\n\n<b>{}</b>\n• {}: {}\n• {}: {}\n• {}\n\n{}",
            locale_getter("number_title"),
            locale_getter("number_digits"),
            facts.digits,
            locale_getter("number_sum"),
            facts.sum,
            locale_getter(if facts.even {
                "number_even"
            } else {
                "number_odd"
            }),
            locale_getter("info_tip"),
        ));

        info
    }
}

/// Простые факты о номере: их можно проверить самому.
#[derive(Debug, PartialEq)]
struct NumberFacts {
    digits: usize,
    sum: u32,
    even: bool,
}

impl NumberFacts {
    fn of(number: u64) -> Self {
        let text = number.to_string();
        Self {
            digits: text.len(),
            sum: text.chars().filter_map(|digit| digit.to_digit(10)).sum(),
            even: number.is_multiple_of(2),
        }
    }
}

impl Default for UserService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locales::get_locale;

    fn user() -> User {
        serde_json::from_value(serde_json::json!({
            "id": 987654321, "is_bot": false, "first_name": "<Ann>", "is_premium": true
        }))
        .expect("fixture")
    }

    #[test]
    fn facts_describe_the_number() {
        assert_eq!(
            NumberFacts::of(987_654_321),
            NumberFacts {
                digits: 9,
                sum: 45,
                even: false
            }
        );
    }

    #[test]
    fn chat_id_is_shown_only_when_it_differs() {
        let locale = get_locale("en");
        let card = |chat| UserService::new().format_user_info(&user(), chat, |key| locale.get(key));
        assert!(card(Some(-100_500)).contains("<code>-100500</code>"));
        assert!(!card(Some(987_654_321)).contains(locale.get("chat_id")));
        assert!(card(None).contains("&lt;Ann&gt;"));
    }
}
