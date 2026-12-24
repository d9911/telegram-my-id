use super::Translations;

pub fn get_translations() -> Translations {
    let mut translations = Translations::new();

    translations.insert("user_info_title", "🪪 내 텔레그램 카드");
    translations.insert("id", "🆔 ID");
    translations.insert("bot", "🤖 봇");
    translations.insert("first_name", "👋 이름");
    translations.insert("last_name", "👤 성");
    translations.insert("username", "✉️ 사용자 이름");
    translations.insert("language", "🌐 앱 언어");
    translations.insert("premium", "⭐ 프리미엄");
    translations.insert("yes", "예");
    translations.insert("no", "아니요");
    translations.insert(
        "error_user_info",
        "❌ 이 메시지를 누가 보냈는지 알 수 없어 ID를 보여 드릴 수 없습니다.",
    );
    translations.insert("chat_id", "💬 이 채팅의 ID");
    translations.insert("number_title", "🔢 내 번호 이야기");
    translations.insert("number_digits", "자릿수");
    translations.insert("number_sum", "각 자리 숫자의 합");
    translations.insert("number_even", "짝수입니다");
    translations.insert("number_odd", "홀수입니다");
    translations.insert(
        "info_tip",
        "💡 번호를 누르면 복사됩니다. 이름이나 사용자 이름을 바꿔도 ID는 그대로입니다.",
    );
    translations.insert("help_title", "제가 할 수 있는 일:");
    translations.insert("info_user_desc", "내 ID와 프로필, 번호에 관한 몇 가지 사실");
    translations.insert("help_desc", "이 목록");
    translations.insert("language_set", "✅ 이제 한국어로 이야기해요");
    translations.insert("language_set_short", "한국어로 바꿨어요");
    translations.insert(
        "language_confirmed",
        "/info_user를 눌러 보세요. ID 카드도 한국어로 나옵니다.",
    );
    translations.insert("select_language", "어떤 언어로 이야기할까요?");
    translations.insert("language_desc", "여섯 가지 언어 중 하나로 바꾸기");
    translations.insert("greeting", "👋 안녕하세요, {name} 님!");
    translations.insert("welcome_message", "👋 안녕하세요!");
    translations.insert("welcome_description", "저는 텔레그램 ID를 알려 드리는 봇입니다. 결정하기 어려울 때는 대신 골라 드려요.\n\n🪪 /info_user — 내 ID와 프로필\n🎲 /random_number — 원하는 범위의 숫자\n🎯 /random_choice — 목록에서 하나 고르기\n❔ /help — 할 수 있는 모든 일");
    translations.insert("start_desc", "인사하고 언어 고르기");
    translations.insert("test_desc", "봇 상태 확인하기");
    translations.insert("test_title", "자가 점검");
    translations.insert("test_status", "상태");
    translations.insert("test_bot_online", "잘 작동하고 있어요");
    translations.insert("test_version", "버전");
    translations.insert("test_translations", "문구를 불러왔어요");
    translations.insert("test_formatting", "굵게, 기울임, 코드 서식이 작동해요");
    translations.insert("test_current_lang", "사용 중인 언어");
    translations.insert("test_selected_lang", "선택한 언어");
    translations.insert("test_translations_examples", "모든 언어로 인사하기");
    translations.insert("test_formatting_demo", "ID는 이렇게 생겼어요");
    translations.insert("test_user_info", "사용자");
    translations.insert("test_statistics", "통계");
    translations.insert("test_users_count", "언어를 고른 사람 수");
    translations.insert("test_footer", "모두 정상입니다. 계속하셔도 돼요!");
    translations.insert("chance", "확률");
    translations.insert("again", "한 번 더");
    translations.insert(
        "random_number_desc",
        "원하는 범위의 숫자: 주사위, 추첨, 순서 정하기",
    );
    translations.insert("random_number_prompt", "🎲 첫 번째 숫자와 마지막 숫자를 보내 주세요:\n\n<pre><code>시작 끝</code></pre>\n\n📝 예:\n<pre><code>1 100</code></pre>\n<pre><code>1-6</code></pre> 주사위\n<pre><code>-10 10</code></pre> 음수도 됩니다");
    translations.insert("random_number_result", "숫자가 나왔어요");
    translations.insert("random_number_selected", "결과");
    translations.insert("random_number_range", "범위");
    translations.insert(
        "random_number_error_format",
        "🤔 첫 번째와 마지막, 두 개의 숫자가 필요합니다.\n\n📝 예: <code>1 100</code>",
    );
    translations.insert(
        "random_number_error_range",
        "🙃 첫 번째 숫자가 마지막 숫자보다 큽니다. 순서를 바꿔 다시 보내 주세요.",
    );
    translations.insert(
        "random_choice_desc",
        "결정하기 어렵나요? 목록을 보내면 골라 드려요",
    );
    translations.insert("random_choice_prompt", "🎯 선택지를 쉼표로 구분해 보내 주세요. 하나를 골라 드릴게요.\n\n📝 예:\n<pre><code>사과, 바나나, 오렌지, 배</code></pre>");
    translations.insert("random_choice_result", "골랐어요");
    translations.insert("random_choice_selected", "제 선택");
    translations.insert("random_choice_options", "선택지");
    translations.insert(
        "random_choice_error_empty",
        "🫙 쉼표만 있고 목록이 비어 있습니다.\n\n선택지를 하나 이상 보내 주세요.",
    );
    translations.insert(
        "random_choice_error_format",
        "🤔 쉼표로 구분한 선택지가 필요합니다.\n\n📝 예: <code>차, 커피, 주스</code>",
    );
    translations.insert("unknown_text", "🤔 “{text}”에는 드릴 답이 없네요.\n\n🪪 /info_user — 내 ID 알아보기\n🎯 /random_choice — 대신 골라 달라고 하기\n❔ /help — 할 수 있는 모든 일");

    translations
}
