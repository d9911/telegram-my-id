import { COMMANDS } from '../domain/bot.js';

const TAGS = new Set(['B', 'I', 'CODE', 'PRE']);

/** Builds nodes from the few tags the bot uses; anything else becomes text. */
function render(html, target) {
  const source = new DOMParser().parseFromString(html, 'text/html').body;
  (function copy(from, to) {
    for (const node of from.childNodes) {
      if (node.nodeType === Node.TEXT_NODE) to.append(node.data);
      else if (TAGS.has(node.tagName)) copy(node, to.appendChild(document.createElement(node.tagName)));
      else to.append(node.textContent);
    }
  })(source, target);
}

export function createChatView({ root, languages, onSend, onLanguage, onRestart }) {
  const log = root.querySelector('[data-chat-log]');
  const list = root.querySelector('[data-chat-commands]');
  const form = root.querySelector('[data-chat-form]');
  const input = form.elements.message;

  for (const command of COMMANDS) {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = command;
    button.setAttribute('aria-pressed', 'false');
    button.addEventListener('click', () => onSend(command));
    list.append(button);
  }
  form.addEventListener('submit', (event) => {
    event.preventDefault();
    const text = input.value.trim();
    if (!text) return;
    input.value = '';
    onSend(text);
  });
  root.querySelector('[data-chat-restart]').addEventListener('click', onRestart);

  function fill(bubble, { html, keyboard }) {
    bubble.replaceChildren();
    render(html, bubble);
    if (!keyboard) return;
    const keys = document.createElement('div');
    keys.className = 'message__keys';
    for (const { code, label } of languages) {
      const button = document.createElement('button');
      button.type = 'button';
      button.textContent = label;
      button.addEventListener('click', () => {
        fill(bubble, onLanguage(code));
        bubble.tabIndex = -1;
        bubble.focus({ preventScroll: true });
        log.scrollTop = log.scrollHeight;
      });
      keys.append(button);
    }
    bubble.append(keys);
  }

  return {
    clear() {
      log.replaceChildren();
      input.value = '';
    },
    user(text) {
      const bubble = document.createElement('p');
      bubble.className = 'message message--user';
      bubble.textContent = text;
      log.append(bubble);
      log.scrollTop = log.scrollHeight;
    },
    bot(message) {
      const bubble = document.createElement('div');
      bubble.className = 'message message--bot';
      fill(bubble, message);
      log.append(bubble);
      log.scrollTop = Math.min(bubble.offsetTop - log.offsetTop - 56, log.scrollHeight);
      // A ready example saves typing after a command that asks for data.
      if (message.example) input.value = message.example;
    },
    select(command) {
      for (const button of list.children) {
        const selected = button.textContent === command;
        button.setAttribute('aria-pressed', String(selected));
        if (selected) list.scrollLeft = button.offsetLeft - list.offsetLeft - list.clientWidth / 2 + button.clientWidth / 2;
      }
    },
  };
}
