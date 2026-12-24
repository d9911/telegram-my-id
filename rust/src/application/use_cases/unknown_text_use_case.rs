//! Reply to a text the bot did not ask for.
use crate::locales::Locale;

const QUOTE_LIMIT: usize = 40;

/// Quotes the start of the text and names the commands that can help.
pub fn unknown_text(locale: &Locale, text: &str) -> String {
    let line = text.lines().next().unwrap_or_default().trim();
    let mut quote: String = line.chars().take(QUOTE_LIMIT).collect();
    if quote.len() < text.trim().len() {
        quote.push('…');
    }
    locale.get("unknown_text").replace("{text}", &quote)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locales::get_locale;

    #[test]
    fn a_long_text_is_quoted_only_in_part() {
        let locale = get_locale("en");
        assert!(unknown_text(&locale, "hello").contains("“hello”"));
        let reply = unknown_text(&locale, &"я".repeat(500));
        assert!(reply.contains(&format!("“{}…”", "я".repeat(QUOTE_LIMIT))));
    }
}
