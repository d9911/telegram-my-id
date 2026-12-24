use super::Translations;

pub fn get_translations() -> Translations {
    let mut translations = Translations::new();

    translations.insert("user_info_title", "🪪 Tu ficha de Telegram");
    translations.insert("id", "🆔 ID");
    translations.insert("bot", "🤖 Bot");
    translations.insert("first_name", "👋 Nombre");
    translations.insert("last_name", "👤 Apellido");
    translations.insert("username", "✉️ Nombre de usuario");
    translations.insert("language", "🌐 Idioma de la aplicación");
    translations.insert("premium", "⭐ Premium");
    translations.insert("yes", "sí");
    translations.insert("no", "no");
    translations.insert(
        "error_user_info",
        "❌ No veo quién envió este mensaje, así que no puedo mostrar ningún ID.",
    );
    translations.insert("chat_id", "💬 ID de este chat");
    translations.insert("number_title", "🔢 Sobre tu número");
    translations.insert("number_digits", "Cifras");
    translations.insert("number_sum", "Suma de las cifras");
    translations.insert("number_even", "Es par");
    translations.insert("number_odd", "Es impar");
    translations.insert("info_tip", "💡 Toca el número para copiarlo. El ID no cambia aunque cambies de nombre o de nombre de usuario.");
    translations.insert("help_title", "Lo que sé hacer:");
    translations.insert(
        "info_user_desc",
        "Tu ID, tu perfil y algunos datos sobre el número",
    );
    translations.insert("help_desc", "Esta lista");
    translations.insert("language_set", "✅ Listo, ahora hablamos español");
    translations.insert("language_set_short", "Hablamos español");
    translations.insert(
        "language_confirmed",
        "Prueba /info_user: la ficha con tu ID también estará en español.",
    );
    translations.insert("select_language", "¿En qué idioma hablamos?");
    translations.insert("language_desc", "Cambiar a uno de seis idiomas");
    translations.insert("greeting", "👋 ¡Hola, {name}!");
    translations.insert("welcome_message", "👋 ¡Hola!");
    translations.insert("welcome_description", "Le digo a cada persona su ID de Telegram. Y si no puedes decidirte, elijo por ti.\n\n🪪 /info_user — tu ID y tu perfil\n🎲 /random_number — un número de tu intervalo\n🎯 /random_choice — un elemento de tu lista\n❔ /help — todo lo que sé hacer");
    translations.insert("start_desc", "Saludar y elegir un idioma");
    translations.insert("test_desc", "Ver cómo estoy");
    translations.insert("test_title", "Autocomprobación");
    translations.insert("test_status", "Estado");
    translations.insert("test_bot_online", "Estoy aquí y respondo");
    translations.insert("test_version", "Versión");
    translations.insert("test_translations", "Los textos están cargados");
    translations.insert(
        "test_formatting",
        "Funcionan la negrita, la cursiva y el código",
    );
    translations.insert("test_current_lang", "Nuestro idioma");
    translations.insert("test_selected_lang", "Has elegido");
    translations.insert("test_translations_examples", "Hola en todos los idiomas");
    translations.insert("test_formatting_demo", "Así se ve un ID");
    translations.insert("test_user_info", "Tú");
    translations.insert("test_statistics", "Estadísticas");
    translations.insert("test_users_count", "Personas que eligieron idioma");
    translations.insert("test_footer", "Todo en orden. ¡Podemos seguir!");
    translations.insert("chance", "Probabilidad");
    translations.insert("again", "Otra vez");
    translations.insert(
        "random_number_desc",
        "Un número de tu intervalo: un dado, un sorteo, un turno",
    );
    translations.insert("random_number_prompt", "🎲 Envíame el primer número y el último:\n\n<pre><code>desde hasta</code></pre>\n\n📝 Por ejemplo:\n<pre><code>1 100</code></pre>\n<pre><code>1-6</code></pre> un dado\n<pre><code>-10 10</code></pre> también valen los negativos");
    translations.insert("random_number_result", "Ha salido un número");
    translations.insert("random_number_selected", "Es el");
    translations.insert("random_number_range", "Intervalo");
    translations.insert(
        "random_number_error_format",
        "🤔 Necesito dos números, el primero y el último.\n\n📝 Por ejemplo: <code>1 100</code>",
    );
    translations.insert(
        "random_number_error_range",
        "🙃 El primer número es mayor que el último. Cámbialos de lugar y envíalos otra vez.",
    );
    translations.insert(
        "random_choice_desc",
        "¿No te decides? Envía una lista y elijo yo",
    );
    translations.insert("random_choice_prompt", "🎯 Envíame las opciones separadas por comas y elegiré una.\n\n📝 Por ejemplo:\n<pre><code>manzana, plátano, naranja, pera</code></pre>");
    translations.insert("random_choice_result", "Ya he elegido");
    translations.insert("random_choice_selected", "Mi elección");
    translations.insert("random_choice_options", "Opciones");
    translations.insert(
        "random_choice_error_empty",
        "🫙 La lista está vacía: solo tiene comas.\n\nEnvía al menos una opción.",
    );
    translations.insert(
        "random_choice_error_format",
        "🤔 Necesito opciones separadas por comas.\n\n📝 Por ejemplo: <code>té, café, zumo</code>",
    );
    translations.insert("unknown_text", "🤔 ¿«{text}»? No tengo respuesta para eso.\n\n🪪 /info_user — descubre tu ID\n🎯 /random_choice — deja que elija por ti\n❔ /help — todo lo que sé hacer");

    translations
}
