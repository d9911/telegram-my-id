use super::Translations;

pub fn get_translations() -> Translations {
    let mut translations = Translations::new();

    translations.insert("user_info_title", "🪪 あなたの Telegram カード");
    translations.insert("id", "🆔 ID");
    translations.insert("bot", "🤖 ボット");
    translations.insert("first_name", "👋 名");
    translations.insert("last_name", "👤 姓");
    translations.insert("username", "✉️ ユーザー名");
    translations.insert("language", "🌐 アプリの言語");
    translations.insert("premium", "⭐ プレミアム");
    translations.insert("yes", "はい");
    translations.insert("no", "いいえ");
    translations.insert(
        "error_user_info",
        "❌ このメッセージの送信者がわからないため、ID を表示できません。",
    );
    translations.insert("chat_id", "💬 このチャットの ID");
    translations.insert("number_title", "🔢 この番号について");
    translations.insert("number_digits", "桁数");
    translations.insert("number_sum", "各桁の合計");
    translations.insert("number_even", "偶数です");
    translations.insert("number_odd", "奇数です");
    translations.insert(
        "info_tip",
        "💡 番号をタップするとコピーできます。名前やユーザー名を変えても、ID は変わりません。",
    );
    translations.insert("help_title", "できること：");
    translations.insert("info_user_desc", "ID、プロフィール、番号についての豆知識");
    translations.insert("help_desc", "この一覧");
    translations.insert("language_set", "✅ これからは日本語で話します");
    translations.insert("language_set_short", "日本語にしました");
    translations.insert(
        "language_confirmed",
        "/info_user を試してください。ID カードも日本語で表示されます。",
    );
    translations.insert("select_language", "どの言語で話しましょうか？");
    translations.insert("language_desc", "6 つの言語から選んで切り替える");
    translations.insert("greeting", "👋 {name} さん、こんにちは！");
    translations.insert("welcome_message", "👋 こんにちは！");
    translations.insert("welcome_description", "あなたの Telegram ID をお知らせします。迷ったときは、代わりに選びます。\n\n🪪 /info_user — ID とプロフィール\n🎲 /random_number — 範囲の中から数を 1 つ\n🎯 /random_choice — リストから 1 つ選ぶ\n❔ /help — できることの一覧");
    translations.insert("start_desc", "あいさつをして言語を選ぶ");
    translations.insert("test_desc", "ボットの調子を見る");
    translations.insert("test_title", "セルフチェック");
    translations.insert("test_status", "調子");
    translations.insert("test_bot_online", "元気に応答しています");
    translations.insert("test_version", "バージョン");
    translations.insert("test_translations", "文章を読み込みました");
    translations.insert("test_formatting", "太字、斜体、コードが使えます");
    translations.insert("test_current_lang", "使用中の言語");
    translations.insert("test_selected_lang", "選んだ言語");
    translations.insert("test_translations_examples", "全言語でこんにちは");
    translations.insert("test_formatting_demo", "ID の表示例");
    translations.insert("test_user_info", "あなた");
    translations.insert("test_statistics", "統計");
    translations.insert("test_users_count", "言語を選んだ人数");
    translations.insert("test_footer", "すべて正常です。続けましょう！");
    translations.insert("chance", "確率");
    translations.insert("again", "もう一度");
    translations.insert(
        "random_number_desc",
        "範囲の中から数を 1 つ：サイコロ、抽選、順番決め",
    );
    translations.insert("random_number_prompt", "🎲 最初の数と最後の数を送ってください：\n\n<pre><code>最初 最後</code></pre>\n\n📝 例：\n<pre><code>1 100</code></pre>\n<pre><code>1-6</code></pre> サイコロ\n<pre><code>-10 10</code></pre> 負の数も使えます");
    translations.insert("random_number_result", "数が出ました");
    translations.insert("random_number_selected", "結果");
    translations.insert("random_number_range", "範囲");
    translations.insert(
        "random_number_error_format",
        "🤔 最初と最後の、2 つの数が必要です。\n\n📝 例：<code>1 100</code>",
    );
    translations.insert(
        "random_number_error_range",
        "🙃 最初の数が最後の数より大きくなっています。入れ替えて、もう一度送ってください。",
    );
    translations.insert(
        "random_choice_desc",
        "迷っていますか？リストを送れば選びます",
    );
    translations.insert("random_choice_prompt", "🎯 候補をコンマ（,）で区切って送ってください。1 つ選びます。\n\n📝 例：\n<pre><code>りんご, バナナ, オレンジ, 梨</code></pre>");
    translations.insert("random_choice_result", "決まりました");
    translations.insert("random_choice_selected", "選んだもの");
    translations.insert("random_choice_options", "候補");
    translations.insert(
        "random_choice_error_empty",
        "🫙 コンマだけで、リストが空です。\n\n候補を 1 つ以上送ってください。",
    );
    translations.insert(
        "random_choice_error_format",
        "🤔 候補をコンマ（,）で区切ってください。\n\n📝 例：<code>お茶, コーヒー, ジュース</code>",
    );
    translations.insert("unknown_text", "🤔 「{text}」には、お答えできません。\n\n🪪 /info_user — 自分の ID を調べる\n🎯 /random_choice — 代わりに選んでもらう\n❔ /help — できることの一覧");

    translations
}
