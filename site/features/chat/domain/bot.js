/**
 * Browser model of the bot for the preview page. It repeats the rules of the Rust handlers in
 * rust/src/application and uses the texts exported from rust/src/locales. No network, no storage.
 */
import { languages, texts, version } from './bot-texts.js';

export const USER = { id: '100000001', firstName: 'Alex', lastName: 'Example', username: 'alex_demo' };
export const COMMANDS = ['/start', '/info_user', '/language', '/help', '/random_number', '/random_choice', '/test'];
export const BOT_LANGUAGES = languages;
const HELP = [
  ['/start', 'start_desc'],
  ['/info_user', 'info_user_desc'],
  ['/help', 'help_desc'],
  ['/language', 'language_desc'],
  ['/test', 'test_desc'],
  ['/random_number', 'random_number_desc'],
  ['/random_choice', 'random_choice_desc'],
];
const LIST_SEPARATORS = /[,，、]/;
const QUOTE_LIMIT = 40;
const I64_MIN = -(2n ** 63n);
const I64_MAX = 2n ** 63n - 1n;

export const escapeHtml = (text) => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');

/** "es-MX" is Spanish; a language the bot does not speak gets English. */
export const detectLanguage = (code) => {
  const primary = code.toLowerCase().split(/[-_]/)[0];
  return Object.hasOwn(texts, primary) ? primary : 'en';
};

/** "1 100", "1-100" and "1,100" are the same range; a minus that does not follow a digit is a sign. */
export function parseRange(text) {
  const parts = text
    .replace(/(?<=\d)-|[,，、]/g, ' ')
    .split(/\s+/)
    .filter((part) => part && part !== '-');
  if (parts.length < 2 || !parts.slice(0, 2).every((part) => /^[+-]?\d+$/.test(part))) return null;
  const range = parts.slice(0, 2).map((part) => BigInt(part.replace('+', '')));
  return range.every((value) => value >= I64_MIN && value <= I64_MAX) ? range : null;
}

