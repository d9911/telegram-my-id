use super::Translations;

pub fn get_translations() -> Translations {
    let mut translations = Translations::new();

    translations.insert("user_info_title", "🪪 你的 Telegram 名片");
    translations.insert("id", "🆔 ID");
    translations.insert("bot", "🤖 机器人");
    translations.insert("first_name", "👋 名字");
    translations.insert("last_name", "👤 姓氏");
    translations.insert("username", "✉️ 用户名");
    translations.insert("language", "🌐 应用语言");
    translations.insert("premium", "⭐ 高级版");
    translations.insert("yes", "是");
    translations.insert("no", "否");
    translations.insert(
        "error_user_info",
        "❌ 看不到这条消息是谁发的，所以无法显示 ID。",
    );
    translations.insert("chat_id", "💬 此聊天的 ID");
    translations.insert("number_title", "🔢 关于这个号码");
    translations.insert("number_digits", "位数");
    translations.insert("number_sum", "各位数字之和");
    translations.insert("number_even", "是偶数");
    translations.insert("number_odd", "是奇数");
    translations.insert(
        "info_tip",
        "💡 点击号码即可复制。即使更改名字或用户名，ID 也不会变。",
    );
    translations.insert("help_title", "我会做这些：");
    translations.insert("info_user_desc", "你的 ID、个人资料和号码小知识");
    translations.insert("help_desc", "就是这个列表");
    translations.insert("language_set", "✅ 好了，我们现在说中文");
    translations.insert("language_set_short", "已切换为中文");
    translations.insert(
        "language_confirmed",
        "试试 /info_user：你的 ID 名片也会用中文显示。",
    );
    translations.insert("select_language", "我们用哪种语言交流？");
    translations.insert("language_desc", "在六种语言之间切换");
    translations.insert("greeting", "👋 你好，{name}！");
    translations.insert("welcome_message", "👋 你好！");
    translations.insert("welcome_description", "我可以告诉你你的 Telegram ID。拿不定主意时，我也能替你选。\n\n🪪 /info_user — 你的 ID 和个人资料\n🎲 /random_number — 从你的范围里取一个数\n🎯 /random_choice — 从你的列表里选一项\n❔ /help — 我会做的所有事");
    translations.insert("start_desc", "打个招呼并选择语言");
    translations.insert("test_desc", "看看我的状态");
    translations.insert("test_title", "自我检查");
    translations.insert("test_status", "状态");
    translations.insert("test_bot_online", "我在，正常回复中");
    translations.insert("test_version", "版本");
    translations.insert("test_translations", "文本已加载");
    translations.insert("test_formatting", "粗体、斜体和代码格式正常");
    translations.insert("test_current_lang", "当前语言");
    translations.insert("test_selected_lang", "你选择了");
    translations.insert("test_translations_examples", "用所有语言说你好");
    translations.insert("test_formatting_demo", "ID 的样子");
    translations.insert("test_user_info", "你");
    translations.insert("test_statistics", "统计");
    translations.insert("test_users_count", "选择过语言的人数");
    translations.insert("test_footer", "一切正常，可以继续！");
    translations.insert("chance", "概率");
    translations.insert("again", "再来一次");
    translations.insert(
        "random_number_desc",
        "从你的范围里取一个数：骰子、抽奖、排序",
    );
    translations.insert("random_number_prompt", "🎲 请发送第一个数和最后一个数：\n\n<pre><code>起 止</code></pre>\n\n📝 例如：\n<pre><code>1 100</code></pre>\n<pre><code>1-6</code></pre> 骰子\n<pre><code>-10 10</code></pre> 负数也可以");
    translations.insert("random_number_result", "数字出来了");
    translations.insert("random_number_selected", "结果");
    translations.insert("random_number_range", "范围");
    translations.insert(
        "random_number_error_format",
        "🤔 我需要两个数：第一个和最后一个。\n\n📝 例如：<code>1 100</code>",
    );
    translations.insert(
        "random_number_error_range",
        "🙃 第一个数比最后一个数大。请交换位置后重新发送。",
    );
    translations.insert("random_choice_desc", "拿不定主意？发来列表，我来选");
    translations.insert("random_choice_prompt", "🎯 请发送用逗号（,）分隔的选项，我来选一个。\n\n📝 例如：\n<pre><code>苹果, 香蕉, 橙子, 梨</code></pre>");
    translations.insert("random_choice_result", "选好了");
    translations.insert("random_choice_selected", "我选");
    translations.insert("random_choice_options", "选项");
    translations.insert(
        "random_choice_error_empty",
        "🫙 列表是空的，只有逗号。\n\n请至少发送一个选项。",
    );
    translations.insert(
        "random_choice_error_format",
        "🤔 请用逗号（,）分隔各个选项。\n\n📝 例如：<code>茶, 咖啡, 果汁</code>",
    );
    translations.insert("unknown_text", "🤔 “{text}”？这个我答不上来。\n\n🪪 /info_user — 查看你的 ID\n🎯 /random_choice — 让我替你选\n❔ /help — 我会做的所有事");

    translations
}
