import { createAnswer } from '../features/answer/index.js';
import { createChat } from '../features/chat/index.js';
import { createDesignPrompt } from '../features/design-prompt/design-prompt.js';
import { createLanguage } from '../features/language/index.js';

const find = (selector) => document.querySelector(selector);

const answer = createAnswer({ root: find('[data-answer]'), field: find('[data-field]') });
const language = createLanguage({ select: find('[data-language]'), onChange: (code) => chat.restart(code) });
const chat = createChat({ root: find('[data-chat]'), profileLanguage: language.current(), onAnswer: answer.show });
createDesignPrompt({ translate: language.translate });

const year = find('[data-current-year]');
year.textContent = year.dateTime = String(Math.max(2026, new Date().getFullYear()));