export function createBot({ profileLanguage, random = Math.random }) {
  let savedLanguage = null;
  let waitingForRange = false;
  let waitingForChoice = false;

  const language = () => savedLanguage ?? detectLanguage(profileLanguage);
  const reply = (html, extra = {}) => ({ html, ...extra });

  function userInfo(t) {
    const digits = [...USER.id].map(Number);
    return [
      `<b>${t.user_info_title}</b>\n`,
      `${t.id}:\n<code>${USER.id}</code>\n`,
      `${t.bot}: ${t.no}`,
      `${t.first_name}: ${USER.firstName}`,
      `${t.last_name}: ${USER.lastName}`,
      `${t.username}: @${USER.username}`,
      `${t.language}: ${escapeHtml(profileLanguage)}`,
      `${t.premium}: ${t.no}\n`,
      `<b>${t.number_title}</b>`,
      `• ${t.number_digits}: ${digits.length}`,
      `• ${t.number_sum}: ${digits.reduce((sum, digit) => sum + digit, 0)}`,
      `• ${digits.at(-1) % 2 ? t.number_odd : t.number_even}\n`,
      t.info_tip,
    ].join('\n');
  }

  function testReport(t) {
    return [
      `🧪 <b>${t.test_title}</b>\n`,
      `✅ <b>${t.test_status}</b>`,
      `  • ${t.test_bot_online}: ✅`,
      `  • ${t.test_version}: ${version}`,
      `  • ${t.test_translations}: ✅`,
      `  • ${t.test_formatting}: ✅\n`,
      `🌐 <b>${t.test_current_lang}</b>`,
      `  ${t.test_selected_lang}: <code>${language()}</code>\n`,
      `📝 <b>${t.test_translations_examples}</b>`,
      ...BOT_LANGUAGES.map(({ code, label }) => `  ${label}: ${texts[code].welcome_message}`),
      `\n📋 <b>${t.test_formatting_demo}</b>`,
      `  ${t.id}:\n  <code>123456789</code>\n`,
      `👤 <b>${t.test_user_info}</b>`,
      `  ${t.id}: <code>${USER.id}</code>`,
      `  ${t.first_name}: ${USER.firstName}`,
      `  ${t.username}: @${USER.username}\n`,
      `📊 <b>${t.test_statistics}</b>`,
      `  ${t.test_users_count}: ${savedLanguage ? 1 : 0}\n`,
      `💡 <i>${t.test_footer}</i>`,
    ].join('\n');
  }

  function command(name) {
    const t = texts[language()];
    switch (name) {
      case '/start': {
        // The greeting follows the Telegram profile, not the saved choice.
        const w = texts[detectLanguage(profileLanguage)];
        return reply(`${w.greeting.replace('{name}', USER.firstName)}\n\n${w.welcome_description}\n\n${w.select_language}`, { keyboard: true });
      }
      case '/info_user':
        return reply(userInfo(t), { answer: USER.id });
      case '/language':
        return reply(t.select_language, { keyboard: true });
      case '/help':
        return reply(`${t.help_title}\n\n${HELP.map(([cmd, key]) => `${cmd} — ${t[key]}`).join('\n')}`);
      case '/random_number':
        waitingForRange = true;
        return reply(t.random_number_prompt, { example: '1 100' });
      case '/random_choice':
        waitingForChoice = true;
        return reply(t.random_choice_prompt, { example: /<code>(.*?)<\/code>/.exec(t.random_choice_prompt)[1] });
      case '/test':
        return reply(testReport(t));
      default:
        return null; // Unknown commands stay without an answer, as in the bot.
    }
  }

  function numberInRange(text, t) {
    const range = parseRange(text);
    if (!range) return reply(t.random_number_error_format);
    const [min, max] = range;
    if (min > max) return reply(t.random_number_error_range);
    waitingForRange = false;
    const offset = BigInt(Math.floor(random() * Number(max - min + 1n)));
    const number = min + offset > max ? max : min + offset;
    return reply(
      `🎲 <b>${t.random_number_result}</b>\n\n📊 ${t.random_number_selected}: <code>${number}</code>\n` +
        `📏 ${t.random_number_range}: <code>${min}</code> … <code>${max}</code>\n🍀 ${t.chance}: 1/${max - min + 1n}\n\n` +
        `🔁 ${t.again}: /random_number`,
      { answer: String(number) },
    );
  }

  function choiceFromList(text, t) {
    if (!LIST_SEPARATORS.test(text)) return reply(t.random_choice_error_format);
    const items = text.split(LIST_SEPARATORS).map((item) => item.trim()).filter(Boolean);
    if (!items.length) return reply(t.random_choice_error_empty);
    waitingForChoice = false;
    const chosen = items[Math.floor(random() * items.length)];
    const index = items.indexOf(chosen);
    const options = items.map((item, i) => {
      const line = `${i + 1}. ${escapeHtml(item)}`;
      return i === index ? `<b>→ ${line}</b>` : `   ${line}`;
    });
    return reply(
      `🎯 <b>${t.random_choice_result}</b>\n\n✅ ${t.random_choice_selected}: <b>${escapeHtml(chosen)}</b>\n\n` +
        `📋 ${t.random_choice_options}:\n${options.join('\n')}\n\n` +
        `🍀 ${t.chance}: ${items.filter((item) => item === chosen).length}/${items.length}\n🔁 ${t.again}: /random_choice`,
      { answer: chosen },
    );
  }

  return {
    language,
    /** Returns the reply of the bot, or null when it stays silent. */
    send(text) {
      if (text.startsWith('/')) return command(text.split(/\s/)[0]);
      const t = texts[language()];
      if (waitingForRange) return numberInRange(text, t);
      if (waitingForChoice) return choiceFromList(text, t);
      const line = text.split('\n')[0].trim();
      const quote = [...line].slice(0, QUOTE_LIMIT).join('');
      return reply(escapeHtml(t.unknown_text.replace('{text}', () => (quote.length < text.trim().length ? `${quote}…` : quote))));
    },
    /** A press on a language button: the bot rewrites the message with the buttons. */
    chooseLanguage(code) {
      savedLanguage = code;
      const t = texts[code];
      return reply(`${t.language_set}\n\n${t.language_confirmed}`, {
        answer: BOT_LANGUAGES.find((item) => item.code === code).name,
      });
    },
  };
}
