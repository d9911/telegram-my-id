// Модуль для создания клавиатур Telegram
// Инкапсулирует логику создания inline-кнопок

use crate::locales::LANGUAGES;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};

// Создает клавиатуру для выбора языка
// В Rust функции возвращают значения напрямую (не через return, если это последний expression)
// Это как arrow functions в JS: const create = () => value
pub fn create_language_keyboard() -> InlineKeyboardMarkup {
    // Кнопки идут по две в ряд, список языков общий для всего бота.
    let keyboard = LANGUAGES.chunks(2).map(|row| {
        row.iter()
            .map(|(code, _, label)| InlineKeyboardButton::callback(*label, format!("lang_{code}")))
    });

    // InlineKeyboardMarkup::new - создает клавиатуру из массива кнопок
    // В Rust :: означает статический метод (как . в TypeScript для статических методов)
    InlineKeyboardMarkup::new(keyboard)
}
