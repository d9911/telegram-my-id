import { pageTexts } from './page-texts.js';

const STORAGE_KEY = 'telegram-my-id-language';

function initial() {
  const asked = new URLSearchParams(location.search).get('lang');
  let saved = null;
  try {
    saved = localStorage.getItem(STORAGE_KEY);
  } catch {
    // Storage can be blocked; the browser language is used then.
  }
  const wanted = [asked, saved, ...navigator.languages].map((code) => code?.split('-')[0]);
  return wanted.find((code) => Object.hasOwn(pageTexts, code)) ?? 'en';
}

/** Translates the page and reports every change of its language. */
export function createLanguage({ select, onChange }) {
  let current = initial();
  const translate = (key) => pageTexts[current][key];

  function apply() {
    document.documentElement.lang = current;
    select.value = current;
    const each = (name, write) =>
      document.querySelectorAll(`[${name}]`).forEach((node) => write(node, translate(node.getAttribute(name))));
    each('data-i18n', (node, text) => (node.textContent = text));
    each('data-i18n-label', (node, text) => node.setAttribute('aria-label', text));
    each('data-i18n-placeholder', (node, text) => (node.placeholder = text));
    each('data-i18n-alt', (node, text) => (node.alt = text));
  }

  select.addEventListener('change', () => {
    current = select.value;
    try {
      localStorage.setItem(STORAGE_KEY, current);
    } catch {
      // The choice still works until the page is closed.
    }
    apply();
    onChange(current);
  });
  apply();
  return { translate, current: () => current };
}
