use super::Translations;

pub fn get_translations() -> Translations {
    let mut translations = Translations::new();

    translations.insert("user_info_title", "🪪 Ваша карточка в Telegram");
    translations.insert("id", "🆔 ID");
    translations.insert("bot", "🤖 Бот");
    translations.insert("first_name", "👋 Имя");
    translations.insert("last_name", "👤 Фамилия");
    translations.insert("username", "✉️ Юзернейм");
    translations.insert("language", "🌐 Язык приложения");
    translations.insert("premium", "⭐ Premium");
    translations.insert("yes", "да");
    translations.insert("no", "нет");
    translations.insert(
        "error_user_info",
        "❌ Не вижу, кто отправил это сообщение, поэтому показать ID не могу.",
    );
    translations.insert("chat_id", "💬 ID этого чата");
    translations.insert("number_title", "🔢 О вашем номере");
    translations.insert("number_digits", "Цифр");
    translations.insert("number_sum", "Сумма цифр");
    translations.insert("number_even", "Число чётное");
    translations.insert("number_odd", "Число нечётное");
    translations.insert("info_tip", "💡 Нажмите на номер, чтобы скопировать его. ID не изменится, даже если вы смените имя или юзернейм.");
    translations.insert("help_title", "Что я умею:");
    translations.insert(
        "info_user_desc",
        "Ваш ID, профиль и несколько фактов о номере",
    );
    translations.insert("help_desc", "Этот список");
    translations.insert("language_set", "✅ Готово, говорим по-русски");
    translations.insert("language_set_short", "Говорим по-русски");
    translations.insert(
        "language_confirmed",
        "Попробуйте /info_user: карточка с вашим ID тоже будет на русском.",
    );
    translations.insert("select_language", "На каком языке поговорим?");
    translations.insert("language_desc", "Переключить на один из шести языков");
    translations.insert("greeting", "👋 Привет, {name}!");
    translations.insert("welcome_message", "👋 Привет!");
    translations.insert("welcome_description", "Я подсказываю людям их Telegram ID. А если вы не можете решить, выберу за вас.\n\n🪪 /info_user — ваш ID и профиль\n🎲 /random_number — число из вашего диапазона\n🎯 /random_choice — один вариант из вашего списка\n❔ /help — всё, что я умею");
    translations.insert("start_desc", "Поздороваться и выбрать язык");
    translations.insert("test_desc", "Узнать, как у меня дела");
    translations.insert("test_title", "Самопроверка");
    translations.insert("test_status", "Самочувствие");
    translations.insert("test_bot_online", "Я на месте и отвечаю");
    translations.insert("test_version", "Версия");
    translations.insert("test_translations", "Тексты загружены");
    translations.insert("test_formatting", "Жирный, курсив и код работают");
    translations.insert("test_current_lang", "Наш язык");
    translations.insert("test_selected_lang", "Вы выбрали");
    translations.insert("test_translations_examples", "Привет на всех языках");
    translations.insert("test_formatting_demo", "Как выглядит ID");
    translations.insert("test_user_info", "Вы");
    translations.insert("test_statistics", "Статистика");
    translations.insert("test_users_count", "Людей, выбравших язык");
    translations.insert("test_footer", "Всё в порядке, можно продолжать!");
    translations.insert("chance", "Вероятность");
    translations.insert("again", "Ещё раз");
    translations.insert(
        "random_number_desc",
        "Число из вашего диапазона: кубик, лотерея, очередь",
    );
    translations.insert("random_number_prompt", "🎲 Пришлите первое и последнее число:\n\n<pre><code>от до</code></pre>\n\n📝 Например:\n<pre><code>1 100</code></pre>\n<pre><code>1-6</code></pre> игральный кубик\n<pre><code>-10 10</code></pre> отрицательные тоже подходят");
    translations.insert("random_number_result", "Число выпало");
    translations.insert("random_number_selected", "Это");
    translations.insert("random_number_range", "Диапазон");
    translations.insert(
        "random_number_error_format",
        "🤔 Мне нужны два числа, первое и последнее.\n\n📝 Например: <code>1 100</code>",
    );
    translations.insert(
        "random_number_error_range",
        "🙃 Первое число больше последнего. Поменяйте их местами и пришлите ещё раз.",
    );
    translations.insert(
        "random_choice_desc",
        "Не можете решить? Пришлите список, я выберу",
    );
    translations.insert("random_choice_prompt", "🎯 Пришлите варианты через запятую, а я выберу один.\n\n📝 Например:\n<pre><code>яблоко, банан, апельсин, груша</code></pre>");
    translations.insert("random_choice_result", "Выбор сделан");
    translations.insert("random_choice_selected", "Мой выбор");
    translations.insert("random_choice_options", "Варианты");
    translations.insert(
        "random_choice_error_empty",
        "🫙 Список пуст: в нём одни запятые.\n\nПришлите хотя бы один вариант.",
    );
    translations.insert(
        "random_choice_error_format",
        "🤔 Мне нужны варианты через запятую.\n\n📝 Например: <code>чай, кофе, сок</code>",
    );
    translations.insert("unknown_text", "🤔 «{text}»? На это у меня нет ответа.\n\n🪪 /info_user — узнать свой ID\n🎯 /random_choice — доверить выбор мне\n❔ /help — всё, что я умею");

    translations
}
