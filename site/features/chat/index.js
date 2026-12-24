import { BOT_LANGUAGES, COMMANDS, createBot } from './domain/bot.js';
import { createChatView } from './ui/chat.js';

/** A conversation with the model of the bot. `onAnswer` gets the command and the short answer to show. */
export function createChat({ root, profileLanguage, onAnswer }) {
  let bot;
  let command;

  const view = createChatView({
    root,
    languages: BOT_LANGUAGES,
    onSend: send,
    onRestart: () => restart(),
    onLanguage(code) {
      const message = bot.chooseLanguage(code);
      onAnswer({ command: '/language', answer: message.answer });
      return message;
    },
  });

  function send(text) {
    view.user(text);
    const message = bot.send(text);
    if (COMMANDS.includes(text)) command = text;
    view.select(command);
    if (message) view.bot(message);
    onAnswer({ command, answer: message?.answer ?? (text.startsWith('/') ? command : null) });
  }

  function restart(language = profileLanguage) {
    profileLanguage = language;
    bot = createBot({ profileLanguage });
    view.clear();
    send('/info_user');
  }

  restart();
  return { restart };
}
