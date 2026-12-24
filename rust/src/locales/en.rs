use super::Translations;

pub fn get_translations() -> Translations {
    let mut translations = Translations::new();

    translations.insert("user_info_title", "🪪 Your Telegram card");
    translations.insert("id", "🆔 ID");
    translations.insert("bot", "🤖 Bot");
    translations.insert("first_name", "👋 First name");
    translations.insert("last_name", "👤 Last name");
    translations.insert("username", "✉️ Username");
    translations.insert("language", "🌐 App language");
    translations.insert("premium", "⭐ Premium");
    translations.insert("yes", "yes");
    translations.insert("no", "no");
    translations.insert(
        "error_user_info",
        "❌ I cannot see who sent this message, so there is no ID to show.",
    );
    translations.insert("chat_id", "💬 ID of this chat");
    translations.insert("number_title", "🔢 About your number");
    translations.insert("number_digits", "Digits");
    translations.insert("number_sum", "Sum of the digits");
    translations.insert("number_even", "It is even");
    translations.insert("number_odd", "It is odd");
    translations.insert("info_tip", "💡 Tap the number to copy it. The ID stays the same even if you change your name or username.");
    translations.insert("help_title", "What I can do:");
    translations.insert(
        "info_user_desc",
        "Your ID, your profile, and a few facts about the number",
    );
    translations.insert("help_desc", "This list");
    translations.insert("language_set", "✅ Done, we speak English now");
    translations.insert("language_set_short", "English it is");
    translations.insert(
        "language_confirmed",
        "Try /info_user: the card with your ID will be in English too.",
    );
    translations.insert("select_language", "Which language shall we speak?");
    translations.insert("language_desc", "Switch to one of six languages");
    translations.insert("greeting", "👋 Hi, {name}!");
    translations.insert("welcome_message", "👋 Hi!");
    translations.insert("welcome_description", "I tell people their Telegram ID. And when you cannot decide, I pick for you.\n\n🪪 /info_user — your ID and profile\n🎲 /random_number — a number from your range\n🎯 /random_choice — one item from your list\n❔ /help — everything I can do");
    translations.insert("start_desc", "Say hello and choose a language");
    translations.insert("test_desc", "See how I am doing");
    translations.insert("test_title", "Self-check");
    translations.insert("test_status", "Health");
    translations.insert("test_bot_online", "I am here and answering");
    translations.insert("test_version", "Version");
    translations.insert("test_translations", "Texts are loaded");
    translations.insert("test_formatting", "Bold, italic, and code work");
    translations.insert("test_current_lang", "Our language");
    translations.insert("test_selected_lang", "You chose");
    translations.insert("test_translations_examples", "Hello in every language");
    translations.insert("test_formatting_demo", "How an ID looks");
    translations.insert("test_user_info", "You");
    translations.insert("test_statistics", "Statistics");
    translations.insert("test_users_count", "People who chose a language");
    translations.insert("test_footer", "All good. You can go on!");
    translations.insert("chance", "Chance");
    translations.insert("again", "Once more");
    translations.insert(
        "random_number_desc",
        "A number from your range: a die, a lottery, a queue",
    );
    translations.insert("random_number_prompt", "🎲 Send me the first and the last number:\n\n<pre><code>from to</code></pre>\n\n📝 For example:\n<pre><code>1 100</code></pre>\n<pre><code>1-6</code></pre> a die\n<pre><code>-10 10</code></pre> negative numbers work too");
    translations.insert("random_number_result", "The number is drawn");
    translations.insert("random_number_selected", "It is");
    translations.insert("random_number_range", "Range");
    translations.insert(
        "random_number_error_format",
        "🤔 I need two numbers, the first and the last.\n\n📝 For example: <code>1 100</code>",
    );
    translations.insert(
        "random_number_error_range",
        "🙃 The first number is greater than the last. Swap them and send again.",
    );
    translations.insert(
        "random_choice_desc",
        "Cannot decide? Send a list and I will pick",
    );
    translations.insert("random_choice_prompt", "🎯 Send me the options, separated by commas. I will pick one.\n\n📝 For example:\n<pre><code>apple, banana, orange, pear</code></pre>");
    translations.insert("random_choice_result", "The choice is made");
    translations.insert("random_choice_selected", "My pick");
    translations.insert("random_choice_options", "Options");
    translations.insert(
        "random_choice_error_empty",
        "🫙 The list is empty: there are only commas.\n\nSend at least one option.",
    );
    translations.insert(
        "random_choice_error_format",
        "🤔 I need options separated by commas.\n\n📝 For example: <code>tea, coffee, juice</code>",
    );
    translations.insert("unknown_text", "🤔 “{text}”? I do not have an answer to that.\n\n🪪 /info_user — find out your ID\n🎯 /random_choice — let me pick for you\n❔ /help — everything I can do");

    translations
}
